//! One dated loading slot, one source lot and distinct receiving warehouses.
//! Approvals cover partial allocations up to each requested quantity.
use qazna::{
    lifecycle::LotBook,
    mathematics::{MathError, proportional_quota},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
struct Request {
    destination: u64,
    requested: u64,
    receiving_space: u64,
    jointly_approved: bool,
}

fn allocate(
    opening: u64,
    reserve: u64,
    slot: u64,
    requests: &[Request],
) -> Result<BTreeMap<u64, u64>, MathError> {
    if reserve > opening {
        return Err(MathError::Invalid("domestic reserve already uncovered"));
    }
    let needs: Vec<_> = requests
        .iter()
        .map(|r| {
            (
                r.destination,
                if r.jointly_approved {
                    r.requested.min(r.receiving_space)
                } else {
                    0
                },
            )
        })
        .collect();
    let shares = proportional_quota(&needs, (opening - reserve).min(slot))?;
    Ok(needs
        .into_iter()
        .map(|(destination, _)| destination)
        .zip(shares)
        .collect())
}

pub(super) fn study() -> Result<Value, MathError> {
    let requests = [
        Request {
            destination: 1,
            requested: 900_000,
            receiving_space: 900_000,
            jointly_approved: true,
        },
        Request {
            destination: 2,
            requested: 600_000,
            receiving_space: 600_000,
            jointly_approved: true,
        },
    ];
    let shares = allocate(2_000_000, 700_000, 1_200_000, &requests)?;
    let mut book = LotBook::default();
    book.begin_period(0)?;
    book.supply(1, 2_000_000, 6)?;
    for (&id, &kg) in &shares {
        if kg > 0 {
            book.dispatch(id, 1, kg, 1)?;
        }
    }
    let loaded = book.balance();
    book.begin_period(1)?;
    let mut accepted = BTreeMap::new();
    for &id in shares.keys() {
        accepted.insert(id, book.receive(id)?);
    }
    Ok(
        json!({"requests_kg":[900000,600000],"opening_kg":2000000,"domestic_reserve_kg":700000,
        "dated_terminal_capacity_kg":1200000,"reserved_kg_by_destination":shares,
        "after_loading":loaded,"received_kg_by_destination":accepted,"closing":book.balance()}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn common_slot_and_stock_are_spent_once_after_joint_approval() {
        let mut rows = [
            Request {
                destination: 7,
                requested: 9,
                receiving_space: 9,
                jointly_approved: true,
            },
            Request {
                destination: 3,
                requested: 6,
                receiving_space: 6,
                jointly_approved: true,
            },
        ];
        for opening in 7..24 {
            for slot in 0..17 {
                let shares = allocate(opening, 7, slot, &rows).unwrap();
                assert_eq!(
                    shares.values().sum::<u64>(),
                    (opening - 7).min(slot).min(15)
                );
                assert!(shares[&7] <= 9 && shares[&3] <= 6);
                let mut reverse = rows;
                reverse.reverse();
                assert_eq!(shares, allocate(opening, 7, slot, &reverse).unwrap());
            }
        }
        rows[0].receiving_space = 2;
        rows[1].jointly_approved = false;
        assert_eq!(allocate(20, 7, 12, &rows).unwrap().values().sum::<u64>(), 2);
        rows[1].destination = 7;
        assert!(allocate(20, 7, 12, &rows).is_err());
        assert!(allocate(6, 7, 12, &[]).is_err());
        let r = study().unwrap();
        assert_eq!(r["reserved_kg_by_destination"]["1"], 720_000);
        assert_eq!(r["reserved_kg_by_destination"]["2"], 480_000);
        assert_eq!(r["after_loading"]["in_transit"], 1_200_000);
        assert_eq!(r["closing"]["source"], 800_000);
        assert_eq!(r["closing"]["in_transit"], 0);
    }
}
