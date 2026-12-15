//! Elevator: a state machine driven by an actor thread.
//!
//! Ontology:  one car with a floor and a set of requested stops.
//! States:    Idle, Moving(dir), DoorsOpen(dir) — dir is remembered so the car keeps
//!            heading the same way after a stop.
//! Policy:    SCAN: keep going in the current direction while stops remain ahead,
//!            then turn around (`next_dir`).
//! Shared:    calls arrive from many threads. One actor thread owns the `Elevator`; every
//!            other thread sends a `Command` over a channel. Nobody else touches the state,
//!            so no lock is needed. Questions come back on a `Sender` inside the command.

use std::collections::BTreeSet;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Moving(Dir),
    DoorsOpen(Dir),
}

pub struct Elevator {
    pub floor: i64,
    pub state: State,
    stops: BTreeSet<i64>, // sorted, so "any stop above/below" is a range query
}

impl Elevator {
    pub fn new(floor: i64) -> Self {
        Elevator { floor, state: State::Idle, stops: BTreeSet::new() }
    }

    pub fn call(&mut self, floor: i64) {
        self.stops.insert(floor);
    }

    /// SCAN policy: keep the heading while there are stops ahead, otherwise turn around.
    fn next_dir(&self, heading: Dir) -> Option<Dir> {
        let above = self.stops.range(self.floor + 1..).next().is_some();
        let below = self.stops.range(..self.floor).next().is_some();
        match heading {
            Dir::Up if above => Some(Dir::Up),
            Dir::Down if below => Some(Dir::Down),
            _ if above => Some(Dir::Up),
            _ if below => Some(Dir::Down),
            _ => None,
        }
    }

    /// One tick of time: open the doors at a requested floor, else move one floor.
    pub fn step(&mut self) {
        let heading = match self.state {
            State::Idle => Dir::Up,
            State::Moving(d) | State::DoorsOpen(d) => d,
        };
        if self.stops.remove(&self.floor) {
            self.state = State::DoorsOpen(heading);
            return;
        }
        self.state = match self.next_dir(heading) {
            None => State::Idle,
            Some(d) => {
                self.floor += if d == Dir::Up { 1 } else { -1 };
                State::Moving(d)
            }
        };
    }
}

// ── The actor ──────────────────────────────────────────────────────────────────────────

pub enum Command {
    Call(i64),
    Tick,
    Status(Sender<(i64, State)>), // the actor answers on this
    Shutdown,
}

/// Starts the actor thread. Clone the returned Sender to give other threads access.
pub fn spawn(start_floor: i64) -> (Sender<Command>, JoinHandle<()>) {
    let (tx, rx) = mpsc::channel();
    let handle = thread::spawn(move || {
        let mut car = Elevator::new(start_floor);
        for cmd in rx {
            match cmd {
                Command::Call(floor) => car.call(floor),
                Command::Tick => car.step(),
                Command::Status(reply) => {
                    let _ = reply.send((car.floor, car.state)); // asker may be gone: ignore
                }
                Command::Shutdown => break,
            }
        }
    });
    (tx, handle)
}

/// Ask the actor a question and wait for the answer.
pub fn status(tx: &Sender<Command>) -> (i64, State) {
    let (reply_tx, reply_rx) = mpsc::channel();
    tx.send(Command::Status(reply_tx)).unwrap();
    reply_rx.recv().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevator_scan_order() {
        let mut car = Elevator::new(3);
        car.state = State::Moving(Dir::Up);
        car.call(1);
        car.call(5);
        let mut visited = Vec::new();
        for _ in 0..20 {
            car.step();
            if let State::DoorsOpen(_) = car.state {
                visited.push(car.floor);
            }
        }
        assert_eq!(visited, vec![5, 1]); // finishes going up before turning around
        assert_eq!(car.state, State::Idle);
    }

    #[test]
    fn elevator_actor() {
        let (tx, handle) = spawn(0);

        // two threads press buttons at once
        let callers: Vec<_> = [3, 3]
            .into_iter()
            .map(|floor| {
                let tx = tx.clone();
                thread::spawn(move || tx.send(Command::Call(floor)).unwrap())
            })
            .collect();
        for c in callers {
            c.join().unwrap();
        }

        for _ in 0..3 {
            tx.send(Command::Tick).unwrap();
        }
        assert_eq!(status(&tx), (3, State::Moving(Dir::Up)));
        tx.send(Command::Tick).unwrap();
        assert_eq!(status(&tx), (3, State::DoorsOpen(Dir::Up)));

        tx.send(Command::Call(1)).unwrap();
        for _ in 0..3 {
            tx.send(Command::Tick).unwrap();
        }
        assert_eq!(status(&tx), (1, State::DoorsOpen(Dir::Down)));

        tx.send(Command::Shutdown).unwrap();
        handle.join().unwrap();
    }
}
