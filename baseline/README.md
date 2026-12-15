# Independent baseline

Compare timestamps and exact decoded samples with an independently pinned reader.

`baseline/reference.py` independently computes sample timestamps and alignment from the fixture fields. It intentionally does not import the Rust crate. Agreement is evidence for the frozen fixture contract only.
