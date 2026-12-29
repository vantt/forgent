//! What a clone does with what another one hands it: accept, set aside, withdraw, and write again.
//!
//! - An event at a free number is held, above a gap too. A held one is ignored.
//! - Another hash at a held or covered number is set aside and passed on, so that it reaches the clone that answers
//!   for that id. Nothing is dropped for being below a floor.
//! - A clone that is shown something under its own id that it did not write closes that id (see [`closing`]).
//! - A clone that closed an id writes again whatever still turns up set aside under it.
use crate::{
    envelope::Envelope,
    error::{invalid, Error},
    floor::{self, Floor, MergeRule},
    ledger::{stream_key, writer_key, LedgerId},
    lost::is_statement,
    sync::{
        closing::{self, Author, Closings},
        exchange, reading, Change, CloneIds, LedgerCopy,
    },
};

/// What the rules of one clone need besides its copy.
pub struct Context<'a> {
    pub ledger: &'a LedgerId,
    pub rules: &'a [&'a dyn MergeRule],
    /// The time of this clone's clock, for the closing event.
    pub ts: &'a str,
    /// The name events carry in `src`.
    pub src: &'a str,
    /// A new random clone id.
    pub mint: &'a mut dyn FnMut() -> Result<String, Error>,
}

/// Something under this clone's own id that it did not write, when a floor shows it rather than an event: the first
/// such number and the highest the floor covers.
#[derive(Debug, Clone, Copy)]
struct Shown {
    number: u64,
    highest: u64,
}

/// Takes events, whoever hands them over.
pub fn events(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    events: &[Envelope],
) -> Result<Change, Error> {
    let mut change = Change::default();
    // Closings first: what they withdraw is not taken, whichever way round the two arrived.
    let mut closings = Closings::of(copy);
    for event in events {
        event.validate()?;
        closings.add_event(event);
    }
    for event in events {
        if event.stream != context.ledger.as_str() || closings.retired(copy, &event.h) {
            continue;
        }
        let writer = stream_key(event);
        if event.seq <= copy.dropped(&writer) {
            continue;
        }
        let own = ids.writer(context.ledger).as_ref() == Some(&writer);
        match copy.hash_at(&writer, event.seq) {
            Some(_) if copy.holds(&writer, event.seq, &event.h) => (),
            Some(_) => change.set_aside(copy, event.clone()),
            // Its own line holds only what it wrote; the rule below decides what another copy means.
            None if own => change.set_aside(copy, event.clone()),
            None if event.seq <= copy.covered(&writer) => {
                absorb(context, copy, &mut change, event)?
            }
            None => change.hold(copy, event.clone()),
        }
    }
    settle(context, ids, copy, &mut change, None)?;
    Ok(change)
}

/// Takes another clone's floor. Its states are merged, never taken over: what is here stays.
pub fn floor(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    theirs: &Floor,
) -> Result<Change, Error> {
    if &theirs.ledger != context.ledger {
        return Err(invalid("a floor of another ledger"));
    }
    let mut change = Change::default();
    let mut closings = Closings::of(copy);
    closings.add_floor(theirs);
    let mut theirs = theirs.clone();
    floor::withdraw(&mut theirs, &closings);
    // What the floor shows under this clone's own id is judged before anything here is replaced by it.
    let shown = ids.writer(context.ledger).and_then(|own| {
        let high = copy.highest(&own);
        theirs
            .hashes
            .get(&own)
            .into_iter()
            .flatten()
            .filter(|(number, hash)| {
                **number > high
                    || copy
                        .hash_at(&own, **number)
                        .is_some_and(|held| held != *hash)
            })
            .map(|(number, _)| *number)
            .next()
            // Numbers given up without a hash above everything written here were used by another copy too.
            .or_else(|| (theirs.dropped(&own) > high).then_some(high + 1))
            .map(|number| Shown {
                number,
                highest: theirs.covers.get(&own).copied().unwrap_or(0).max(number),
            })
    });
    if shown.is_some() {
        close_own(context, ids, copy, &mut change, shown, &closings)?;
    }
    // What the floor would cover is first folded into this clone's own states, so a number that stands for another
    // event over there loses nothing here.
    let mut ours = copy.clone();
    withdraw(&mut ours, &mut Change::default(), &closings);
    let mine = floor::place(&ours, context.ledger, &theirs.covers, context.rules)?;
    let merged = floor::merge(Some(&mine), &theirs, context.rules, &closings)?;
    // Covered but not folded (deferred here, and not the other floor's version): it stays as evidence and is folded.
    let unfolded: Vec<Envelope> = copy
        .events
        .iter()
        .filter(|((writer, number), event)| {
            *number <= merged.covers.get(writer).copied().unwrap_or(0)
                && *number > merged.dropped(writer)
                && !closings.retired(copy, &event.h)
                && !merged
                    .hashes
                    .get(writer)
                    .and_then(|h| h.get(number))
                    .is_some_and(|entry| floor::stands_for(entry, &event.h))
        })
        .map(|(_, event)| event.clone())
        .collect();
    for event in &unfolded {
        change.set_aside(copy, event.clone());
    }
    change.set_floor(copy, merged);
    for event in unfolded {
        fold_in_floor(context, copy, &mut change, &event)?;
    }
    settle(context, ids, copy, &mut change, None)?;
    Ok(change)
}

