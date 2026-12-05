use std::io::{self, Read};
use std::collections::BinaryHeap;
use std::cmp::Reverse;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let e: usize = tokens.next().unwrap().parse().unwrap();

    

    let mut adj: Vec<Vec<(usize, i32)>> = vec![vec![]; n + 1];

    for _ in 0..e {
        let s: usize = tokens.next().unwrap().parse().unwrap();
        let e: usize = tokens.next().unwrap().parse().unwrap();
        let cost: i32 = tokens.next().unwrap().parse().unwrap();

        adj[s].push((e, cost));
        adj[e].push((s, cost));
    }

    let v1: usize = tokens.next().unwrap().parse().unwrap();
    let v2: usize = tokens.next().unwrap().parse().unwrap();

    let mut result = 0;
    
    let d1 = dijkstra(n, 1, &adj);
    let d2 = dijkstra(n, v1, &adj);
    let d3 = dijkstra(n, v2, &adj);

    let path1 = d1[v1]
        .saturating_add(d2[v2])
        .saturating_add(d3[n]);

    let path2 = d1[v2]
        .saturating_add(d3[v1])
        .saturating_add(d2[n]);

    let result = path1.min(path2);

    println!("{}", if result == i32::MAX { -1 } else { result });


}

fn dijkstra(
    n: usize,
    start: usize,
    adj: &[Vec<(usize, i32)>],
) -> Vec<i32> {
    let mut pq= BinaryHeap::new();
    let mut dist = vec![i32::MAX; n + 1];

    dist[start] = 0;
    pq.push(Reverse((0, start)));

    while let Some(Reverse((cost, node))) = pq.pop() {
        if cost > dist[node] {
            continue;
        }

        for &(next, weight) in &adj[node] {
            let next_cost = cost + weight;

            if next_cost < dist[next] {
                dist[next] = next_cost;
                pq.push(Reverse((next_cost, next)));
            }
        }
    }
    
    dist
}