//! Offline replay for one agreement, one source lot, one recipient and one booked slot.
use qazna::{
    lifecycle::{LotBalance, LotBook},
    mathematics::MathError,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeMap, error::Error};

const EVIDENCE: &str = include_str!("../../fixtures/bilateral-wheat.json");

#[derive(Deserialize)]
struct Evidence {
    reported_dispatch: Dispatch,
    mirror_trade: MirrorTrade,
}
#[derive(Deserialize)]
struct Dispatch {
    tonnes: u64,
}
#[derive(Deserialize)]
struct MirrorTrade {
    exporter_kg: u64,
    importer_kg: u64,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
enum Party {
    Sender,
    Receiver,
    Carrier,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
enum Action {
    Approve,
    Dispatch,
    Receive(u64),
    DocumentLoss(u64),
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq)]
struct Event {
    id: u64,
    day: u32,
    party: Party,
    action: Action,
}

struct Agreement {
    opening_kg: u64,
    domestic_reserve_kg: u64,
    shipment_kg: u64,
    receiver_space_kg: u64,
    slot_kg: u64,
    departure_day: u32,
    arrival_day: u32,
    expires_day: u32,
}

// A journal belongs to one immutable agreement. Duplicate IDs are compared
// before applying time or stock changes, including after a delayed retry.
fn replay(terms: &Agreement, events: &[Event]) -> Result<LotBalance, MathError> {
    let mut book = LotBook::default();
    book.begin_period(0)?;
    book.supply(1, terms.opening_kg, terms.expires_day)?;
    let mut seen = BTreeMap::new();
    let mut day = 0;
    let mut sender = false;
    let mut receiver = false;
    for &event in events {
        if let Some(prior) = seen.get(&event.id) {
            if prior == &event {
                continue;
            }
            return Err(MathError::Invalid("conflicting journal event"));
        }
        if event.day < day || event.day > terms.expires_day {
            return Err(MathError::Invalid("event outside replay calendar"));
        }
        while day < event.day {
            day += 1;
            book.begin_period(day)?;
        }
        match (event.party, event.action) {
            (Party::Sender, Action::Approve) => sender = true,
            (Party::Receiver, Action::Approve) => receiver = true,
            (Party::Sender, Action::Dispatch) => {
                let available = terms.opening_kg.saturating_sub(terms.domestic_reserve_kg);
                if !sender
                    || !receiver
                    || day != terms.departure_day
                    || terms.shipment_kg > available.min(terms.slot_kg).min(terms.receiver_space_kg)
                {
                    return Err(MathError::Invalid(
                        "dispatch exceeds agreed stock, slot, space or authority",
                    ));
                }
                book.dispatch(1, 1, terms.shipment_kg, terms.arrival_day)?;
            }
            (Party::Receiver, Action::Receive(kg)) => book.receive_quantity(1, kg)?,
            (Party::Carrier, Action::DocumentLoss(kg)) => book.damage(1, kg)?,
            _ => return Err(MathError::Invalid("event from wrong participant")),
        }
        seen.insert(event.id, event);
    }
    Ok(book.balance())
}

fn terms(shipment_kg: u64) -> Result<Agreement, MathError> {
    let domestic_reserve_kg = 700_000;
    Ok(Agreement {
        opening_kg: shipment_kg
            .checked_add(domestic_reserve_kg)
            .ok_or(MathError::Overflow)?,
        domestic_reserve_kg,
        shipment_kg,
        receiver_space_kg: shipment_kg,
        slot_kg: shipment_kg,
        departure_day: 1,
        arrival_day: 4,
        expires_day: 12,
    })
}

fn journal(shipment: u64) -> Result<Vec<Event>, MathError> {
    let first = 800_000;
    let loss = 2_000;
    let rest = shipment
        .checked_sub(first + loss)
        .ok_or(MathError::Invalid("trial load too small"))?;
    let rows = [
        (0, Party::Sender, Action::Approve),
        (0, Party::Receiver, Action::Approve),
        (1, Party::Sender, Action::Dispatch),
        (4, Party::Receiver, Action::Receive(first)),
        (5, Party::Carrier, Action::DocumentLoss(loss)),
        (6, Party::Receiver, Action::Receive(rest)),
    ];
    Ok(rows
        .into_iter()
        .enumerate()
        .map(|(id, (day, party, action))| Event {
            id: id as u64 + 1,
            day,
            party,
            action,
        })
        .collect())
}

pub(super) fn study() -> Result<Value, Box<dyn Error>> {
    let evidence: Evidence = serde_json::from_str(EVIDENCE)?;
    let shipment = evidence
        .reported_dispatch
        .tonnes
        .checked_mul(1000)
        .ok_or(MathError::Overflow)?;
    let terms = terms(shipment)?;
    let events = journal(shipment)?;
    let mut recovered: Vec<Event> = serde_json::from_slice(&serde_json::to_vec(&events[..5])?)?;
    recovered.extend_from_slice(&events[3..]);
    let final_balance = replay(&terms, &events)?;
    if replay(&terms, &recovered)? != final_balance {
        return Err("reconnected journal differs from uninterrupted replay".into());
    }
    Ok(json!({
        "evidence":serde_json::from_str::<Value>(EVIDENCE)?,
        "annual_importer_minus_exporter_kg":i128::from(evidence.mirror_trade.importer_kg)-i128::from(evidence.mirror_trade.exporter_kg),
        "warehouse_trial_kg":{"after_dispatch":replay(&terms,&events[..3])?,
            "after_first_receipt":replay(&terms,&events[..4])?, "after_reported_trial_loss":replay(&terms,&events[..5])?,
            "closing":final_balance,"journal":events,"replayed_duplicates":recovered.len()-events.len(),
            "domestic_reserve_kg":terms.domestic_reserve_kg,"booked_slot_kg":terms.slot_kg,
            "receiver_space_kg":terms.receiver_space_kg,"expiry_day_exclusive":terms.expires_day}
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_preserves_every_prefix_and_fails_closed_on_invalid_receipts() {
        let t = terms(1_300_000).unwrap();
        let events = journal(t.shipment_kg).unwrap();
        for end in 1..=events.len() {
            let mut doubled = events[..end].to_vec();
            let b = replay(&t, &doubled).unwrap();
            doubled.extend_from_slice(&events[..end]);
            assert_eq!(b, replay(&t, &doubled).unwrap());
            assert_eq!(
                b.supplied,
                b.source + b.destination + b.in_transit + b.transport_loss + b.expired + b.consumed
            );
        }
        let mut wrong = events.clone();
        wrong[3].party = Party::Carrier;
        assert!(replay(&t, &wrong).is_err());
        for quantity in [0, 500_001, u64::MAX] {
            let mut wrong = events.clone();
            wrong[5].action = Action::Receive(quantity);
            assert!(replay(&t, &wrong).is_err());
        }
        for day in [2, t.expires_day] {
            let mut wrong = events[..4].to_vec();
            wrong[3].day = day;
            assert!(replay(&t, &wrong).is_err());
        }
        let mut conflict = events.clone();
        conflict.push(Event {
            action: Action::Receive(1),
            ..events[5]
        });
        assert!(replay(&t, &conflict).is_err());
        let mut second_dispatch = events[..3].to_vec();
        second_dispatch.push(Event {
            id: 101,
            ..events[2]
        });
        assert!(replay(&t, &second_dispatch).is_err());
    }

    #[test]
    fn both_parties_local_floor_and_dated_capacity_constrain_the_trial() {
        let q = 1_300_000;
        let events = journal(q).unwrap();
        let t = terms(q).unwrap();
        for omit in [0, 1] {
            let mut missing = events.clone();
            missing.remove(omit);
            assert!(replay(&t, &missing).is_err());
        }
        for t in [
            Agreement {
                slot_kg: q - 1,
                ..terms(q).unwrap()
            },
            Agreement {
                receiver_space_kg: q - 1,
                ..terms(q).unwrap()
            },
            Agreement {
                domestic_reserve_kg: t.domestic_reserve_kg + 1,
                ..terms(q).unwrap()
            },
            Agreement {
                departure_day: 2,
                ..terms(q).unwrap()
            },
        ] {
            assert!(replay(&t, &events).is_err());
        }
        let r = study().unwrap();
        assert_eq!(r["annual_importer_minus_exporter_kg"], 10_023_000);
        assert!(r["evidence"]["reported_dispatch"]["warehouse_receipt_kg"].is_null());
        assert_eq!(r["warehouse_trial_kg"]["closing"]["destination"], 1_298_000);
    }
}
