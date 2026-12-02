use std::collections::BinaryHeap;
use std::collections::HashMap;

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

fn part1(ids: Vec<u32>) -> u32 {
    // build the counter
    let mut counter: HashMap<u32, u32> = HashMap::new();
    for id in ids {
        // entry API
        let count = counter.entry(id).or_insert(0);
        // i assume this is updating via a pointer
        *count += 1;
    }

    // sort by counts
    let mut heap: BinaryHeap<(&u32, &u32)> = BinaryHeap::new();
    for (key, val) in counter.iter() {
        heap.push((val, key))
    }

    // find top 3
    let mut result: u32 = 1;
    for _num in 0..3 {
        let (_, &key) = heap.pop().unwrap();
        result *= &key;
    }

    return result;
}

fn main() {
    let ids: Vec<u32> = TEST_INPUT
        .split_whitespace()
        .map(|item| item.parse::<u32>().unwrap())
        .collect();

    let part1_test_result = part1(ids);
    assert_eq!(part1_test_result, 186276);

    println!("Part 1: {part1_test_result}")
}
