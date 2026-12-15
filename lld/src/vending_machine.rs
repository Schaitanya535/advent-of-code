//! Vending machine: a pure state machine.
//!
//! Ontology:  a machine has many slots; a slot holds one item kind with a price and stock.
//! States:    Idle, Collecting { credit }.
//! Events:    Insert(coin), Select(slot), Cancel.
//! Every (state, event) pair is one arm of a single `match`; the compiler checks all six.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    Collecting { credit: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Insert(u32), // cents
    Select(char),
    Cancel,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Output {
    Credit(u32),
    Dispensed { item: String, change: u32 },
    Refunded(u32),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NoCredit,
    UnknownSlot,
    SoldOut,
    NeedMore(u32),
}

pub struct Item {
    pub name: String,
    pub price: u32,
    pub stock: u32,
}

pub struct Machine {
    pub state: State,
    slots: HashMap<char, Item>,
}

impl Machine {
    pub fn new(slots: HashMap<char, Item>) -> Self {
        Machine { state: State::Idle, slots }
    }

    /// The only way the machine changes.
    pub fn handle(&mut self, event: Event) -> Result<Output, Error> {
        match (self.state, event) {
            (State::Idle, Event::Insert(coin)) => {
                self.state = State::Collecting { credit: coin };
                Ok(Output::Credit(coin))
            }
            (State::Collecting { credit }, Event::Insert(coin)) => {
                self.state = State::Collecting { credit: credit + coin };
                Ok(Output::Credit(credit + coin))
            }
            (State::Idle, Event::Select(_)) => Err(Error::NoCredit),
            (State::Collecting { credit }, Event::Select(slot)) => {
                let item = self.slots.get_mut(&slot).ok_or(Error::UnknownSlot)?;
                if item.stock == 0 {
                    return Err(Error::SoldOut);
                }
                if credit < item.price {
                    return Err(Error::NeedMore(item.price - credit));
                }
                item.stock -= 1;
                self.state = State::Idle;
                Ok(Output::Dispensed { item: item.name.clone(), change: credit - item.price })
            }
            (State::Idle, Event::Cancel) => Err(Error::NoCredit),
            (State::Collecting { credit }, Event::Cancel) => {
                self.state = State::Idle;
                Ok(Output::Refunded(credit))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine() -> Machine {
        let mut slots = HashMap::new();
        slots.insert('A', Item { name: "chips".to_string(), price: 150, stock: 1 });
        slots.insert('B', Item { name: "soda".to_string(), price: 200, stock: 0 });
        Machine::new(slots)
    }

    #[test]
    fn vending_machine() {
        let mut m = machine();
        assert_eq!(m.handle(Event::Select('A')), Err(Error::NoCredit));
        assert_eq!(m.handle(Event::Insert(100)), Ok(Output::Credit(100)));
        assert_eq!(m.handle(Event::Select('A')), Err(Error::NeedMore(50)));
        assert_eq!(m.handle(Event::Select('B')), Err(Error::SoldOut));
        assert_eq!(m.handle(Event::Select('Z')), Err(Error::UnknownSlot));
        assert_eq!(m.handle(Event::Insert(100)), Ok(Output::Credit(200)));
        assert_eq!(
            m.handle(Event::Select('A')),
            Ok(Output::Dispensed { item: "chips".to_string(), change: 50 })
        );
        assert_eq!(m.state, State::Idle);

        m.handle(Event::Insert(25)).unwrap();
        assert_eq!(m.handle(Event::Select('A')), Err(Error::SoldOut));
        assert_eq!(m.handle(Event::Cancel), Ok(Output::Refunded(25)));
        assert_eq!(m.state, State::Idle);
    }
}
