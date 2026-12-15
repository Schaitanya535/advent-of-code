//! Pub/sub broker: fan-out with one channel per subscriber.
//!
//! Ontology:  a broker has many topics; a topic has many subscribers.
//! States:    a subscriber is live until its Receiver is dropped.
//! Shared:    publishers and subscribers on many threads share the topic map: `Mutex`.
//!            Each subscriber gets its own channel, so a slow reader never blocks the others.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};

#[derive(Default)]
pub struct Broker {
    topics: Mutex<HashMap<String, Vec<Sender<String>>>>,
}

impl Broker {
    pub fn subscribe(&self, topic: &str) -> Receiver<String> {
        let (tx, rx) = mpsc::channel();
        let mut topics = self.topics.lock().unwrap();
        topics.entry(topic.to_string()).or_default().push(tx);
        rx
    }

    /// Delivers to every live subscriber and returns how many got it.
    /// A failed send means the subscriber dropped its Receiver: remove it.
    pub fn publish(&self, topic: &str, msg: &str) -> usize {
        let mut topics = self.topics.lock().unwrap();
        let Some(subs) = topics.get_mut(topic) else {
            return 0;
        };
        subs.retain(|tx| tx.send(msg.to_string()).is_ok());
        subs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn pub_sub() {
        let broker = Broker::default();
        let a = broker.subscribe("news");
        let b = broker.subscribe("news");
        assert_eq!(broker.publish("news", "hello"), 2);
        assert_eq!(broker.publish("sport", "ignored"), 0);
        assert_eq!(a.recv().unwrap(), "hello");
        assert_eq!(b.recv().unwrap(), "hello");

        drop(b);
        assert_eq!(broker.publish("news", "again"), 1);
        assert_eq!(a.recv().unwrap(), "again");
    }

    #[test]
    fn pub_sub_threads() {
        let broker = Arc::new(Broker::default());
        let rx = broker.subscribe("jobs");

        // a consumer thread reads until it has three messages
        let consumer = thread::spawn(move || {
            let mut got = Vec::new();
            for _ in 0..3 {
                got.push(rx.recv().unwrap());
            }
            got
        });

        let producers: Vec<_> = (0..3)
            .map(|i| {
                let broker = Arc::clone(&broker);
                thread::spawn(move || broker.publish("jobs", &format!("job-{i}")))
            })
            .collect();
        for p in producers {
            p.join().unwrap();
        }

        let mut got = consumer.join().unwrap();
        got.sort();
        assert_eq!(got, vec!["job-0", "job-1", "job-2"]);
    }
}
