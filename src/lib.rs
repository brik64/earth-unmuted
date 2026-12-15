//! Earth, Unmuted: a bounded waveform record contract.
//!
//! The wire format here is a small documented fixture format (`EU01`), not a
//! miniSEED implementation. That boundary is deliberate: this repository can
//! test timestamp/sample invariants without claiming a general seismic parser.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub station: String,
    pub sample_rate_millihz: u32,
    pub start_ns: i64,
    pub samples: Vec<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError { Truncated, BadMagic, BadStation, InvalidRate, InvalidCount }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlignError { Empty, InvalidRate, DuplicateStation, DifferentStart, DifferentRate, DifferentLength }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aligned { pub index: usize, pub timestamp_ns: i64, pub values: Vec<i32> }

fn take<'a>(input: &'a [u8], cursor: &mut usize, count: usize) -> Result<&'a [u8], DecodeError> {
    let end = cursor.checked_add(count).ok_or(DecodeError::Truncated)?;
    let value = input.get(*cursor..end).ok_or(DecodeError::Truncated)?;
    *cursor = end;
    Ok(value)
}

pub fn encode_record(record: &Record) -> Result<Vec<u8>, DecodeError> {
    if record.station.is_empty() || record.station.len() > u8::MAX as usize { return Err(DecodeError::BadStation); }
    if record.sample_rate_millihz == 0 { return Err(DecodeError::InvalidRate); }
    if record.samples.len() > u16::MAX as usize { return Err(DecodeError::InvalidCount); }
    let mut out = Vec::with_capacity(19 + record.station.len() + record.samples.len() * 4);
    out.extend_from_slice(b"EU01");
    out.push(record.station.len() as u8);
    out.extend_from_slice(record.station.as_bytes());
    out.extend_from_slice(&record.sample_rate_millihz.to_le_bytes());
    out.extend_from_slice(&record.start_ns.to_le_bytes());
    out.extend_from_slice(&(record.samples.len() as u16).to_le_bytes());
    for sample in &record.samples { out.extend_from_slice(&sample.to_le_bytes()); }
    Ok(out)
}

pub fn decode_record(input: &[u8]) -> Result<Record, DecodeError> {
    let mut cursor = 0;
    if take(input, &mut cursor, 4)? != b"EU01" { return Err(DecodeError::BadMagic); }
    let station_len = take(input, &mut cursor, 1)?[0] as usize;
    if station_len == 0 { return Err(DecodeError::BadStation); }
    let station = std::str::from_utf8(take(input, &mut cursor, station_len)?).map_err(|_| DecodeError::BadStation)?.to_owned();
    let rate = u32::from_le_bytes(take(input, &mut cursor, 4)?.try_into().unwrap());
    if rate == 0 { return Err(DecodeError::InvalidRate); }
    let start = i64::from_le_bytes(take(input, &mut cursor, 8)?.try_into().unwrap());
    let count = u16::from_le_bytes(take(input, &mut cursor, 2)?.try_into().unwrap()) as usize;
    let mut samples = Vec::with_capacity(count);
    for _ in 0..count { samples.push(i32::from_le_bytes(take(input, &mut cursor, 4)?.try_into().unwrap())); }
    if cursor != input.len() { return Err(DecodeError::InvalidCount); }
    Ok(Record { station, sample_rate_millihz: rate, start_ns: start, samples })
}

pub fn align(records: &[Record]) -> Result<Vec<Aligned>, AlignError> {
    let first = records.first().ok_or(AlignError::Empty)?;
    if first.sample_rate_millihz == 0 { return Err(AlignError::InvalidRate); }
    if records.iter().any(|r| r.sample_rate_millihz == 0) { return Err(AlignError::InvalidRate); }
    if records.iter().any(|r| r.start_ns != first.start_ns) { return Err(AlignError::DifferentStart); }
    if records.iter().any(|r| r.sample_rate_millihz != first.sample_rate_millihz) { return Err(AlignError::DifferentRate); }
    if records.iter().any(|r| r.samples.len() != first.samples.len()) { return Err(AlignError::DifferentLength); }
    for (i, left) in records.iter().enumerate() { if records[..i].iter().any(|prior| prior.station == left.station) { return Err(AlignError::DuplicateStation); } }
    let step = 1_000_000_000i64 / first.sample_rate_millihz as i64;
    Ok((0..first.samples.len()).map(|index| Aligned { index, timestamp_ns: first.start_ns + step * index as i64, values: records.iter().map(|record| record.samples[index]).collect() }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn station(name: &str, values: &[i32]) -> Record { Record { station: name.into(), sample_rate_millihz: 1000, start_ns: 1_700_000_000_000_000_000, samples: values.into() } }

    #[test] fn roundtrip_is_exact() { let record = station("EU01", &[1, -2, 3]); assert_eq!(decode_record(&encode_record(&record).unwrap()).unwrap(), record); }
    #[test] fn alignment_has_monotonic_timestamps() { let rows = align(&[station("A", &[1,2]), station("B", &[3,4])]).unwrap(); assert_eq!(rows[1].timestamp_ns - rows[0].timestamp_ns, 1_000_000); assert_eq!(rows[0].values, vec![1,3]); }
    #[test] fn duplicate_and_mismatch_are_rejected() { assert_eq!(align(&[station("A", &[1]), station("A", &[2])]), Err(AlignError::DuplicateStation)); let mut bad = station("B", &[2]); bad.start_ns += 1; assert_eq!(align(&[station("A", &[1]), bad]), Err(AlignError::DifferentStart)); }
    #[test] fn malformed_frames_fail_closed() { assert_eq!(decode_record(b"EU01"), Err(DecodeError::Truncated)); assert_ne!(align(&[station("A", &[1])]).unwrap()[0].values, vec![99]); }
}
