use std::io::{self, Read, Write, BufWriter};
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let mut out = BufWriter::new(io::stdout().lock());

    //
    

    let v: usize = tokens.next().unwrap().parse().unwrap();
    let e: usize = tokens.next().unwrap().parse().unwrap();
    let start: usize = tokens.next().unwrap().parse().unwrap();

    let mut dist = vec!(i32::MAX; v + 1);
    dist[start] = 0;

    let mut edges: Vec<Vec<(usize, i32)>> = vec![vec![]; v + 1];

    for _ in 0..e {
        let s: usize = tokens.next().unwrap().parse().unwrap();
        let e: usize = tokens.next().unwrap().parse().unwrap();
        let cost: i32 = tokens.next().unwrap().parse().unwrap();

        edges[s].push((e, cost));
    }

    dijkstra(&mut dist, &mut edges, start);

    for i in 1..=v {
        if dist[i] == i32::MAX {
            writeln!(out, "INF").unwrap();
        } else {
            writeln!(out, "{}", dist[i]).unwrap();
        }
    }

    out.flush().unwrap();
}

fn dijkstra(dist: &mut Vec<i32>, edges: &mut [Vec<(usize, i32)>], start: usize) {
    let mut pq: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();
    pq.push(Reverse((0, start)));

    while let Some(Reverse((cost, node))) = pq.pop() {
        if cost > dist[node] {
            continue;
        }

        for &(next, weight) in &edges[node] {
            let next_cost = cost + weight;

            if next_cost < dist[next] {
                dist[next] = next_cost;
                pq.push(Reverse((next_cost, next)));
            }
        }
    }
}