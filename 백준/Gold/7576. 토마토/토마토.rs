use std::io::{self, Read};
use std::collections::VecDeque;

const DIRS: [(i32, i32); 4] = [
    (-1, 0),
    (1, 0),
    (0, -1),
    (0, 1),
];

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let m: usize = tokens.next().unwrap().parse().unwrap();
    let n: usize = tokens.next().unwrap().parse().unwrap();

    let mut arr: Vec<Vec<i32>> = (0..n)
        .map(|_| {
            (0..m)
            .map(|_| tokens.next().unwrap().parse().unwrap())
            .collect()
        })
        .collect();

    let mut starts: Vec<(i32, i32)> = vec!();

    let mut result = 0;

    for r in 0..n {
        for c in 0..m {
            if arr[r][c] == 1{
                starts.push((r as i32, c as i32));
            }
        }
    }

    result = bfs(n, m, &mut arr, &starts);

    let done = !arr.iter().flatten().any(|&v| v == 0);

    if done {
        println!("{result}");
    } else {
        println!("-1");
    }

}

fn bfs(n: usize, m: usize,arr: &mut Vec<Vec<i32>>, starts: &Vec<(i32, i32)>) -> i32 {
    
    let mut q: VecDeque<(i32, i32, i32)> = starts
        .iter()
        .map(|&(r, c)| (r, c, 0))
        .collect();

    let mut count = 0;

    while let Some(cur) = q.pop_front() {

        count = count.max(cur.2);

        for (dr, dc) in DIRS {
            let nr: i32 = cur.0 + dr;
            let nc: i32 = cur.1 + dc;

            if !valid(n as i32, m as i32, nr, nc) {
                continue;
            }

            if arr[nr as usize][nc as usize] == -1 || arr[nr as usize][nc as usize] == 1 {
                continue;
            }

            arr[nr as usize][nc as usize] = 1;
            q.push_back((nr, nc, cur.2 + 1));
        }
    }

    count

}

fn valid(n: i32, m: i32, r: i32, c: i32) -> bool {
    0 <= r && r < n && 0 <= c && c < m
}