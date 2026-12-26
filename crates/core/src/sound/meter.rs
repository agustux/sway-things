// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The level of an input, as a meter shows it: a recording stream of one channel at a low rate, of
//! which it keeps only how far the sound swings, 25 times a second. The server could send the peaks
//! alone, but a microphone whose samples aren't around zero then shows a level in silence, in which
//! speech hardly counts. It wakes the device while it runs: on PipeWire, a stream that lets the
//! device sleep gets nothing from an input no app records from. It doesn't move with the default.

use std::cell::RefCell;
use std::rc::Rc;

use async_channel::Receiver;
use futures_lite::Stream;
use libpulse_binding as pulse;
use pulse::def::BufferAttr;
use pulse::proplist::Proplist;
use pulse::sample::{Format, Spec};
use pulse::stream::{FlagSet, PeekResult, Stream as PaStream};

use super::{Error, Sound};
use crate::msg;

/// How many samples a second the meter records: enough for speech.
const RATE: u32 = 8000;

/// How many samples make a level: 25 levels a second.
const SAMPLES: usize = 320;

/// The quietest sound the meter shows, in decibels below full scale. The noise of a quiet room is
/// around it.
const QUIETEST: f64 = -50.0;

/// A running level meter on one input. Dropping it stops it.
///
/// The stream is shared with its read callback, which runs on libpulse's thread, yet it is an
/// `Rc<RefCell<…>>`, which isn't `Send`. That is sound only because every touch of the stream,
/// and of the `Rc` itself, happens with the main loop's lock held: libpulse runs its callbacks
/// under that lock, [`Meter::start`] makes the stream inside [`Sound::locked`], and `Drop` lets it
/// go there too. So never two threads at once. Keep it that way: touching the stream (or cloning
/// or dropping the `Rc`) anywhere else is a data race.
pub struct Meter {
    // Before `sound`: the stream is let go under the lock of the main loop `sound` holds.
    stream: Option<Rc<RefCell<PaStream>>>,
    sound: Sound,
    levels: Receiver<f64>,
}

impl std::fmt::Debug for Meter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Meter").finish_non_exhaustive()
    }
}

impl Meter {
    /// Starts measuring the input with the server's name `input`. The microphone of a Bluetooth
    /// headset that plays music stays asleep, and silent.
    ///
    /// # Errors
    ///
    /// [`Error::Failed`] if the server refuses the recording stream.
    pub fn start(sound: &Sound, input: &str) -> Result<Self, Error> {
        Self::record(sound, input, true)
    }

    /// The same as an app that records: a Bluetooth headset switches to the quality of a call until
    /// the meter is dropped.
    ///
    /// # Errors
    ///
    /// [`Error::Failed`] if the server refuses the recording stream.
    pub fn wake(sound: &Sound, input: &str) -> Result<Self, Error> {
        Self::record(sound, input, false)
    }

    fn record(sound: &Sound, input: &str, only_watches: bool) -> Result<Self, Error> {
        let spec = Spec {
            format: Format::F32le,
            rate: RATE,
            channels: 1,
        };
        let refused = || Error::Failed(msg!("the level meter can't be started").into());
        let (send, levels) = async_channel::bounded(4);
        let stream = sound.locked(|context| {
            // WirePlumber switches a Bluetooth headset to its worse sound for a stream that records,
            // unless the stream only watches.
            let mut properties = Proplist::new().ok_or_else(refused)?;
            if only_watches {
                properties
                    .set_str("stream.monitor", "true")
                    .map_err(|()| refused())?;
            }
            let stream =
                PaStream::new_with_proplist(context, "Level meter", &spec, None, &mut properties)
                    .ok_or_else(refused)?;
            let stream = Rc::new(RefCell::new(stream));
            let reader = Rc::clone(&stream);
            let mut swing = Swing::default();
            stream
                .borrow_mut()
                .set_read_callback(Some(Box::new(move |_| {
                    let Ok(mut stream) = reader.try_borrow_mut() else {
                        return;
                    };
                    let level = match stream.peek() {
                        Ok(PeekResult::Data(data)) => swing.add(data),
                        Ok(PeekResult::Hole(_)) => None,
                        Ok(PeekResult::Empty) | Err(_) => return,
                    };
                    #[allow(
                        clippy::let_underscore_must_use,
                        reason = "a fragment that can't be discarded is read again with the next one; the level stays right"
                    )]
                    let _ = stream.discard();
                    if let Some(level) = level {
                        // A reader that is behind misses a value, never the newest.
                        crate::channel::offer(&send, level);
                    }
                })));
            let attr = BufferAttr {
                maxlength: u32::MAX,
                tlength: u32::MAX,
                prebuf: u32::MAX,
                minreq: u32::MAX,
                // The samples of one level, 4 bytes each.
                fragsize: RATE / 25 * 4,
            };
            let connected = stream.borrow_mut().connect_record(
                Some(input),
                Some(&attr),
                FlagSet::ADJUST_LATENCY | FlagSet::DONT_MOVE,
            );
            if connected.is_err() {
                // The callback holds the stream; without it, both go.
                stream.borrow_mut().set_read_callback(None);
                return Err(refused());
            }
            Ok(stream)
        })?;
        Ok(Self {
            stream: Some(stream),
            sound: sound.clone(),
            levels,
        })
    }

    /// The levels as they come, as loud as they sound: in decibels, from 0.0 (a quiet room) to 1.0
    /// (full scale).
    pub fn levels(&self) -> impl Stream<Item = f64> + Unpin + use<> {
        Box::pin(self.levels.clone())
    }
}

