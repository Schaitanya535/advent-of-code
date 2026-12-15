//! Seat booking (BookMyShow-style): many users racing for the same seats.
//!
//! Ontology:  a show has many seats (by index); a seat is held or booked by 0..1 user.
//! States:    Available → Held { user, until } → Booked { user }.
//!            A hold past its `until` counts as Available again (expiry without a timer).
//! Shared:    every user hits the same seat map: one Mutex on the show, so a multi-seat
//!            hold is all-or-nothing — check every seat first, then change them all.

use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UserId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seat {
    Available,
    Held { user: UserId, until: u64 },
    Booked { user: UserId },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownSeat,
    Unavailable,
    NotYourHold,
    HoldExpired,
}

pub struct Show {
    seats: Mutex<Vec<Seat>>,
    hold_ms: u64,
}

impl Show {
    pub fn new(seat_count: usize, hold_ms: u64) -> Self {
        Show { seats: Mutex::new(vec![Seat::Available; seat_count]), hold_ms }
    }

    /// Hold every requested seat, or none of them.
    pub fn hold(&self, user: UserId, wanted: &[usize], now: u64) -> Result<(), Error> {
        let mut seats = self.seats.lock().unwrap();
        for i in wanted.iter().copied() {
            match seats.get(i).copied().ok_or(Error::UnknownSeat)? {
                Seat::Available => {}
                Seat::Held { until, .. } if until <= now => {} // expired hold: free again
                _ => return Err(Error::Unavailable),
            }
        }
        for i in wanted.iter().copied() {
            seats[i] = Seat::Held { user, until: now + self.hold_ms };
        }
        Ok(())
    }

    /// Turn this user's live holds into bookings, all or nothing.
    pub fn confirm(&self, user: UserId, wanted: &[usize], now: u64) -> Result<(), Error> {
        let mut seats = self.seats.lock().unwrap();
        for i in wanted.iter().copied() {
            match seats.get(i).copied().ok_or(Error::UnknownSeat)? {
                Seat::Held { user: u, until } if u == user && until > now => {}
                Seat::Held { user: u, .. } if u == user => return Err(Error::HoldExpired),
                _ => return Err(Error::NotYourHold),
            }
        }
        for i in wanted.iter().copied() {
            seats[i] = Seat::Booked { user };
        }
        Ok(())
    }

    pub fn seat(&self, i: usize) -> Option<Seat> {
        self.seats.lock().unwrap().get(i).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn seat_booking() {
        let show = Show::new(4, 1000);
        let (alice, bob) = (UserId(1), UserId(2));
        assert_eq!(show.hold(alice, &[0, 1], 0), Ok(()));
        assert_eq!(show.hold(bob, &[1, 2], 10), Err(Error::Unavailable));
        assert_eq!(show.seat(2), Some(Seat::Available)); // all-or-nothing: 2 untouched
        assert_eq!(show.confirm(bob, &[0], 20), Err(Error::NotYourHold));
        assert_eq!(show.confirm(alice, &[0, 1], 500), Ok(()));
        assert_eq!(show.seat(0), Some(Seat::Booked { user: alice }));

        assert_eq!(show.hold(bob, &[2], 0), Ok(()));
        assert_eq!(show.confirm(bob, &[2], 1000), Err(Error::HoldExpired));
        assert_eq!(show.hold(alice, &[2], 1000), Ok(())); // bob's hold expired
        assert_eq!(show.hold(bob, &[9], 0), Err(Error::UnknownSeat));
    }

    #[test]
    fn seat_booking_race() {
        // 16 users grab seat 0 at the same moment: exactly one wins.
        let show = Show::new(1, 1000);
        let winners = thread::scope(|s| {
            let handles: Vec<_> = (0..16)
                .map(|u| {
                    let show = &show;
                    s.spawn(move || show.hold(UserId(u), &[0], 0).is_ok())
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).filter(|&won| won).count()
        });
        assert_eq!(winners, 1);
    }
}
