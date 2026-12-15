// SPDX-FileCopyrightText: 2026 Sway Things contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a save costs on a real disk: `scripts/bench-save.sh` runs this ignored test in a
//! directory on the file system it should measure (not a tmpfs), and it prints the times of
//! [`Applier::persist`] and of the reads of the settings files.
use std::env;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use async_io::block_on;

use super::Applier;
use crate::generate::Locations;
use crate::generate::tests::{FakeValidator, SWAY_1_10};
use crate::include::WriteAccess;
use crate::paths::Paths;
use crate::registry::{Registry, Value};
use crate::state::State;

/// The directory to measure in; the test makes its own directory inside and removes it.
const DIR: &str = "SWAY_THINGS_BENCH_DIR";
/// How many saves to time; 200 if unset.
const RUNS: &str = "SWAY_THINGS_BENCH_RUNS";

#[test]
#[ignore = "measures the disk; run by scripts/bench-save.sh"]
fn save() {
    let base = PathBuf::from(env::var_os(DIR).expect("SWAY_THINGS_BENCH_DIR names the directory"));
    let runs: usize = env::var(RUNS).map_or(200, |runs| runs.parse().unwrap());
    let dir = tempfile::tempdir_in(&base).unwrap();
    let config = dir.path().join("config");
    let paths = Paths::new(&config, &dir.path().join("state"), "bench").unwrap();
    let state = State::load(Registry::builtin(), paths.clone());
    let locations = Locations::new(
        &dir.path().join("config/sway/sway-things"),
        &dir.path().join("state"),
    );
    let mut applier =
        Applier::without_session(state, locations, FakeValidator::default(), SWAY_1_10);
    let access = WriteAccess::for_tests();

    let mut persist = Vec::with_capacity(runs);
    let mut load = Vec::with_capacity(runs);
    let mut snapshots = Vec::with_capacity(runs);
    for run in 0..runs {
        // A different value each time, so every save writes the settings file, a snapshot and
        // a generated file.
        let gaps = i64::try_from(run % 50).unwrap();
        block_on(applier.set("windows.gaps.inner", None, Value::Integer(gaps), &access)).unwrap();
        let start = Instant::now();
        let persisted = block_on(applier.persist(&[], &access)).unwrap();
        persist.push(start.elapsed());
        assert!(persisted.is_complete());

        let start = Instant::now();
        let loaded = State::load(Registry::builtin(), paths.clone());
        load.push(start.elapsed());
        assert_eq!(loaded.problems(), []);

        let start = Instant::now();
        applier.state().snapshots().unwrap();
        snapshots.push(start.elapsed());
    }

    eprintln!("{runs} saves in {}", base.display());
    report("persist (settings, snapshot, generated, manifest)", persist);
    report("State::load (both settings files)", load);
    report("history list (Backup page)", snapshots);
}

/// Prints the median, the 90th and 99th percentile and the maximum of `times`.
fn report(what: &str, mut times: Vec<Duration>) {
    times.sort_unstable();
    let at = |share: f64| {
        let last = times.len() - 1;
        #[allow(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            clippy::cast_precision_loss,
            reason = "an index into a short list of times"
        )]
        let index = ((last as f64) * share).round() as usize;
        millis(times[index])
    };
    eprintln!(
        "{what}\n  p50 {}  p90 {}  p99 {}  max {}",
        at(0.5),
        at(0.9),
        at(0.99),
        millis(times[times.len() - 1]),
    );
}

fn millis(time: Duration) -> String {
    format!("{:.2} ms", time.as_secs_f64() * 1000.0)
}
