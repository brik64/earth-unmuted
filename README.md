![BRIK64. Clocks agree. Both: wrong. Three seconds went by. The software counted three milliseconds.](brand/banner.jpg)

# Earth, Unmuted

**Rust · waveform alignment · BRIK64 reference experiment**

[Run the experiment](#run-it-locally) · [Test cases](fixtures/cases.json) · [Protocol](docs/PROTOCOL.md) · [Silent Errors](https://github.com/brik64/silent-errors-ai-science) · [BRIK64](https://brik64.tech/)

## Two programs agree. Their clocks run 1,000 times too fast.

**Open finding.** Both implementations put the fourth sample at +3 milliseconds. The declared rate of 1,000 mHz places it at +3 seconds. The existing tests pass because their expected timestamps carry the same unit error.

At blue hour, a field station can look almost motionless. The mountain is dark, the instrument cabinet is quiet, and the cable run disappears into the ground. Underneath that stillness, a sensor is turning movement into a sequence of numbers. A second station is doing the same thing several kilometres away. Later, someone will ask whether the two records describe the same moment.

That question sounds simple until one timestamp is shifted by a nanosecond, one sample rate is expressed in a different unit, or two records carry the same station name. A waveform can remain plausible while its alignment is wrong. The failure is especially easy to miss when a downstream program has enough data to draw a convincing line.

Earth, Unmuted is a small, deliberately bounded experiment about that boundary. It decodes a documented synthetic frame called **EU01**, checks the fields that determine time, and aligns integer samples from distinct stations. The project is designed to make the decision visible and reproducible. It does not claim to decode miniSEED, interpret earthquakes, or cover the Rust language in general.

![Hands installing a seismometer on a rocky field site](docs/figures/field.jpg)

## TL;DR

- `src/lib.rs` contains the Rust source contract.
- EU01 is a small documented fixture format. It is not miniSEED.
- Two synthetic stations, `ALFA` and `BRAVO`, share a 1000 millihertz rate and a common start time.
- The implementation decodes records, rejects malformed frames, and aligns exact integer samples.
- `baseline/reference.py` is an independent Python oracle. It does not import the Rust crate.
- `fixtures/cases.json` freezes the inputs, expected timestamps, negative controls and one holdout row.
- `cargo test --locked --offline` and `python3 -m tests.compare` run the local checks.
- `pcd/` is reserved for generated PCDs. There are no hand-written PCD results in this repository.

The current result is local reference evidence for one narrow contract. It is a useful starting point for Logic Blueprint extraction, not a certificate of a production seismic pipeline.

## Why this matters

Time is part of the meaning of a measurement. A sample with value `12` is not fully described by the value alone. It also has a station, a sampling rate, a start time and a position in the sequence. If those fields disagree, placing the value on a shared timeline can manufacture a relationship that the records do not support.

The dangerous cases are often quiet:

1. A record is decoded successfully but uses the wrong rate.
2. Two stations begin at different times and are treated as simultaneous.
3. A duplicate station is accepted as if it were an independent observation.
4. A malformed frame is shortened and the missing bytes are treated as a zero.

None of these failures needs to crash a chart renderer. A graph may still look smooth. Earth, Unmuted makes the boundary explicit and turns each condition into an observable decision.

## Purpose and research questions

This repository supports a focused engineering question:

> Can a small, deterministic waveform contract reject ambiguous alignment before it becomes a plausible-looking result?

The experiment asks five narrower questions.

1. Can the EU01 frame be encoded and decoded without changing the station, rate, start time or samples?
2. Does alignment produce the expected nanosecond timestamps from a fixed millihertz rate?
3. Are samples from each station placed at the same index without reordering or interpolation?
4. Do duplicate station names, unequal starts, unequal rates and unequal lengths fail closed?
5. Does an independently written reference agree with the Rust implementation on the frozen fixture and its negative control?

These are deliberately smaller questions than “does the system understand seismology?” The latter is outside the evidence in this repository.

## The EU01 contract

EU01 begins with the four-byte magic value `EU01`. A frame then contains the station name length, UTF-8 station name, an unsigned 32-bit sample rate in millihertz, a signed 64-bit start timestamp in nanoseconds, an unsigned 16-bit sample count and signed 32-bit little-endian samples.

The Rust decoder accepts a frame only when all fields are present and structurally valid. It rejects an unknown magic value, an empty or invalid station name, a zero sample rate, an impossible sample count and trailing bytes after the final sample. The encoder applies the same basic limits before writing a frame.

The format is intentionally small enough to read in one sitting. That gives the review a clear object. It is not an attempt to reproduce the breadth of an established seismic interchange format.

## Alignment rule

`align` receives a non-empty list of records. The first record establishes the shared sample rate and start time. Every other record must satisfy the same conditions:

- the sample rate is non-zero and equal to the first record;
- the start timestamp is identical;
- the sample count is identical;
- the station name is unique.

### Reproduce the timing error

The code divides one billion nanoseconds by the numeric rate. That calculation expects hertz. The EU01 field stores millihertz. At 1,000 mHz, one full second separates consecutive samples.

| Index | Frozen offset | Offset implied by the unit |
|---:|---:|---:|
| 0 | 0 ms | 0 s |
| 1 | 1 ms | 1 s |
| 2 | 2 ms | 2 s |
| 3 | 3 ms | 3 s |

Run the following check from the repository root. It derives the interval directly from the unit definition, independently of both implementations.

```sh
python3 - <<'PY'
import json
from pathlib import Path
case = json.loads(Path("fixtures/cases.json").read_text())["aligned"]
times = case["expected_timestamps_ns"]
stored = times[1] - times[0]
physical = 1_000_000_000_000 // case["sample_rate_millihz"]
print("Stored step (ns)", stored, "Required step (ns)", physical)
assert physical == stored * 1000, "Revisit the documented discrepancy"
PY
```

The assertion reproduces the discrepancy. A corrected implementation should compare the two intervals for equality and specify how to handle fractional nanoseconds. The frozen timestamps below preserve the original behavior for review.

The output contains one row per sample index. Each row carries the timestamp and a vector of values in the same order as the input records. There is no interpolation, missing-value substitution or station-name sorting hidden in this operation.

## A concrete fixture

The frozen fixture uses two labelled synthetic records.

```json
{
  "sample_rate_millihz": 1000,
  "start_ns": 1700000000000000000,
  "stations": [
    {"station": "ALFA", "samples": [12, -4, 18, 3]},
    {"station": "BRAVO", "samples": [8, 2, 11, 5]}
  ]
}
```

The expected timestamps are:

```text
1700000000000000000
1700000000001000000
1700000000002000000
1700000000003000000
```

At the final index, the aligned row is timestamp `1700000000003000000` with values `[3, 5]`. The value pair is not a scientific interpretation. It is an exact fixture obligation that lets the two implementations compare the same thing.

![ALFA and BRAVO samples at indices 0 through 3. The time discrepancy is shown separately above.](docs/figures/results.svg)

The chart is a view of the fixture, not a recording from a real station. Keeping that distinction in the README is part of the experiment. A clear picture should make the scope easier to understand, not make the evidence sound larger than it is.

## Negative controls

The project includes negative controls that should be rejected before alignment can produce rows.

### Duplicate station

If the second record is renamed `ALFA`, the names no longer identify two independent records. The Rust implementation returns `AlignError::DuplicateStation`; the Python oracle raises `ValueError("duplicate station")`.

### Rate mismatch

The fixture records a rate-mismatch value of `2000` millihertz. A record at that rate does not share the same sampling interval. The implementation returns `AlignError::DifferentRate`.

### Start mismatch

The fixture also records a timestamp one nanosecond after the common start. It is intentionally tiny because a large offset would be easy to notice. The implementation returns `AlignError::DifferentStart`.

### Malformed frame

The Rust unit suite passes the truncated bytes `EU01` to the decoder. The result is `DecodeError::Truncated`. There is no fallback record and no implicit zero-padding.

The fixture reserves one aligned row as a holdout for the reference comparison. It is not a claim about a hidden real-world event. It is a small check that the independent path can reproduce a row that was not used as the main illustrative sentence.

## Two implementations, one narrow question

The baseline is intentionally separate from the Rust source. `baseline/reference.py` reconstructs timestamps with integer division and checks station uniqueness, sample rate, common start and equal lengths. It does not call Rust, execute the Rust binary or import its functions.

`tests/compare.py` builds records from the frozen JSON, asks the Python oracle to align them, compares all expected timestamps, checks the holdout values and exercises the duplicate-station control. The Rust unit tests cover exact encode/decode round-tripping, monotonic timestamp spacing, duplicate and start mismatch errors, malformed input and a basic aligned row.

Agreement between these paths is evidence for the frozen fixture contract. It does not establish that either implementation handles every valid waveform file, every timestamp range or every Rust or Python program.

## Method and evidence boundary

Before a future extraction run, pin the source revision, runtime, input hash, fixture hash and observable obligations. Retain unresolved obligations in the denominator. Compare generated PCDs against the independent reference and keep the holdout separate from the examples used to explain the method.

The current repository records the method in [`docs/PROTOCOL.md`](docs/PROTOCOL.md). The provenance boundary is in [`data/README.md`](data/README.md). No station waveform data is bundled. The EarthScope FDSN endpoint listed in the metadata is a candidate source for a future, separately reviewed import. Any such import would need its retrieval date, source revision, licence, hash and train/holdout split recorded before it could enter a claim-bearing fixture.

The project does not use a manually authored PCD as a substitute for source extraction. The `pcd/` directory is reserved for generated PCD and signed Blueprint metadata. That directory is currently empty of hand-written seed results.

## What this experiment does not claim

Earth, Unmuted is not:

- a miniSEED decoder;
- a seismic event detector or earthquake classifier;
- a waveform denoiser, interpolator or audio renderer;
- a station-data archive;
- a proof of physical correctness for an instrument;
- a general Rust extractor or a general Python oracle;
- evidence that an arbitrary binary frame is safe to parse.

The EU01 boundary is deliberate. A separately reviewed miniSEED adapter remains planned. Seismic interpretation also remains planned. Those future steps would introduce new semantics and therefore require new fixtures, independent references and fresh evidence.

## Run it locally

Rust 2021 and a recent stable toolchain are enough for the unit checks. The commands below avoid network access after dependencies are available.

```bash
cargo test --locked --offline
python3 -m tests.compare
```

The first command exercises the Rust contract. The second runs the independent Python comparison from the repository root. A successful local run should report the Rust tests passing and:

```text
earth-unmuted: independent timestamp/alignment oracle PASS
```

To inspect the frame boundary, read `src/lib.rs` beside [`docs/PROTOCOL.md`](docs/PROTOCOL.md). To inspect the frozen inputs, read [`fixtures/cases.json`](fixtures/cases.json). To understand the independent path, read [`baseline/reference.py`](baseline/reference.py) before reading the comparison script.

## Relationship to BRIK64

BRIK64 is building Logic Infrastructure for making software decisions explicit, reviewable and reproducible. Earth, Unmuted is a small reference project in that direction. Its source contains a finite decision structure: accept or reject a frame, then align values only when the shared invariants hold.

The next useful integration step is to let the BRIK64 CLI inspect this Rust source and produce a Logic Blueprint that preserves those checks, their data fields, the negative controls and the independent reference. The generated PCD should remain traceable to the source revision and fixture hash. A Blueprint would make the relationships easier to review, but it would not turn this bounded experiment into a seismic certification.

Read more about [BRIK64](https://brik64.tech/) and the [Silent Errors study](https://github.com/brik64/silent-errors-ai-science).

## Inspect with BRIK64 CLI v0.1.8

The supported BRIK64 v0.1.8 profile can extract the reviewed EU01 alignment decision from this repository:

```bash
brik64 extract . --out ../earth-unmuted-blueprint
```

Open the generated Markdown, Mermaid and JSON views in the output directory. Add `--validate` when you want the closed PCD cases checked by the hosted validator:

```bash
brik64 extract . --out ../earth-unmuted-blueprint --validate
```

The extraction profile is bounded to the EU01 frame and alignment decision represented by `src/lib.rs`. It does not claim general Rust coverage, miniSEED support or seismic interpretation. Workspace is the preferred place to review the visual Blueprint. The v0.1.9 review contract uses Markdown, Mermaid and JSON as its agent-facing outputs.

## v0.1.8 evidence baseline

The baseline source revision is `330f877`, evaluated with CLI v0.1.8 and the `rust-align-v1` profile. The run produced five PCD cases: four PASS cases and one deliberate REJECT exposing the millihertz-to-time unit discrepancy. The independent Python oracle and the Workspace run are part of the release evidence linked from the [v0.1.8 release](https://github.com/brik64/brik64/releases/tag/v0.1.8).

For each future version, record the source revision, CLI and engine versions, profile name, fixture and source hashes, every PCD hash, expected and observed values, verdicts, skipped cases and the comparison with the previous baseline. If the result is unchanged, record that explicitly. If extraction improves or a case becomes unsupported, record the change and its reason.

## Fork and experiment

This repository is a bounded reference for learning, comparison and Logic Blueprint experiments. Fork it freely and keep your own research branch. The project does not run an open collaboration programme or promise to merge upstream changes.

Run the local checks from the repository root:

```bash
cargo test --locked --offline
python3 -m tests.compare
```

When a fork changes the Rust source, Python oracle, EU01 frame, fixture, units or alignment rule, record the commit, runtime, fixture hash, expected results and observed results. Keep malformed frames, rate mismatches, duplicate stations and the reserved holdout visible. Do not add credentials, personal data, station telemetry, unlicensed material or hand-written PCDs described as generated.

Useful fork experiments include adding a labelled boundary case, writing an independent oracle, comparing a new CLI extraction profile, or testing how a unit correction changes the timestamp discrepancy. A broader Rust or seismic-format claim requires a new profile and new evidence. An upstream pull request is optional and may be declined when it falls outside this narrow reference scope.

For AI-assisted changes, review the complete diff and run the local commands before drawing a conclusion. Read [CONTRIBUTING.md](CONTRIBUTING.md) for the repository rules and [SECURITY.md](SECURITY.md) for private reports.

## A compact review checklist

When reviewing a change, ask:

1. Is the frame magic, station, rate, start time and sample count still parsed in the documented order?
2. Does malformed or trailing input fail closed?
3. Can two records with different rates or starts ever be aligned?
4. Can a duplicate station silently become a second observation?
5. Does the independent Python path still agree with the Rust path on the frozen fixture?
6. Are new claims supported by a fixture, an oracle and a recorded comparison?

The central question is modest and useful: when two numbers are placed on one timeline, can we show why they belong there?

## License and status

The crate and repository are available under the [MIT License](LICENSE), as declared in [`Cargo.toml`](Cargo.toml). The current project status is `bounded-reference`, with local-reference tests and synthetic labelled records only. Generated PCDs, a reviewed miniSEED adapter and broader scientific claims are future work.

---

*The cover and field scene are AI-generated illustrations. The chart uses the synthetic values in [the project fixtures](fixtures/cases.json).*
