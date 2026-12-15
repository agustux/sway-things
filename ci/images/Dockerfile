# SPDX-FileCopyrightText: 2026 Sway Things contributors
# SPDX-License-Identifier: GPL-3.0-or-later
#
# The container images used outside a Dockerfile: the `container:` of the workflows and the clean systems of
# scripts/check-install-from-obs.sh. Nothing builds this file; it exists so that Dependabot updates their digests.
# check-install-from-obs.sh reads its images from here by stage name, and scripts/check-images.sh makes sure that every
# image:tag carries the same digest everywhere, so a workflow can't keep an old one.
FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0 AS debian-13
FROM ubuntu:26.04@sha256:d66b366dac61b575bee2aef07e9c26e8070096fbe84a3d4d3eb0da069b5d76db AS ubuntu-26.04
FROM ubuntu:26.10@sha256:29ac5e68db830ab61b7d77c1ffdb78c73f0631de88a5d77bf4399868f64f38dd AS ubuntu-26.10
# The newest Fedora release with packages on OBS.
FROM fedora:45@sha256:a7d72ba2745b100a3351087472e5ee7b2450af7cf331e7673007e3817612839c AS fedora
FROM opensuse/tumbleweed@sha256:dc714bafa362b1aa58a6fd2fcea9c2469255c1fb8f4433e943e44fd61195c09c AS opensuse-tumbleweed
FROM archlinux:base@sha256:d4594bb2300cba11f41c2f27923eb56f63d9988909c402f9c95517d1e362c899 AS archlinux
