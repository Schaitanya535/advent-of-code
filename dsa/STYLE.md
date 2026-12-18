# Rust style for DSA

One default for every choice Rust offers ten ways to make. Use the default; step off it only
for the reason listed next to it. Every pattern here is used in `src/`, one file per topic.

## 0. The core vocabulary

These words cover nearly everything. Anything not listed has a listed equivalent.

**Getting your own copy**

| Word           | What it does | Use for |
|----------------|--------------|---------|
| `.clone()`     | a full, independent copy of a value, same type | anything: `Vec`, `String`, structs |
| `.to_owned()`  | an owned copy of borrowed data | `&str` → `String` |
| `.to_vec()`    | an owned copy of a slice | `&[T]` → `Vec<T>` |
| `.to_string()` | a value as text | numbers, chars, anything with `Display` |
| `.copied()`    | on an iterator of `&number`, yields the numbers themselves | `v.iter().copied()` |
| `as`           | converts between number types | `i as i64`, `x as usize` |

`.to_owned()` and `.to_string()` give the same `String` from a `&str`, but say different
things: one takes ownership, the other formats. Printing needs neither: `println!("{x}")`.
Skip `.cloned()` (`.copied()` for non-number items) and `.into()` (a conversion the compiler
has to infer).

**Who owns what**

- Functions borrow their inputs (`&str`, `&[T]`) and return owned values (`String`, `Vec<T>`).
- A function that keeps its input (a constructor, an `insert`) takes it owned:
  `fn new(name: String)`. The caller then moves a value in, or `.to_owned()`s one.
- Struct fields and collections own their contents: `Vec<String>`, `HashMap<String, _>`.
  A `HashMap<&str, _>` borrowing from the input is fine inside one function.
- Look up with a borrow: `map.get(name)` takes a `&str` for a `HashMap<String, _>`.

**References**

| Word    | Meaning |
|---------|---------|
| `&x`    | borrow to read |
| `&mut x`| borrow to write |
| `*x`    | the value behind a reference: `*n += 1` writes through `&mut` |

**`Option`**

| Word                               | Use for |
|------------------------------------|---------|
| `let Some(x) = opt else { return .. };` | take the value or leave early |
| `if let Some(x) = opt { .. }`      | act only when there is a value |
| `while let Some(x) = stack.pop()`  | loop until empty |
| `opt?`                             | inside a function returning `Option`: hand `None` up |
| `.unwrap()`                        | "this can't be `None`" |
| `.unwrap_or(default)`              | a fallback value |

**Containers**

| Type          | Words |
|---------------|-------|
| `Vec`         | `push`, `pop`, `last`, `len`, `is_empty`, `sort`, `swap`, `contains` |
| `VecDeque`    | `push_back`, `pop_front`, `front`, `back` |
| `HashMap`     | `entry(..).and_modify(..).or_insert(..)`, `entry(..).or_default()`, `get`, `insert`, `contains_key`, `remove` |
| `HashSet`     | `insert`, `contains`, `remove` |
| `BinaryHeap`  | `push`, `pop`, `peek`, plus `Reverse` for a min-heap |

**Iterators**

| Word | Does |
|------|------|
| `iter()` / `iter_mut()` | walk by reference / by mutable reference |
| `copied()`              | references to numbers → numbers |
| `enumerate()`           | adds the index: `(i, x)` |
| `rev()`                 | backwards |
| `map(..)` / `filter(..)`| transform / keep some |
| `sum()` `max()` `min()` `count()` | reduce to one value |
| `any(..)` / `all(..)`   | test |
| `take(k)` / `skip(k)`   | first k / all but first k |
| `collect()`             | into a `Vec`, `String`, `HashSet`, `HashMap` |
| `into_iter()`           | walk by value, consuming the collection (turning a map into a `Vec`) |

## 1. Types

### Collections

| Situation                          | Use                                   |
|------------------------------------|---------------------------------------|
| function reads a sequence          | `&[T]`                                |
| function changes items in place    | `&mut [T]`                            |
| function changes the length        | `&mut Vec<T>`                         |
| owning, building, returning        | `Vec<T>`                              |
| fixed size known at compile time   | `[T; N]`: letter counts `[usize; 26]`, direction lists |

A `&Vec<T>` argument also works, but `&[T]` accepts arrays and sub-slices too, so take `&[T]`.
Callers pass `&v` either way.

### Numbers

| Value                                                    | Type    |
|----------------------------------------------------------|---------|
| index, length, count, size                               | `usize` |
| anything you add, subtract, multiply, or that can be negative | `i64` |
| a LeetCode node field (`.val`)        | `i32`, cast at the boundary |
| bit manipulation, masks                                  | `u32` / `u64` |
| bytes of ASCII text                                      | `u8` |