/// Folds an event into the floor's states without giving it the number.
fn fold_in_floor(
    context: &mut Context<'_>,
    copy: &mut LedgerCopy,
    change: &mut Change,
    event: &Envelope,
) -> Result<(), Error> {
    let Some(mut floor) = copy.floor.clone() else {
        return Ok(());
    };
    let closings = Closings::of(copy);
    let mut folded = floor::rows_of(Some(&floor), context.rules)?;
    reading::fold_into(
        &mut folded,
        context.rules,
        &reading::counted([event], &closings),
    )?;
    floor.step = floor.step.max(floor::step_of(event));
    for state in &mut floor.states {
        if let Some(rows) = folded.0.remove(&state.fold) {
            state.rows = rows.into_values().collect();
        }
    }
    for (fold, rows) in folded.0 {
        floor.states.push(floor::FloorState {
            rule_version: context
                .rules
                .iter()
                .find(|r| r.name() == fold)
                .map_or(1, |r| r.rule_version()),
            fold,
            rows: rows.into_values().collect(),
        });
    }
    floor.states.sort_by(|a, b| a.fold.cmp(&b.fold));
    change.set_floor(copy, floor);
    Ok(())
}

/// An event for a covered number that has no hash: folded, and the number is its own again.
fn absorb(
    context: &mut Context<'_>,
    copy: &mut LedgerCopy,
    change: &mut Change,
    event: &Envelope,
) -> Result<(), Error> {
    fold_in_floor(context, copy, change, event)?;
    let Some(mut floor) = copy.floor.clone() else {
        return Ok(());
    };
    floor
        .hashes
        .entry(stream_key(event))
        .or_default()
        .insert(event.seq, event.h.clone());
    if is_statement(&event.event_type) {
        let mut closings = Closings::of(copy);
        closings.add_event(event);
        match floor
            .states
            .iter_mut()
            .find(|s| s.fold == closing::CLOSINGS_FOLD)
        {
            Some(state) => state.rows = closings.rows(),
            None => floor.states.push(floor::FloorState {
                fold: closing::CLOSINGS_FOLD.to_owned(),
                rule_version: 1,
                rows: closings.rows(),
            }),
        }
    }
    change.set_floor(copy, floor);
    Ok(())
}

fn withdraw(copy: &mut LedgerCopy, change: &mut Change, closings: &Closings) {
    let gone: Vec<(String, u64)> = copy
        .events
        .iter()
        .filter(|(_, event)| closings.retired(copy, &event.h))
        .map(|(position, _)| position.clone())
        .collect();
    for position in gone {
        change.remove(copy, position);
    }
    if let Some(mut floor) = copy.floor.clone() {
        if floor::withdraw(&mut floor, closings) {
            change.set_floor(copy, floor);
        }
    }
}

/// The set aside events of `writer` that no closing withdrew and whose number stands for something else or nothing.
fn pending<'a>(
    copy: &'a LedgerCopy,
    closings: &'a Closings,
    writer: &'a str,
) -> impl Iterator<Item = &'a Envelope> {
    copy.set_aside.values().filter(move |e| {
        stream_key(e) == writer
            && e.seq > copy.dropped(writer)
            && !closings.withdrawn(&e.h)
            && !copy.holds(writer, e.seq, &e.h)
    })
}

/// Applies the rules until nothing changes: withdraw, close the own id, take what became free, write again.
fn settle(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    change: &mut Change,
    shown: Option<Shown>,
) -> Result<(), Error> {
    let mut shown = shown;
    loop {
        let closings = Closings::of(copy);
        withdraw(copy, change, &closings);
        if close_own(context, ids, copy, change, shown.take(), &closings)? {
            continue;
        }
        // A number that became free is taken by what waited for it.
        let own = ids.writer(context.ledger);
        let free = copy
            .set_aside
            .values()
            .find(|e| {
                let writer = stream_key(e);
                own.as_ref() != Some(&writer)
                    && e.seq > copy.dropped(&writer)
                    && !closings.retired(copy, &e.h)
                    && copy.hash_at(&writer, e.seq).is_none()
            })
            .cloned();
        if let Some(event) = free {
            if event.seq <= copy.covered(&stream_key(&event)) {
                absorb(context, copy, change, &event)?;
            } else {
                change.hold(copy, event);
            }
            continue;
        }
        if !write_again(context, ids, copy, change, &closings)?
            && !let_gaps_go(context, ids, copy, change, &closings)?
        {
            return Ok(());
        }
    }
}

