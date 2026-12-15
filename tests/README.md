# Acceptance

Negative control: A duplicate record or invalid sample rate must not silently shift time.

`cargo test` checks exact EU01 round-tripping, timestamp alignment and fail-closed malformed, duplicate and timestamp-mismatch cases. The tests do not establish miniSEED compatibility, seismic interpretation or Rust language coverage.
