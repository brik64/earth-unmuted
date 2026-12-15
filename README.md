# Earth, Unmuted

**Rust | Seismology | Private research scaffold**

Decode miniSEED and align a seismic waveform across stations for visual and audio replay.

This repository is a design scaffold. No baseline, PCD translation or equivalence result has been produced.

## Layout

- Source entrypoint planned at `src/lib.rs`
- `data/`: provenance and licensing; `fixtures/`: labelled sample and holdout
- `baseline/`: independent reference; `pcd/`: generated artifacts only
- `tests/`: negative control and acceptance; `docs/`: scope and protocol

Tracking: [BRIK64-316](https://linear.app/brik64/issue/BRIK64-316/rust-perfil-de-entrada-separado-de-la-emision).