/// The owner's rule. Another copy of this id exists when something under it is set aside here, a floor shows it, or
/// another clone closed it. Everything held from the place the copies part is written again under a new id.
fn close_own(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    change: &mut Change,
    shown: Option<Shown>,
    closings: &Closings,
) -> Result<bool, Error> {
    let Some(own) = ids.writer(context.ledger) else {
        return Ok(false);
    };
    let evidence: Vec<u64> = pending(copy, closings, &own)
        .map(|e| e.seq)
        .chain(shown.map(|s| s.number))
        .collect();
    let span = closings.span(&own);
    if evidence.is_empty() && span.is_none() {
        return Ok(false);
    }
    let high = copy.highest(&own);
    let fork = evidence
        .iter()
        .copied()
        .chain(span.map(|s| s.0))
        .fold(high + 1, u64::min)
        .max(1);
    let highest = evidence
        .iter()
        .copied()
        .chain(shown.map(|s| s.highest))
        .chain(span.map(|s| s.1))
        .fold(high, u64::max);
    let again: Vec<Envelope> = copy
        .events
        .range((own.clone(), fork)..=(own.clone(), u64::MAX))
        .map(|(_, event)| event.clone())
        .collect();
    let new = (context.mint)()?;
    let written = closing::write(
        &Author {
            clone: &new,
            src: context.src,
            ts: context.ts,
        },
        context.ledger,
        copy.highest(&writer_key(&new, context.ledger.as_str())),
        &own,
        fork,
        highest,
        &again,
        closings,
    )?;
    if let Some(old) = ids.current.replace(new) {
        ids.former.insert(old);
    }
    change.new_clone_id = true;
    // The statement is held before anything is removed, so what it withdraws is known from here on.
    for event in written {
        change.hold(copy, event);
    }
    withdraw(copy, change, &Closings::of(copy));
    Ok(true)
}

/// The closer's rule: under an id this clone closed, keep what is held and write the other version again. In a
/// ledger that holds no closing of that id yet (the id was closed for what another ledger showed, or a rebuild left
/// it behind), what is held here from the number the copies part is this clone's own line, so it is that which is
/// written again, as the rule of the own id does: a copy that only this disk holds still reaches the durable place.
fn write_again(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    change: &mut Change,
    closings: &Closings,
) -> Result<bool, Error> {
    let Some(current) = ids.current.clone() else {
        return Ok(false);
    };
    for former in &ids.former {
        let writer = writer_key(former, context.ledger.as_str());
        let Some(other) = pending(copy, closings, &writer).next().cloned() else {
            continue;
        };
        let (fork, highest, again) = if closings.span(&writer).is_none() {
            let fork = pending(copy, closings, &writer)
                .map(|e| e.seq)
                .min()
                .unwrap_or(other.seq);
            let again: Vec<Envelope> = copy
                .events
                .range((writer.clone(), fork)..=(writer.clone(), u64::MAX))
                .map(|(_, event)| event.clone())
                .collect();
            let highest = pending(copy, closings, &writer)
                .map(|e| e.seq)
                .fold(copy.highest(&writer), u64::max);
            if again.is_empty() {
                (other.seq, other.seq, vec![other])
            } else {
                (fork, highest, again)
            }
        } else {
            (other.seq, other.seq, vec![other])
        };
        let written = closing::write(
            &Author {
                clone: &current,
                src: context.src,
                ts: context.ts,
            },
            context.ledger,
            copy.highest(&writer_key(&current, context.ledger.as_str())),
            &writer,
            fork,
            highest,
            &again,
            closings,
        )?;
        for event in written {
            change.hold(copy, event);
        }
        return Ok(true);
    }
    Ok(false)
}

/// The closer's other rule: an event of a closed id held above a gap that no closing names would wait for good, so
/// a further closing names the gap. A number that does turn up later is still taken and still waited for.
fn let_gaps_go(
    context: &mut Context<'_>,
    ids: &mut CloneIds,
    copy: &mut LedgerCopy,
    change: &mut Change,
    closings: &Closings,
) -> Result<bool, Error> {
    let Some(current) = ids.current.clone() else {
        return Ok(false);
    };
    for former in &ids.former {
        let writer = writer_key(former, context.ledger.as_str());
        let reach = exchange::reach(copy, closings, &writer);
        let highest = copy.highest(&writer);
        if highest <= reach {
            continue;
        }
        let written = closing::write(
            &Author {
                clone: &current,
                src: context.src,
                ts: context.ts,
            },
            context.ledger,
            copy.highest(&writer_key(&current, context.ledger.as_str())),
            &writer,
            reach + 1,
            highest,
            &[],
            closings,
        )?;
        for event in written {
            change.hold(copy, event);
        }
        return Ok(true);
    }
    Ok(false)
}
