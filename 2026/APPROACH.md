# Approaching an AoC day

Data first, logic second. Every day goes through four steps:

1. **Name what one line (or block) is**, and give it a type.
2. **`fn parse(input: &str) -> Vec<Thing>`**: the only function that touches strings.
3. **Signatures before bodies**: `fn part1(things: &[Thing]) -> i64 { todo!() }`.
4. **Logic** over the types, using a pattern from `dsa/`.

A well-chosen type removes branches from the logic:

- `L68` / `R12` parsed as one signed number (`-68`, `+12`): no direction check, just
  `pos = (pos + d).rem_euclid(100)`.
- A column of numbers with an operator, parsed as `Problem { op: Op, nums: Vec<i64> }`:
  one `match op` per column picks `sum()` or `product()`.
- Several kinds of instruction, parsed as an `enum` whose variants carry their numbers:
  `match` covers every kind, and a variant can't exist without its data.

## What one line becomes

| Input looks like | Type |
|---|---|
| a number per line | `Vec<i64>` |
| a direction and an amount (`L68`) | `Vec<i64>`, signed |
| `a-b` ranges | `Vec<(i64, i64)>` |
| `x,y` / `x,y,z` | `Vec<(i64, i64)>` / `Vec<[i64; 3]>` |
| a line of digits | `Vec<Vec<u32>>`, via `to_digit(10)` |
| a grid read by position | `Vec<Vec<char>>` |
| a grid where only some cells matter | `HashSet<(i64, i64)>` of those cells |
| `node: a b c` | `HashMap<String, Vec<String>>` |
| one of several kinds of line | `enum` whose variants carry data |
| several fields per line | `struct` |
| two sections separated by a blank line | `input.split_once("\n\n")`, then parse each |

## Parsing into an enum

```rust
enum Op { Append(i64), Mul(i64), Replace(i64, i64), Oct }

fn parse_op(s: &str) -> Op {
    let s = s.trim_matches(['[', ']']);
    let num = |t: &str| t.parse::<i64>().unwrap();
    if let Some(n) = s.strip_prefix('*') {
        Op::Mul(num(n))
    } else if let Some((a, b)) = s.split_once("->") {
        Op::Replace(num(a), num(b))
    } else if s == "oct" {
        Op::Oct
    } else {
        Op::Append(num(s))
    }
}
```

The string, number and Vec methods used here are in `dsa/STYLE.md`, section 2.
