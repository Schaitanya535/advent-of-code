//! Bank: concurrent transfers, where every operation needs two locks.
//!
//! Ontology:  a bank has many accounts (by id); a transfer moves money between two.
//! States:    each account's balance (in cents), never negative.
//! Shared:    one Mutex per account, so transfers between unrelated accounts run in
//!            parallel. A transfer locks both of its accounts.
//!
//! The deadlock: thread 1 moves A→B (locks A, waits for B) while thread 2 moves B→A
//! (locks B, waits for A). Neither can continue.
//! The fix: every thread takes locks in one global order — lower id first. A cycle of
//! waiting threads would need someone to hold a higher id while waiting for a lower one,
//! which the order forbids. (The same fix solves dining philosophers.)

use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AccountId(pub usize);

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownAccount,
    SameAccount,
    InsufficientFunds,
}

pub struct Bank {
    accounts: Vec<Mutex<i64>>, // AccountId(i) is accounts[i]
}

impl Bank {
    pub fn new(balances: &[i64]) -> Self {
        Bank { accounts: balances.iter().copied().map(Mutex::new).collect() }
    }

    pub fn balance(&self, id: AccountId) -> Result<i64, Error> {
        let account = self.accounts.get(id.0).ok_or(Error::UnknownAccount)?;
        Ok(*account.lock().unwrap())
    }

    pub fn transfer(&self, from: AccountId, to: AccountId, cents: i64) -> Result<(), Error> {
        if from == to {
            return Err(Error::SameAccount);
        }
        if from.0 >= self.accounts.len() || to.0 >= self.accounts.len() {
            return Err(Error::UnknownAccount);
        }
        // Lock in id order, whichever direction the money moves.
        let (low, high) = if from.0 < to.0 { (from, to) } else { (to, from) };
        let mut low_guard = self.accounts[low.0].lock().unwrap();
        let mut high_guard = self.accounts[high.0].lock().unwrap();
        let (src, dst) = if from == low {
            (&mut *low_guard, &mut *high_guard)
        } else {
            (&mut *high_guard, &mut *low_guard)
        };
        if *src < cents {
            return Err(Error::InsufficientFunds);
        }
        *src -= cents;
        *dst += cents;
        Ok(())
    }

    /// A consistent total: hold every lock at once, taken in id order.
    pub fn total(&self) -> i64 {
        let guards: Vec<_> = self.accounts.iter().map(|a| a.lock().unwrap()).collect();
        guards.iter().map(|g| **g).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn bank() {
        let bank = Bank::new(&[100, 50]);
        assert_eq!(bank.transfer(AccountId(0), AccountId(1), 30), Ok(()));
        assert_eq!(bank.balance(AccountId(0)), Ok(70));
        assert_eq!(bank.balance(AccountId(1)), Ok(80));
        assert_eq!(bank.transfer(AccountId(1), AccountId(0), 500), Err(Error::InsufficientFunds));
        assert_eq!(bank.transfer(AccountId(0), AccountId(0), 1), Err(Error::SameAccount));
        assert_eq!(bank.transfer(AccountId(0), AccountId(9), 1), Err(Error::UnknownAccount));
    }

    #[test]
    fn bank_no_deadlock() {
        // Threads move money around a cycle in both directions at once: 0→1, 1→2, 2→0 and
        // back. Without lock ordering this deadlocks; with it, it finishes and conserves money.
        let bank = Bank::new(&[1_000_000; 3]);
        thread::scope(|s| {
            for t in 0..6 {
                let bank = &bank;
                s.spawn(move || {
                    let (a, b) = (t % 3, (t + 1) % 3);
                    let (from, to) = if t < 3 { (a, b) } else { (b, a) };
                    for _ in 0..2000 {
                        bank.transfer(AccountId(from), AccountId(to), 1).unwrap();
                    }
                });
            }
        });
        assert_eq!(bank.total(), 3_000_000);
    }
}
