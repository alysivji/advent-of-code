use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;

// not sure why this is an &str, but sure
const TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

fn parse_input(input: &str) -> Vec<i32> {
    input
        .split_whitespace()
        .map(|item| item.parse::<i32>().unwrap())
        .collect()
}

#[derive(PartialEq)]
enum HeapKind {
    MIN,
    MAX
}

fn find_most_common(ids: &Vec<i32>, n: i8, kind: HeapKind) -> i32 {
    // build the counter
    let mut counter: HashMap<i32, i32> = HashMap::new();
    for id in ids {
        // entry API
        let count = counter.entry(*id).or_insert(0);
        // i assume this is updating via a pointer
        *count += 1;
    }

    // sort by counts
    let mut heap: BinaryHeap<(i32, &i32)> = BinaryHeap::new();
    for (key, val) in counter.iter() {
        let val_to_use;
        if kind == HeapKind::MIN {
            val_to_use = -1 * *val;
        } else {
            val_to_use = *val;
        }
        heap.push((val_to_use, key))
    }

    // find top n and multiple together
    let mut result: i32 = 1;
    for _num in 0..n {
        let (_, &key) = heap.pop().unwrap();
        result *= &key;
    }

    return result;
}

fn main() {
    let test_ids: Vec<i32> = parse_input(TEST_INPUT);

    let puzzle_input = fs::read_to_string("data/day01_input.txt").expect("Failed to read input.");
    let puzzle_ids = parse_input(&puzzle_input);

    // // part 1
    assert_eq!(find_most_common(&test_ids, 3, HeapKind::MAX), 186276);
    let part1 = find_most_common(&puzzle_ids, 3, HeapKind::MAX);
    println!("Part 1: {part1}");

    // part 2
    assert_eq!(find_most_common(&test_ids, 3, HeapKind::MIN), 193050);
    let part2 = find_most_common(&puzzle_ids, 3, HeapKind::MIN);
    println!("Part 1: {part2}")
}
