# Release comparison · earth-unmuted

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
