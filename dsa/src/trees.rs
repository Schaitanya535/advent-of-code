//! 8. Trees: LeetCode's Rc<RefCell<TreeNode>>, plus a Box tree for your own code

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

/// The LeetCode definition (val is i32 because LeetCode fixes it).
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

pub type Tree = Option<Rc<RefCell<TreeNode>>>;

pub fn new_node(val: i32) -> Rc<RefCell<TreeNode>> {
    Rc::new(RefCell::new(TreeNode { val, left: None, right: None }))
}

/// Build from LeetCode's level-order list, e.g. [3, 9, 20, null, null, 15, 7].
pub fn from_level(vals: &[Option<i32>]) -> Tree {
    let Some(Some(v0)) = vals.first().copied() else { return None };
    let root = new_node(v0);
    let mut q = VecDeque::from([Rc::clone(&root)]);
    let mut i = 1;
    while i < vals.len() {
        let cur = q.pop_front().unwrap();
        if let Some(v) = vals[i] {
            let n = new_node(v);
            cur.borrow_mut().left = Some(Rc::clone(&n));
            q.push_back(n);
        }
        i += 1;
        if i < vals.len() {
            if let Some(v) = vals[i] {
                let n = new_node(v);
                cur.borrow_mut().right = Some(Rc::clone(&n));
                q.push_back(n);
            }
        }
        i += 1;
    }
    Some(root)
}

/// The template: base case, borrow, recurse left and right, combine.
pub fn max_depth(root: &Tree) -> usize {
    let Some(node) = root else { return 0 };
    let node = node.borrow();
    let left = max_depth(&node.left);
    let right = max_depth(&node.right);
    1 + left.max(right)
}

/// BFS by level: `for _ in 0..q.len()` processes exactly one level.
pub fn level_order(root: &Tree) -> Vec<Vec<i32>> {
    let mut out = Vec::new();
    let Some(root) = root else { return out };
    let mut q = VecDeque::from([Rc::clone(root)]);
    while !q.is_empty() {
        let mut level = Vec::new();
        for _ in 0..q.len() {
            let node = q.pop_front().unwrap();
            let node = node.borrow();
            level.push(node.val);
            if let Some(l) = &node.left {
                q.push_back(Rc::clone(l));
            }
            if let Some(r) = &node.right {
                q.push_back(Rc::clone(r));
            }
        }
        out.push(level);
    }
    out
}

/// Iterative in-order: go left as far as possible, pop, visit, go right.
pub fn inorder(root: &Tree) -> Vec<i32> {
    let mut out = Vec::new();
    let mut stack: Vec<Rc<RefCell<TreeNode>>> = Vec::new();
    let mut cur = root.clone();
    while cur.is_some() || !stack.is_empty() {
        while let Some(node) = cur {
            cur = node.borrow().left.clone();
            stack.push(node);
        }
        let node = stack.pop().unwrap();
        out.push(node.borrow().val);
        cur = node.borrow().right.clone();
    }
    out
}

/// Pass constraints down: every node must sit inside (lo, hi).
pub fn is_valid_bst(root: &Tree) -> bool {
    fn go(t: &Tree, lo: i64, hi: i64) -> bool {
        let Some(node) = t else { return true };
        let node = node.borrow();
        let v = node.val as i64;
        lo < v && v < hi && go(&node.left, lo, v) && go(&node.right, v, hi)
    }
    go(root, i64::MIN, i64::MAX)
}

/// Return one thing, record another: max path sum.
/// gain() returns the best downward path (what a parent can extend);
/// the best path *through* this node (both sides) goes into `best`.
pub fn max_path_sum(root: &Tree) -> i64 {
    fn gain(t: &Tree, best: &mut i64) -> i64 {
        let Some(node) = t else { return 0 };
        let node = node.borrow();
        let left = gain(&node.left, best).max(0); // a negative branch is better skipped
        let right = gain(&node.right, best).max(0);
        let v = node.val as i64;
        *best = (*best).max(v + left + right);
        v + left.max(right)
    }
    let mut best = i64::MIN;
    gain(root, &mut best);
    best
}