`usize` exists because indexing demands it; keep it to indices and counts. `i64` makes overflow
and "went below zero" problems disappear in the arithmetic. Convert with `as` at the edge:
`v[i as usize]`, `v.len() as i64`.

### Strings

| Situation                                     | Use |
|-----------------------------------------------|-----|
| function reads text                           | `&str` |
| function builds or returns text               | `String` |
| you need `s[i]`, two pointers, positions      | `let c: Vec<char> = s.chars().collect();` |
| letter arithmetic (`- 'a'`, 26-slot counts)   | `s.bytes()` and `(b - b'a') as usize` |
| splitting, trimming, parsing                  | stay on `&str`: `split`, `trim`, `split_once`, `parse` |
| substrings of ASCII text as map keys          | `&s[a..b]` (byte positions; ASCII only) |
| `Vec<char>` back to text                      | `c.iter().collect::<String>()` |

Default for anything index-shaped: `Vec<char>`. A `String` cannot be indexed (`s[i]`), because
it is UTF-8 bytes and a char can span several of them.

### Building strings

| Situation              | Use |
|------------------------|-----|
| char by char           | `String::new()` + `push(ch)` / `push_str(&piece)` |
| one formatted piece    | `format!("{x}-{y}")` |
| a list of pieces       | `let parts: Vec<String> = ...collect();` then `parts.join(",")` |

## 2. Method cheat sheet

### Strings

```rust
input.lines()                     // line by line
input.split("\n\n")               // blocks
s.split(',')  s.split_whitespace()
s.split_once(": ")                // "key: rest" → Some(("key", "rest"))
s.strip_prefix("[*")              // Some(rest) if s starts with it: test and cut in one call
s.trim()  s.trim_matches(['[', ']'])
s.starts_with('#')  s.contains("->")
s.parse::<i64>().unwrap()         // works on &str directly
s.chars()  s.bytes()
c.to_digit(10)                    // '7' → Some(7)
c.is_ascii_digit()

let v: Vec<i64> = s.split(',').map(|t| t.parse().unwrap()).collect();
```

### Strings as byte arrays

`s[i]` does not compile on strings (UTF-8: byte offset ≠ char position). When the input is
ASCII — LeetCode's "lowercase English letters" — index bytes instead:

```rust
let b = s.as_bytes();              // &[u8], O(1) indexing
b[i] == b[j]                       // two pointers / palindrome
(b[i] - b'a') as usize             // letter → 0..26 index
let mut count = [0u32; 26];        // frequency array (anagrams)
b[i].is_ascii_digit()  (b[i] - b'0')
s.chars().rev()                    // reversal stays on chars
String::from_utf8(bytes).unwrap()  // bytes → String
```

For true Unicode (rare in problems): `s.chars().collect::<Vec<char>>()` and index that.

### Numbers

```rust
x.rem_euclid(m)        // modulo that is never negative: (-1).rem_euclid(100) == 99
x.abs()  x.pow(2)  x.signum()  a.abs_diff(b)
a.min(b)  a.max(b)  x.clamp(lo, hi)
a.div_ceil(b)
i64::MAX  usize::MAX
```

Rust's `%` keeps the sign of the left side (`-1 % 100 == -1`), unlike Python's. Anything that
wraps around a circle uses `rem_euclid`.

### Vec

```rust
vec![0; n]  vec![vec!['.'; cols]; rows]
v.dedup()                          // drop adjacent repeats (sort first for all repeats)
v.retain(|&x| x > 0)               // keep only matching items, in place
v.reverse()  v.extend(other)  v.contains(&x)  v.first()  v.last()
v.iter().position(|&x| x == t)     // index of the first match
v.iter().zip(w.iter())             // walk two sequences side by side
v.iter().max_by_key(|p| p.1)       // the item with the largest key
let m: HashMap<_, _> = pairs.into_iter().collect();   // Vec of (k, v) → map
```

Map moves (count, group, read with a default) are in section 4.

## 3. Loops and iterators

Always start from `.iter()`. For numbers (and tuples of numbers), add `.copied()` right after
it, so you hold plain values: no `&x`, `*x` or `**x` anywhere.

Pick the loop by one question: **do I need positions, or just values?**

```rust
for x in v.iter().copied() { }                  // number values
for s in v.iter() { }                           // non-Copy values (String, Vec): read via reference
for x in v.iter_mut() { *x += 1; }              // change each item in place
for (i, x) in v.iter().copied().enumerate() { } // a value and its own index
for i in 0..n { }                               // positions: v[i - 1], v[j], two arrays at once
for i in (0..n).rev() { }                       // positions, backwards
while lo < hi { }                               // pointers that move by varying amounts
while let Some(x) = stack.pop() { }             // drain a stack / queue
```

Iterator chains for **one-step transforms**:

