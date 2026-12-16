# Release comparison · earth-unmuted

## v0.1.9 · New circuit representation, unchanged outcomes

[Source revision](https://github.com/brik64/earth-unmuted/tree/8df51d3d8bb5bbab8ed75e2aef3cfaf5c8d59ad3) · [Signed CLI](https://github.com/brik64/brik64/releases/tag/v0.1.9) · Profile `rust-align-v1` · Workspace checked 2026-12-16T05:30:14.900Z

We ran the public macOS arm64 CLI on the pinned checkout and validated the same five cases in Workspace. Compared with v0.1.8 on that checkout, all five PCD hashes changed as the decisions moved to monomer circuits with explicit EVA composition. Inputs, expected integers, observed values and verdicts stayed the same. The profile did not gain or lose cases.

| Case | Expected | Observed | CLI | Workspace | PCD SHA-256 |
| --- | ---: | ---: | --- | --- | --- |
| `aligned_eu01_contract` | 1000000 | 1000000 | PASS | PASS | `7c77d38824da323aaea4f8b5f80e9cd9892023cb04d1a6d597d0ad58d5dbdc1a` |
| `holdout_eu01_row` | 3000000 | 3000000 | PASS | PASS | `51cfd419f74e461d508e9f40dee2ca2c699450a901e365aa638b734d35b67085` |
| `physical_hz_contract_reject` | 3000000000 | 3000000 | REJECT | REJECT | `51cfd419f74e461d508e9f40dee2ca2c699450a901e365aa638b734d35b67085` |
| `duplicate_station_reject` | -1 | -1 | PASS | PASS | `6ead273bca20ced71d2b1c79a87f0a902385a3956a1a47344c20efeab5367e60` |
| `rate_mismatch_reject` | -1 | -1 | PASS | PASS | `6ead273bca20ced71d2b1c79a87f0a902385a3956a1a47344c20efeab5367e60` |

All five CLI hashes matched the saved Workspace receipts. Compare cases by source revision, case ID and expectation. Different cases can share the same circuit. A verdict applies only to the tested input. The hosted receipts did not identify a specific engine binary.

- Blueprint SHA-256 `95b00adbef727162ea7fba5fe26e56e10e8fbd7f51b0ab13d1fe2f6321742504`
- EVA library SHA-256 `2c06ad237836b69859e32369adb4527076d0273a07e75b1ff681721ce02f7a8f`
- Skipped cases: 0. Files outside the profile: 0.

## v0.1.8 · first extraction baseline

[Source](https://github.com/brik64/earth-unmuted/tree/330f877d3915e5474e79ae126e9492428504b0e9) · [CLI](https://github.com/brik64/brik64/releases/tag/v0.1.8) · profile `rust-align-v1`

The signed macOS arm64 CLI and Workspace produced matching case hashes and outcomes for this profile. PASS means the observed integer matched the case expectation. At 1,000 millihertz, sample 3 belongs at 3,000,000,000 ns. The implementation returns 3,000,000 ns. Preserve the physical expectation separately from the implementation check.

| Case | Expected | Observed | Verdict | PCD SHA-256 |
| --- | ---: | ---: | --- | --- |
| aligned_eu01_contract | 1000000 | 1000000 | PASS | `b7761db9e3f58de947f72da1caaf0726dcbbd682604d33cc6d63520e1227b843` |
| holdout_eu01_row | 3000000 | 3000000 | PASS | `110af5e96a22de128b6982f88496c9017c6fd8af293252676d1d228b71633fe8` |
| physical_hz_contract_reject | 3000000000 | 3000000 | REJECT | `110af5e96a22de128b6982f88496c9017c6fd8af293252676d1d228b71633fe8` |
| duplicate_station_reject | -1 | -1 | PASS | `34ba7184da361482643b28a727f02e9759381782f47510630e41d5384644e59c` |
| rate_mismatch_reject | -1 | -1 | PASS | `34ba7184da361482643b28a727f02e9759381782f47510630e41d5384644e59c` |

Source digest `d5c4790a7637d7e00192887d5b0ac597896ecf06d59ff4715e25ccb805af8cc4`

Case contract digest `7d1b07b32501abba52693c3ac540543537a00014e9766eca025781c0e28c2807`

## Next run

Append the date, release, engine identity, source commit, profile, unsupported paths and per-case CLI and Workspace evidence. Keep the table above intact. Repeat both versions on identical inputs if the source or contract changes. Record unchanged results explicitly. Investigate any changed hash, lost case or new decision before classifying a regression or improvement.

For each available emission target, keep the PCD digest, compiler and runtime versions, generated code digest and independent tests. Report unsupported paths, build errors, runtime failures and counterexamples. A match on a closed case only establishes that case.
