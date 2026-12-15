//! Parking lot: ontology with ids, a swappable policy, shared state behind a Mutex.
//!
//! Ontology:  a lot has many spots (each one size); a spot holds 0..1 ticket;
//!            a ticket names 1 vehicle (by plate) and 1 spot (by id).
//! States:    a spot is free or taken (`taken_by: Option<TicketId>`).
//! Policy:    which free spot a vehicle gets: the `Policy` trait (smallest fitting by default).
//! Shared:    many gates park and leave at once: all state sits in one `Mutex<Inner>`;
//!            methods take `&self`, so the lot is shared across threads with `Arc`.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpotId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TicketId(pub u64);

#[derive(Debug)]
pub struct Spot {
    pub id: SpotId,
    pub size: Size,
    pub taken_by: Option<TicketId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub id: TicketId,
    pub plate: String,
    pub spot: SpotId,
    pub entered_at: u64, // seconds
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Full,
    AlreadyParked,
    UnknownTicket,
}

/// Which free spot to give a vehicle. `Send + Sync` because the lot is shared across threads.
pub trait Policy: Send + Sync {
    fn choose(&self, size: Size, free: &[&Spot]) -> Option<SpotId>;
}

/// The smallest spot that fits; ties go to the lowest id.
pub struct SmallestFit;

impl Policy for SmallestFit {
    fn choose(&self, size: Size, free: &[&Spot]) -> Option<SpotId> {
        let best = free
            .iter()
            .filter(|s| s.size >= size)
            .min_by_key(|s| (s.size, s.id.0))?;
        Some(best.id)
    }
}

struct Inner {
    spots: Vec<Spot>, // SpotId(i) is spots[i]
    tickets: HashMap<TicketId, Ticket>,
    parked: HashSet<String>,
    next_ticket: u64,
}

pub struct ParkingLot {
    inner: Mutex<Inner>,
    policy: Box<dyn Policy>,
    cents_per_hour: u64,
}

impl ParkingLot {
    pub fn new(sizes: &[Size], policy: Box<dyn Policy>, cents_per_hour: u64) -> Self {
        let spots = sizes
            .iter()
            .copied()
            .enumerate()
            .map(|(i, size)| Spot { id: SpotId(i), size, taken_by: None })
            .collect();
        let inner = Inner { spots, tickets: HashMap::new(), parked: HashSet::new(), next_ticket: 0 };
        ParkingLot { inner: Mutex::new(inner), policy, cents_per_hour }
    }

    pub fn park(&self, plate: &str, size: Size, now: u64) -> Result<Ticket, Error> {
        let mut guard = self.inner.lock().unwrap();
        let lot = &mut *guard; // one &mut Inner, so its fields can be borrowed separately
        if lot.parked.contains(plate) {
            return Err(Error::AlreadyParked);
        }
        let free: Vec<&Spot> = lot.spots.iter().filter(|s| s.taken_by.is_none()).collect();
        let spot = self.policy.choose(size, &free).ok_or(Error::Full)?;

        lot.next_ticket += 1;
        let id = TicketId(lot.next_ticket);
        let ticket = Ticket { id, plate: plate.to_string(), spot, entered_at: now };
        lot.spots[spot.0].taken_by = Some(id);
        lot.tickets.insert(id, ticket.clone());
        lot.parked.insert(plate.to_string());
        Ok(ticket)
    }

    /// Frees the spot and returns the fee: whole hours, rounded up, at least one.
    pub fn leave(&self, ticket: TicketId, now: u64) -> Result<u64, Error> {
        let mut guard = self.inner.lock().unwrap();
        let lot = &mut *guard;
        let t = lot.tickets.remove(&ticket).ok_or(Error::UnknownTicket)?;
        lot.spots[t.spot.0].taken_by = None;
        lot.parked.remove(&t.plate);
        let hours = (now - t.entered_at).div_ceil(3600).max(1);
        Ok(hours * self.cents_per_hour)
    }

    pub fn free_count(&self) -> usize {
        let lot = self.inner.lock().unwrap();
        lot.spots.iter().filter(|s| s.taken_by.is_none()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn parking_lot() {
        let lot = ParkingLot::new(&[Size::Large, Size::Small, Size::Medium], Box::new(SmallestFit), 200);
        let car = lot.park("CAR-1", Size::Medium, 0).unwrap();
        assert_eq!(car.spot, SpotId(2)); // the medium spot, not the large one
        assert_eq!(lot.park("CAR-1", Size::Medium, 0), Err(Error::AlreadyParked));
        let bike = lot.park("BIKE-1", Size::Small, 0).unwrap();
        assert_eq!(bike.spot, SpotId(1));
        lot.park("TRUCK-1", Size::Large, 0).unwrap();
        assert_eq!(lot.park("CAR-2", Size::Small, 0), Err(Error::Full));

        assert_eq!(lot.leave(car.id, 5400), Ok(400)); // 1.5 h -> 2 h
        assert_eq!(lot.leave(car.id, 5400), Err(Error::UnknownTicket));
        assert_eq!(lot.free_count(), 1);
    }

    #[test]
    fn parking_lot_many_gates() {
        // 8 threads race for 5 spots: exactly 5 must win.
        let lot = Arc::new(ParkingLot::new(&[Size::Medium; 5], Box::new(SmallestFit), 100));
        let mut handles = Vec::new();
        for i in 0..8 {
            let lot = Arc::clone(&lot);
            handles.push(thread::spawn(move || lot.park(&format!("CAR-{i}"), Size::Small, 0).is_ok()));
        }
        let parked = handles.into_iter().map(|h| h.join().unwrap()).filter(|&ok| ok).count();
        assert_eq!(parked, 5);
        assert_eq!(lot.free_count(), 0);
    }
}