```rust
let total: i64 = v.iter().sum();
let best = v.iter().copied().max().unwrap();
let evens: Vec<i64> = v.iter().copied().filter(|&x| x % 2 == 0).collect();
let count = v.iter().copied().filter(|&x| x > 0).count();
let ok = v.iter().copied().all(|x| x >= 0);
let squares: Vec<i64> = v.iter().copied().map(|x| x * x).collect();
let words: Vec<&str> = s.split_whitespace().collect();
```

- `map`, `all`, `any`, `max_by_key` closures take the value: `|x|`.
  `filter` hands you a reference, unpacked in the pattern: `|&x|`.
- Up to three adapters, and one-line closures. Longer than that: a `for` loop.
- A body that pushes, inserts, or breaks is a `for` loop, never `for_each`.
- `collect` needs a target type: `let v: Vec<_> = ...collect();`

### Splitting sequences

| Need                                        | Use |
|---------------------------------------------|-----|
| pass part of an array to a function         | a slice (no copy): `&a[1..]`, `&a[l..r]` |
| cut in two                                  | `let (left, right) = a.split_at(k);` |
| change two parts at once                    | `let (left, right) = a.split_at_mut(k);` |
| recursion that must know original positions | pass indices `(lo, hi)` and the whole slice |
| walk part of a sequence                     | `a[k..].iter()` |
| every k-th item                             | `a.iter().skip(j).step_by(k)` |
| consecutive pairs                           | `a.windows(2)` → `w[0]`, `w[1]` |
| fixed-size groups                           | `a.chunks(k)` (the last group may be shorter) |

Slices for passing, iterators for walking. A slice is a pointer and a length, so `&a[1..]`
costs nothing.

## 4. Common moves

| Move                           | Always written as |
|--------------------------------|-------------------|
| count into a map               | `m.entry(k).and_modify(\|n\| *n += 1).or_insert(1);` |
| append into a map of lists     | `m.entry(k).or_default().push(v);` |
| read a map with a default      | `m.get(&k).copied().unwrap_or(0)` |
| membership                     | `HashSet` + `contains(&x)` |
| ordered map: floor / ceiling   | `BTreeMap` + `range(..=x).next_back()` / `range(x..).next()` |
| stack                          | `Vec`: `push` / `pop` / `last` |
| queue                          | `VecDeque`: `push_back` / `pop_front` |
| max-heap / min-heap            | `BinaryHeap<T>` / `BinaryHeap<Reverse<T>>` |
| heap with a priority           | a tuple, priority first: `Reverse((dist, node))` |
| first index where a test flips | `a.partition_point(\|&x\| x < t)` |
| sort                           | `sort()`, `sort_by_key(\|x\| ..)` |
| sort descending                | `sort_by_key(\|x\| Reverse(..))` |
| sort floats                    | `sort_by(\|a, b\| a.total_cmp(b))` |
| swap two items / variables     | `v.swap(i, j)` / `std::mem::swap(&mut a, &mut b)` |
| "infinity"                     | `i64::MAX` / `usize::MAX`, checked before adding to it |
| unwrap an `Option` early       | `let Some(x) = opt else { return ... };` |
| function that can fail         | return `Option<T>`, use `?` inside |
| recursion that needs state     | inner `fn go(.., state: &mut T)`, not a closure |
| memoised recursion             | inner `fn go(.., memo: &mut HashMap<K, V>)` |
| backtracking                   | `path.push(x); go(..); path.pop();` |
| several kinds of one thing     | `enum` whose variants carry data, then `match`: `Op::Mul(i64)` |
| derive on small structs        | `Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord` |
|                                | (no `Copy` if it holds a `Vec` or `String`) |
| a borrow fight in an interview | `.clone()` it, say why, move on |

## 5. Grids

```rust
let g: Vec<Vec<char>> = input.lines().map(|l| l.chars().collect()).collect();
let (rows, cols) = (g.len(), g[0].len());
let mut seen = vec![vec![false; cols]; rows];
```

- Positions are `(usize, usize)`, named `(r, c)`; loop with `for r in 0..rows { for c in 0..cols {`.
- Neighbours come from **one helper** that does the bounds check, so no other code
  subtracts from a `usize` (`grids::neighbors`, using `checked_add_signed`).
- BFS: `VecDeque<(usize, usize)>`; mark `seen` when you **push**, not when you pop.
- Sparse or geometric problems (few points, rotations, unbounded space):
  `HashSet<(i64, i64)>` and plain arithmetic, no bounds at all.

## 6. Trees and lists

| Shape                                    | Type |
|------------------------------------------|------|
| LeetCode binary tree                     | `Option<Rc<RefCell<TreeNode>>>` |
| a tree you define yourself               | `Option<Box<Node>>` |
| parent pointers, graphs, doubly linked   | arena: `Vec<Node>` with `usize` indices as pointers |
| LeetCode linked list                     | `Option<Box<ListNode>>` |

