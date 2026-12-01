use std::io::{self, Read};
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let k: usize = tokens.next().unwrap().parse().unwrap();

    let mut jewels: Vec<(i32, i32)> = (0..n)
        .map(|_| (
            tokens.next().unwrap().parse().unwrap(),
            tokens.next().unwrap().parse().unwrap(),
        ))
        .collect();

    let mut bags: Vec<i32> = (0..k)
        .map(|_| tokens.next().unwrap().parse().unwrap(),)
        .collect();

    jewels.sort_unstable();
    bags.sort_unstable();

    let mut pq = BinaryHeap::new();
    let mut result: i64 = 0;
    let mut i = 0;

    for bag in bags {
        while i < n && jewels[i].0 <= bag {
            pq.push(jewels[i].1);
            i += 1
        }

        if let Some(value) = pq.pop() {
            result += value as i64;
        }
    }

    println!("{result}");
}