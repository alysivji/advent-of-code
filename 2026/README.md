# Advent of Code 2026

Learning Rust by working my way through [Advent of Code 2026](https://adventofcode.com/).

#### Table of Contents
- [Installation Notes](#installation-notes)
- [Daily Impressions](#daily-impressions)
  - [Day 1: Dusty Shed](#day-1-dusty-shed)

## Installation Notes

- `rustup` is the rust version manager
- created this project: `cargo init --name aoc2026`
- run code: `cargo run`

## Daily Impressions

### [Day 1: Dusty Shed](https://adventofcode.com/2026/day/1)

Easy puzzle, but I have next-to-no experience with Rust so this was a pretty difficult challenge. Have just read Chapters 1 and 3 of [The Rust Book](https://doc.rust-lang.org/book/).

Don't really know the data structures or understand borrowing, but Google / Google AI helped me out. To create a Python Counter, I had to use a HashMap and BinaryHeap which is definitely the right solution but feels weird when you have no idea what is going on. Also learned how to use Enums and check value equivalency against said Enum.

Part 2 was a simple twist on Part 1, but it did have me change my data types from `u32` to `i32`. Feels like I'm going to have to think a bit more about how I initially declare data types.

TBH, I'm not sure how deep I should be going into syntax and other nonsense vs focusing on language concepts. I'm also doing a [Rust class](https://scriptertorust.com/) with my old engineering coach so hopefully having coaching will help me understand the actual things to focus on.

Note to self: need to figure out the best way of having multiple solutions in a single Rust package before I start Day 2.