The LeetCode tree template, for every recursive tree function:

```rust
fn solve(root: &Option<Rc<RefCell<TreeNode>>>) -> i64 {
    let Some(node) = root else { return 0 };   // base case
    let node = node.borrow();                  // read access for the rest of the function
    let left = solve(&node.left);
    let right = solve(&node.right);
    node.val as i64 + left.max(right)          // combine
}
```

- Take `&Option<..>` so callers keep ownership.
- Read with `.borrow()`, write with `.borrow_mut()`; never hold both on the same node.
- Need a global answer too (diameter, max path sum)? Return what the parent needs, and pass a
  `best: &mut i64` to record the global answer.
- Iterative traversal: a `Vec` stack or `VecDeque` of `Rc` clones (`Rc::clone(&n)` is cheap).

Linked lists, four moves:

- `node.next.take()` detaches the rest of the list (leaves `None` behind).
- `while let Some(node) = cur { ..; cur = &node.next; }` walks read-only.
- `cur = cur.next.as_mut().unwrap();` walks while editing.
- A dummy head removes the "change the head" special case.

## 7. When the compiler says no

The one rule behind most errors: **at any moment a value has either one `&mut` or any number
of `&`, never both.** Each fix either shortens a borrow, copies a value out, or splits one
borrow into two that don't overlap.

**`cannot borrow v as mutable because it is also borrowed as immutable` (E0502)**
- Cause: `for x in v.iter() { v.push(..) }`, or `let a = &v[0]; v.push(..);`
- Fix: loop over `0..v.len()` and copy `v[i]` out; or collect changes, apply after.

**Same error on a `HashMap`**
- Cause: `if let Some(x) = m.get(&k) { m.insert(..) }`
- Fix: `let x = m.get(&k).copied();` first; or use `entry`.

**`cannot borrow v as mutable more than once` (E0499)**
- Cause: `let a = &mut v[i]; let b = &mut v[j];`
- Fix: `v.swap(i, j)`; or copy the values out and write back; or `split_at_mut`.

**`cannot move out of index of Vec<String>` (E0507)**
- Cause: `let s = v[i];` where the item is not `Copy`.
- Fix: borrow `&v[i]`, or `v[i].clone()`.

**`cannot move out of ... which is behind a mutable reference`**
- Cause: taking an `Option` field out of a struct.
- Fix: `node.next.take()` (leaves `None`), or `std::mem::replace`.

**`borrow of moved value` / `use of moved value` (E0382)**
- Cause: passed `v` to a function, then used it again.
- Fix: pass `&v`; or `.clone()` if the callee must own it.

**`returns a value referencing data owned by the current function` (E0515, E0597)**
- Cause: returning a `&str` or `&[T]` that points into a local variable.
- Fix: return the owned `String` / `Vec<T>`.

**`cannot borrow *self as mutable` inside `for x in self.items.iter()`**
- Cause: calling a `&mut self` method while iterating a field.
- Fix: loop over `0..self.items.len()`, or copy what you need out first.

**Borrow errors from a recursive closure**
- Cause: closures can't easily recurse while holding `&mut` state.
- Fix: an inner `fn` with `&mut` parameters.

**`attempt to subtract with overflow` (panic)**
- Cause: a `usize` went below 0.
- Fix: compute in `i64`; or `checked_sub`, `checked_add_signed`.

**`attempt to add with overflow` (panic)**
- Cause: `i32` too small.
- Fix: `i64`.

**`the trait Ord is not implemented for f64`**
- Cause: sorting or heaping floats.
- Fix: `sort_by(|a, b| a.total_cmp(b))`; or keep integers (squared distances).

**`the type str cannot be indexed by usize`**
- Cause: `s[i]`.
- Fix: `let c: Vec<char> = s.chars().collect();` once at the top.

**`byte index N is not a char boundary` (panic)**
- Cause: `&s[a..b]` cutting through a multi-byte char.
- Fix: slice the `Vec<char>`, not the `&str`.

**`type annotations needed` on `collect` / `sum` / `parse`**
- Cause: Rust can't infer the target type.
- Fix: `let v: Vec<_> = ..`, `let t: i64 = ..sum()`, `parse::<i64>()`.

**`expected i64, found &i64` (or `&&i64`) in a closure**
- Cause: iterating references.
- Fix: `.iter().copied()`.

**`... ExactSizeIterator` / `DoubleEndedIterator is not satisfied`**
- Cause: `.rev()` or `.len()` on an iterator that can't do it, e.g. `chars().skip(1).rev()`.
- Fix: slice first (`s[1..].chars().rev()`), or collect to a `Vec`.
