//! 7. Linked lists: Option<Box<ListNode>>, take(), cursors, dummy head, arena for LRU

use std::collections::HashMap;

/// The LeetCode definition (val is i32 because LeetCode fixes it).
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

pub type List = Option<Box<ListNode>>;

/// Build back to front: each new node owns the list built so far.
pub fn from_vec(v: &[i32]) -> List {
    let mut head = None;
    for x in v.iter().copied().rev() {
        head = Some(Box::new(ListNode { val: x, next: head }));
    }
    head
}

/// Read-only walk.
pub fn to_vec(head: &List) -> Vec<i32> {
    let mut out = Vec::new();
    let mut cur = head;
    while let Some(node) = cur {
        out.push(node.val);
        cur = &node.next;
    }
    out
}

/// Reverse: take each node off the front of `head`, push it onto `prev`.
pub fn reverse(mut head: List) -> List {
    let mut prev = None;
    while let Some(mut node) = head {
        head = node.next.take();
        node.next = prev;
        prev = Some(node);
    }
    prev
}

/// Merge two sorted lists: dummy head + editing cursor `tail`.
pub fn merge(mut a: List, mut b: List) -> List {
    let mut dummy = Box::new(ListNode { val: 0, next: None });
    let mut tail = &mut dummy;
    while a.is_some() && b.is_some() {
        let from_a = a.as_ref().unwrap().val <= b.as_ref().unwrap().val;
        let src = if from_a { &mut a } else { &mut b };
        let mut node = src.take().unwrap();
        *src = node.next.take(); // advance that list
        tail.next = Some(node);
        tail = tail.next.as_mut().unwrap();
    }
    tail.next = if a.is_some() { a } else { b };
    dummy.next
}

/// Fast/slow pointers work fine read-only. Second middle for even lengths (LeetCode 876).
pub fn middle(head: &List) -> Option<i32> {
    let (mut slow, mut fast) = (head, head);
    while let Some(f) = fast {
        let Some(f2) = &f.next else { break };
        fast = &f2.next;
        slow = &slow.as_ref().unwrap().next;
    }
    Some(slow.as_ref()?.val)
}

/// Remove the n-th node from the end. Count the length first (still O(n)), then walk an
/// editing cursor from a dummy: two editing cursors into one list don't compile.
pub fn remove_nth_from_end(head: List, n: usize) -> List {
    let len = to_vec(&head).len();
    let mut dummy = Box::new(ListNode { val: 0, next: head });
    let mut cur = &mut dummy;
    for _ in 0..len - n {
        cur = cur.next.as_mut().unwrap();
    }
    let removed = cur.next.take();
    cur.next = removed.and_then(|node| node.next);
    dummy.next
}

/// Insert into a sorted list: advance the editing cursor while the next value is smaller.
pub fn insert_sorted(head: List, val: i32) -> List {
    let mut dummy = Box::new(ListNode { val: i32::MIN, next: head });
    let mut cur = &mut dummy;
    while cur.next.as_ref().is_some_and(|n| n.val < val) {
        cur = cur.next.as_mut().unwrap();
    }
    let rest = cur.next.take();
    cur.next = Some(Box::new(ListNode { val, next: rest }));
    dummy.next
}

/// Reorder L0→Ln→L1→Ln-1…: split in half, reverse the second half, interleave.
pub fn reorder(mut head: List) -> List {
    let len = to_vec(&head).len();
    if len < 3 {
        return head;
    }
    let mut cur = head.as_mut().unwrap();
    for _ in 0..(len - 1) / 2 {
        cur = cur.next.as_mut().unwrap();
    }
    let mut second = reverse(cur.next.take());
    let mut first = head;
    let mut dummy = Box::new(ListNode { val: 0, next: None });
    let mut tail = &mut dummy;
    while let Some(mut a) = first {
        first = a.next.take();
        tail.next = Some(a);
        tail = tail.next.as_mut().unwrap();
        if let Some(mut b) = second {
            second = b.next.take();
            tail.next = Some(b);
            tail = tail.next.as_mut().unwrap();
        }
    }
    dummy.next
}