/// Lowest common ancestor: bubble up whichever side found something.
pub fn lca(root: &Tree, p: i32, q: i32) -> Option<i32> {
    let Some(node) = root else { return None };
    let node = node.borrow();
    if node.val == p || node.val == q {
        return Some(node.val);
    }
    let left = lca(&node.left, p, q);
    let right = lca(&node.right, p, q);
    match (left, right) {
        (Some(_), Some(_)) => Some(node.val), // one on each side: this is the split point
        (found, None) | (None, found) => found,
    }
}

/// Writing through RefCell: invert (mirror) the tree in place.
pub fn invert(root: &Tree) {
    let Some(node) = root else { return };
    let mut node = node.borrow_mut();
    let (left, right) = (node.left.take(), node.right.take());
    invert(&left);
    invert(&right);
    node.left = right;
    node.right = left;
}

/// Build from preorder + inorder with slices: root = pre[0], split inorder at the root.
/// (O(n²) from the position() scan; a value -> index HashMap makes it O(n).)
pub fn build(pre: &[i32], ino: &[i32]) -> Tree {
    let first = pre.first().copied()?;
    let k = ino.iter().position(|&x| x == first).unwrap();
    let node = new_node(first);
    node.borrow_mut().left = build(&pre[1..=k], &ino[..k]);
    node.borrow_mut().right = build(&pre[k + 1..], &ino[k + 1..]);
    Some(node)
}

/// Serialize (preorder, '#' for null): tree walk + collect pieces + join.
pub fn serialize(root: &Tree) -> String {
    fn go(t: &Tree, out: &mut Vec<String>) {
        let Some(node) = t else {
            out.push("#".to_string());
            return;
        };
        let node = node.borrow();
        out.push(node.val.to_string());
        go(&node.left, out);
        go(&node.right, out);
    }
    let mut out = Vec::new();
    go(root, &mut out);
    out.join(",")
}

// ── Box tree: a BST you own ─────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct BNode {
    pub val: i64,
    pub left: Option<Box<BNode>>,
    pub right: Option<Box<BNode>>,
}

#[derive(Default)]
pub struct Bst {
    root: Option<Box<BNode>>,
}

impl Bst {
    /// Walk a `&mut Option<Box<_>>` cursor down to the empty slot, then fill it.
    pub fn insert(&mut self, val: i64) {
        let mut cur = &mut self.root;
        while let Some(node) = cur {
            cur = if val < node.val { &mut node.left } else { &mut node.right };
        }
        *cur = Some(Box::new(BNode { val, left: None, right: None }));
    }

    pub fn contains(&self, val: i64) -> bool {
        let mut cur = &self.root;
        while let Some(node) = cur {
            if val == node.val {
                return true;
            }
            cur = if val < node.val { &node.left } else { &node.right };
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trees() {
        let t = from_level(&[Some(3), Some(9), Some(20), None, None, Some(15), Some(7)]);
        assert_eq!(max_depth(&t), 3);
        assert_eq!(level_order(&t), vec![vec![3], vec![9, 20], vec![15, 7]]);
        assert_eq!(inorder(&t), vec![9, 3, 15, 20, 7]);
        assert_eq!(serialize(&t), "3,9,#,#,20,15,#,#,7,#,#");

        assert!(is_valid_bst(&from_level(&[Some(2), Some(1), Some(3)])));
        assert!(!is_valid_bst(&from_level(&[Some(5), Some(1), Some(4), None, None, Some(3), Some(6)])));

        let p = from_level(&[Some(-10), Some(9), Some(20), None, None, Some(15), Some(7)]);
        assert_eq!(max_path_sum(&p), 42);

        let l = from_level(&[Some(3), Some(5), Some(1), Some(6), Some(2), Some(0), Some(8)]);
        assert_eq!(lca(&l, 5, 1), Some(3));
        assert_eq!(lca(&l, 6, 2), Some(5));

        let inv = from_level(&[Some(4), Some(2), Some(7), Some(1), Some(3)]);
        invert(&inv);
        assert_eq!(level_order(&inv), vec![vec![4], vec![7, 2], vec![3, 1]]);

        let b = build(&[3, 9, 20, 15, 7], &[9, 3, 15, 20, 7]);
        assert_eq!(b, t);

        let mut s = Bst::default();
        for x in [5, 3, 8, 1] {
            s.insert(x);
        }
        assert!(s.contains(1) && s.contains(8) && !s.contains(4));
    }
}
