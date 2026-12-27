//! The batched form of event lines: canonical events, each batch closed by its marker. It is what `events.jsonl` of
//! a commit holds, and what the older releases keep on disk for the events not yet in git.
use crate::record::BatchCommit;
use fgos_store_core::{
    envelope::{sha256, Envelope},
    error::{invalid, Error},
};

/// The events of a file that has to be closed: canonical lines in batches, every batch closed by its marker,
/// nothing after the last one.
pub fn whole(bytes: &[u8]) -> Result<Vec<Envelope>, Error> {
    let (events, committed) = decode(bytes)?;
    if committed != bytes.len() {
        return Err(invalid("uncommitted immutable segment suffix"));
    }
    Ok(events)
}

/// The events of the closed batches of a log that is still appended to, and how many bytes they take. What follows
/// the last marker was never acknowledged. A marker behind a line that cannot be read proves damage, not a torn end.
pub fn committed(bytes: &[u8]) -> Result<Vec<Envelope>, Error> {
    decode(bytes).map(|(events, _)| events)
}

fn is_marker(raw: &[u8]) -> bool {
    // Only the marker has a `kind`; event payloads stay opaque.
    serde_json::from_slice::<serde_json::Value>(raw).is_ok_and(|v| v.get("kind").is_some())
}

fn decode(bytes: &[u8]) -> Result<(Vec<Envelope>, usize), Error> {
    let mut out: Vec<Envelope> = Vec::new();
    let mut pending: Vec<Envelope> = Vec::new();
    let (mut batch_start, mut offset) = (0, 0);
    let mut lines = bytes.split_inclusive(|b| *b == b'\n');
    while let Some(raw) = lines.next() {
        offset += raw.len();
        if !raw.ends_with(b"\n") {
            break;
        }
        let closes = is_marker(raw);
        let step = (|| -> Result<(), Error> {
            if !closes {
                pending.push(Envelope::parse(raw)?);
                return Ok(());
            }
            let marker: BatchCommit =
                serde_json::from_slice(raw).map_err(|e| invalid(e.to_string()))?;
            let numbered = pending
                .windows(2)
                .all(|p| p[0].seq.checked_add(1) == Some(p[1].seq));
            if marker.canonical_line()? != raw
                || !numbered
                || marker.count != pending.len() as u64
                || pending.first().map(|e| e.seq) != Some(marker.first_seq)
                || pending.last().map(|e| e.seq) != Some(marker.last_seq)
                || pending
                    .iter()
                    .any(|e| e.origin != marker.origin || e.stream != marker.stream)
                || marker.sha256 != sha256(&bytes[batch_start..offset - raw.len()])
            {
                return Err(invalid("batch marker mismatch"));
            }
            out.append(&mut pending);
            batch_start = offset;
            Ok(())
        })();
        if let Err(error) = step {
            if closes || lines.any(is_marker) {
                return Err(error);
            }
            break;
        }
    }
    Ok((out, batch_start))
}

/// One closed batch of an unbroken run of one writer's events.
pub fn batch(events: &[Envelope]) -> Result<Vec<u8>, Error> {
    let (Some(first), Some(last)) = (events.first(), events.last()) else {
        return Err(invalid("empty batch"));
    };
    let mut bytes = Vec::new();
    for event in events {
        bytes.extend(event.canonical_line()?);
    }
    let marker = BatchCommit {
        v: 4,
        kind: "batch-commit".into(),
        origin: first.origin.clone(),
        stream: first.stream.clone(),
        first_seq: first.seq,
        last_seq: last.seq,
        count: events.len() as u64,
        sha256: sha256(&bytes),
    };
    bytes.extend(marker.canonical_line()?);
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{batch, committed, whole};
    use fgos_store_core::{conformance::event, envelope::Envelope};

    fn run(from: u64, count: u64) -> Vec<Envelope> {
        (from..from + count)
            .map(|n| event('a', "project", n, &[], "x"))
            .collect()
    }

    #[test]
    fn a_batch_cut_at_any_byte_was_never_written() {
        for base in [Vec::new(), batch(&run(1, 1)).unwrap()] {
            let held = usize::from(!base.is_empty());
            let next = batch(&run(held as u64 + 1, 3)).unwrap();
            for end in 0..next.len() {
                let log = [base.as_slice(), &next[..end]].concat();
                assert_eq!(committed(&log).unwrap().len(), held, "cut at {end}");
                assert_eq!(whole(&log).is_ok(), end == 0, "cut at {end}");
            }
            let log = [base.as_slice(), &next].concat();
            assert_eq!(whole(&log).unwrap().len(), held + 3);
        }
    }

    #[test]
    fn a_marker_that_does_not_fit_its_lines_is_damage() {
        let good = batch(&run(1, 3)).unwrap();
        let mut other_bytes = good.clone();
        let at = other_bytes.windows(3).position(|w| w == b"\"x\"").unwrap();
        other_bytes[at + 1] = b'y';
        assert!(committed(&other_bytes).is_err());
    }
}