impl Drop for Meter {
    fn drop(&mut self) {
        let Some(stream) = self.stream.take() else {
            return;
        };
        self.sound.locked(move |_| {
            {
                let mut stream = stream.borrow_mut();
                // Dropping the callback ends its hold on the stream.
                stream.set_read_callback(None);
                #[allow(
                    clippy::let_underscore_must_use,
                    reason = "a stream that can't be disconnected ends with its last reference, dropped below"
                )]
                let _ = stream.disconnect();
            }
            // The last reference goes here, with the lock held.
            drop(stream);
        });
    }
}

/// How far the samples since the last level swing.
#[derive(Default)]
struct Swing {
    /// The lowest and the highest one.
    ends: Option<(f64, f64)>,
    count: usize,
}

impl Swing {
    /// Adds the samples in `data` (little-endian 32-bit floats). Once there are enough of them, they
    /// are a level.
    fn add(&mut self, data: &[u8]) -> Option<f64> {
        let samples = data
            .chunks_exact(4)
            .filter_map(|bytes| bytes.try_into().ok())
            .map(|bytes: [u8; 4]| f64::from(f32::from_le_bytes(bytes)))
            .filter(|sample| sample.is_finite());
        for sample in samples {
            let (low, high) = self.ends.unwrap_or((sample, sample));
            self.ends = Some((low.min(sample), high.max(sample)));
            self.count += 1;
        }
        if self.count < SAMPLES {
            return None;
        }
        self.count = 0;
        let (low, high) = self.ends.take()?;
        Some(loudness((high - low) / 2.0))
    }
}

/// Where a sound that swings by `swing`, 1.0 at full scale, is between silence and full scale.
fn loudness(swing: f64) -> f64 {
    if swing <= 0.0 {
        return 0.0;
    }
    (1.0 - 20.0 * swing.log10() / QUIETEST).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::{SAMPLES, Swing, loudness};

    /// The level of a tone as loud as `swing` around `middle`.
    fn level(middle: f32, swing: f32) -> f64 {
        let data: Vec<u8> = (0..SAMPLES)
            .map(|index| middle + if index % 2 == 0 { swing } else { -swing })
            .flat_map(f32::to_le_bytes)
            .collect();
        Swing::default().add(&data).unwrap()
    }

    #[test]
    fn a_microphone_that_is_not_around_zero_is_silent_in_silence() {
        assert!(level(0.25, 0.0).abs() < f64::EPSILON);
        assert!((level(0.25, 0.1) - level(0.0, 0.1)).abs() < 1e-4);
    }

    #[test]
    fn the_scale_is_in_decibels() {
        assert!((loudness(1.0) - 1.0).abs() < 1e-9);
        assert!((loudness(0.1) - 0.6).abs() < 1e-9);
        assert!((loudness(0.01) - 0.2).abs() < 1e-9);
        assert!(loudness(0.001).abs() < f64::EPSILON);
        assert!((loudness(2.0) - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_level_needs_enough_samples() {
        let mut swing = Swing::default();
        assert_eq!(swing.add(&0.5f32.to_le_bytes()), None);
        assert_eq!(swing.add(&[]), None);
        let not_a_number: Vec<u8> = f32::NAN.to_le_bytes().repeat(SAMPLES);
        assert_eq!(swing.add(&not_a_number), None);
    }
}
