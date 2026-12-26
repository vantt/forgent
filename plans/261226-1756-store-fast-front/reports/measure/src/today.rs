//! Today's whole read of one ledger, and its parts.

use crate::{
    db::{queue_fold, work_event, PROJECT, WORK},
    load, median, ms,
    scratch::{Repo, Scratch, ORIGIN},
    Res,
};
use fgos_event_store::{
    append::Positions,
    checkpoint::Checkpoint,
    cursor::Cursor,
    envelope::{line, Envelope},
    layout::StreamId,
    order::{order, stream_key},
    read::read_checkpointed,
};
use fgos_git::{Inspect, RefPrefix};
use fgos_work_item::model::view::View;
use serde::{Deserialize, Serialize};
use std::{path::Path, process::Command, time::Instant};

/// Child process: one read, timed inside. Arguments: scratch root, machine, ledger, checkpoint path or `-`.
pub fn read_once(args: &[String]) -> Res<()> {
    let [root, machine, ledger, checkpoint] = args else {
        return Err("read-once <root> <machine> <ledger> <checkpoint|->".into());
    };
    let started = Instant::now();
    let repo = Repo::open(Path::new(root))?;
    let (result, continued) = if checkpoint == "-" {
        (repo.read(machine, ledger)?, false)
    } else {
        let streams = [StreamId::parse(ledger)?];
        let cursor = Cursor::default();
        let file = Checkpoint {
            path: checkpoint.into(),
            reuse: true,
        };
        let result = read_checkpointed(
            &repo.driver,
            &repo.handle,
            repo.request(machine, &streams, &cursor),
            None,
            &file,
            None,
        )?;
        let continued = result.checkpoint.continued;
        (result, continued)
    };
    println!(
        "{} {} {} {continued}",
        ms(started),
        result.sequence.len(),
        result.legacy.len()
    );
    Ok(())
}

fn child(scratch: &Scratch, ledger: &str, checkpoint: &str) -> Res<(f64, usize, usize, bool)> {
    let out = Command::new(std::env::current_exe()?)
        .arg("read-once")
        .arg(&scratch.root)
        .args([&scratch.machine, ledger, checkpoint])
        .output()?;
    if !out.status.success() {
        return Err(format!("read-once: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    let text = String::from_utf8(out.stdout)?;
    let mut fields = text.split_whitespace();
    let mut next = || fields.next().ok_or("short answer");
    Ok((
        next()?.parse()?,
        next()?.parse()?,
        next()?.parse()?,
        next()?.parse()?,
    ))
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct File {
    v: u8,
    store_id: String,
    cursor: Cursor,
    events: Vec<Envelope>,
}

/// The parts of a checkpointed read, from a copy of the crate's logic: its loader and writer are private.
fn parts(scratch: &Scratch, ledger: &str, checkpoint: &Path) -> Res<()> {
    let repo = Repo::open(&scratch.root)?;
    let mut samples: [Vec<f64>; 5] = Default::default();
    for _ in 0..3 {
        let started = Instant::now();
        let prefixes = [
            "refs/fgos/events/",
            "refs/fgos/branch-events/",
            "refs/fgos/local-events/",
            "refs/fgos/remotes/",
            "refs/fgos/legacy",
        ]
        .iter()
        .map(|p| RefPrefix::parse(p).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
        repo.driver
            .list_refs(&repo.handle, &prefixes, None, 1024)
            .map_err(|e| format!("{e:?}"))?;
        samples[0].push(ms(started));

        let started = Instant::now();
        let file: File = serde_json::from_slice(&std::fs::read(checkpoint)?)?;
        let cursor = Cursor::parse(&line(&file.cursor)?)?;
        let mut cover = Positions::new();
        for event in &file.events {
            let high = cover.entry(stream_key(event)).or_insert(event.seq);
            *high = (*high).max(event.seq);
        }
        if cover != cursor.cover || file.store_id != ORIGIN {
            return Err("checkpoint copy disagrees with the file".into());
        }
        samples[1].push(ms(started));

        let started = Instant::now();
        fgos_event_store::walk::check_contiguous(&file.events, &Positions::new())?;
        let ordered = order(&file.events, &Positions::new(), true)?;
        samples[2].push(ms(started));

        let pairs: Vec<(String, Vec<u8>)> = ordered
            .events
            .iter()
            .map(|e| Ok((e.event_type.clone(), serde_json::to_vec(&e.payload)?)))
            .collect::<Res<_>>()?;
        let started = Instant::now();
        fold(ledger, &pairs)?;
        samples[3].push(ms(started));

        let started = Instant::now();
        let bytes = serde_json::to_vec(&file)?;
        let dir = scratch.dir("copy")?;
        fgos_durable_file::replace_durably(&dir, "checkpoint.json", &bytes)
            .map_err(|e| e.to_string())?;
        samples[4].push(ms(started));
    }
    let names = [
        "git ref listing",
        "checkpoint load (copy)",
        "ordering, validation and concurrent pairs (copy)",
        "fold",
        "file write (copy)",
    ];
    for (name, values) in names.iter().zip(samples) {
        println!("    part {name}: {:.0} ms", median(values));
    }
    Ok(())
}

/// The owner's public fold for work items; a stand-in that reads every payload for `project`.
pub fn fold(ledger: &str, events: &[(String, Vec<u8>)]) -> Res<()> {
    if ledger == WORK {
        let mut view = View::default();
        for (at, (kind, payload)) in events.iter().enumerate() {
            view.apply_converging(at as u64 + 1, &work_event(kind, payload)?);
        }
        std::hint::black_box(view.items.len());
    } else {
        std::hint::black_box(queue_fold(events)?.len());
    }
    Ok(())
}

pub fn measure(scratch: &Scratch) -> Res<()> {
    println!(
        "median of 3 samples; `cold` walks from zero, `warm` continues from a checkpoint file"
    );
    for (ledger, legacy) in [
        (PROJECT, true),
        (PROJECT, false),
        (WORK, true),
        (WORK, false),
    ] {
        scratch.head(legacy)?;
        let file = scratch
            .dir("checkpoint")?
            .join(format!("{}-{legacy}.json", ledger.replace(':', "-")));
        let file_text = file.to_str().ok_or("path is not UTF-8")?;
        let mut cold = Vec::new();
        let mut count = (0, 0);
        for _ in 0..3 {
            let (time, events, legacy_events, _) = child(scratch, ledger, "-")?;
            cold.push(time);
            count = (events, legacy_events);
        }
        if legacy && ledger == PROJECT && count.1 == 0 {
            return Err("the read with the legacy ref returned no legacy event".into());
        }
        child(scratch, ledger, file_text)?;
        let mut warm = Vec::new();
        for _ in 0..3 {
            let (time, _, _, continued) = child(scratch, ledger, file_text)?;
            if !continued {
                return Err("the warm read did not continue from its checkpoint".into());
            }
            warm.push(time);
        }
        println!(
            "  {ledger}, {} the legacy ref: {} events + {} legacy; cold {:.0} ms, warm {:.0} ms; load {}",
            if legacy { "with" } else { "without" },
            count.0,
            count.1,
            median(cold),
            median(warm),
            load()
        );
        if legacy {
            parts(scratch, ledger, &file)?;
        }
    }
    Ok(())
}
