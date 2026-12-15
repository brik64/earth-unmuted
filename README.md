# Earth, Unmuted

**Rust | Seismology | private reference experiment**

Earth, Unmuted is a bounded waveform-record experiment. It decodes a small, documented `EU01` fixture frame, aligns synthetic samples from distinct stations and rejects duplicate stations, mismatched rates and shifted starts.

![Synthetic aligned waveform](docs/earth-unmuted.svg)

The fixture format is intentionally **not miniSEED**. A reviewed miniSEED adapter remains a future scope. This repository does not claim general seismic interpretation, audio reconstruction or Rust coverage.

## What is runnable

```bash
cargo test --locked --offline
python3 -m tests.compare
```

`src/lib.rs` contains the bounded source contract. `baseline/reference.py` independently computes timestamps and aligned values from the fixture fields. `fixtures/cases.json` labels the aligned sample, negative controls and reserved holdout.

## Layout

- Source entrypoint: `src/lib.rs`
- `data/`: provenance and licensing boundary; `fixtures/`: labelled sample and holdout
- `baseline/`: independent reference; `pcd/`: reserved for generated artifacts
- `tests/`: negative control and acceptance; `docs/`: scope, protocol and visual

Tracking: [BRIK64-316](https://linear.app/brik64/issue/BRIK64-316/rust-perfil-de-entrada-separado-de-la-emision). The current experiment is the EU01 fixture profile; Rust-wide extraction remains unclaimed.