// ── Arena-based doubly linked list: LRU cache ───────────────────────────────────────
// Nodes live in a Vec; prev/next are indices. Index 0 is the head sentinel, 1 the tail
// sentinel, so unlink/push_front never check for None.

struct Node {
    key: i64,
    val: i64,
    prev: usize,
    next: usize,
}

pub struct LruCache {
    cap: usize,
    map: HashMap<i64, usize>, // key -> node index
    nodes: Vec<Node>,
}

const HEAD: usize = 0;
const TAIL: usize = 1;

impl LruCache {
    pub fn new(cap: usize) -> Self {
        assert!(cap > 0);
        let nodes = vec![
            Node { key: 0, val: 0, prev: HEAD, next: TAIL },
            Node { key: 0, val: 0, prev: HEAD, next: TAIL },
        ];
        LruCache { cap, map: HashMap::new(), nodes }
    }

    fn unlink(&mut self, i: usize) {
        let (p, n) = (self.nodes[i].prev, self.nodes[i].next);
        self.nodes[p].next = n;
        self.nodes[n].prev = p;
    }

    fn push_front(&mut self, i: usize) {
        let first = self.nodes[HEAD].next;
        self.nodes[i].prev = HEAD;
        self.nodes[i].next = first;
        self.nodes[first].prev = i;
        self.nodes[HEAD].next = i;
    }

    pub fn get(&mut self, key: i64) -> Option<i64> {
        let i = self.map.get(&key).copied()?;
        self.unlink(i);
        self.push_front(i);
        Some(self.nodes[i].val)
    }

    pub fn put(&mut self, key: i64, val: i64) {
        if let Some(i) = self.map.get(&key).copied() {
            self.nodes[i].val = val;
            self.unlink(i);
            self.push_front(i);
            return;
        }
        let i = if self.map.len() == self.cap {
            // reuse the least-recently-used slot
            let lru = self.nodes[TAIL].prev;
            self.unlink(lru);
            self.map.remove(&self.nodes[lru].key);
            self.nodes[lru].key = key;
            self.nodes[lru].val = val;
            lru
        } else {
            self.nodes.push(Node { key, val, prev: HEAD, next: TAIL });
            self.nodes.len() - 1
        };
        self.map.insert(key, i);
        self.push_front(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists() {
        assert_eq!(to_vec(&from_vec(&[1, 2, 3])), vec![1, 2, 3]);
        assert_eq!(to_vec(&reverse(from_vec(&[1, 2, 3]))), vec![3, 2, 1]);
        assert_eq!(to_vec(&merge(from_vec(&[1, 2, 4]), from_vec(&[1, 3, 4]))), vec![1, 1, 2, 3, 4, 4]);
        assert_eq!(middle(&from_vec(&[1, 2, 3, 4, 5])), Some(3));
        assert_eq!(middle(&from_vec(&[1, 2, 3, 4, 5, 6])), Some(4));
        assert_eq!(to_vec(&remove_nth_from_end(from_vec(&[1, 2, 3, 4, 5]), 2)), vec![1, 2, 3, 5]);
        assert_eq!(to_vec(&remove_nth_from_end(from_vec(&[1]), 1)), Vec::<i32>::new());
        assert_eq!(to_vec(&insert_sorted(from_vec(&[1, 3, 5]), 4)), vec![1, 3, 4, 5]);
        assert_eq!(to_vec(&insert_sorted(from_vec(&[1, 3]), 0)), vec![0, 1, 3]);
        assert_eq!(to_vec(&reorder(from_vec(&[1, 2, 3, 4, 5]))), vec![1, 5, 2, 4, 3]);
        assert_eq!(to_vec(&reorder(from_vec(&[1, 2, 3, 4]))), vec![1, 4, 2, 3]);

        let mut lru = LruCache::new(2);
        lru.put(1, 1);
        lru.put(2, 2);
        assert_eq!(lru.get(1), Some(1));
        lru.put(3, 3); // evicts 2
        assert_eq!(lru.get(2), None);
        lru.put(4, 4); // evicts 1
        assert_eq!(lru.get(1), None);
        assert_eq!(lru.get(3), Some(3));
        assert_eq!(lru.get(4), Some(4));
    }
}
