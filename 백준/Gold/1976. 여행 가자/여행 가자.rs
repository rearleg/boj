use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap(); // 도시 수
    let m: usize = tokens.next().unwrap().parse().unwrap(); // 경로 수

    let mut parent: Vec<usize> = (0..=n).collect();
    
    for i in 1..=n {
        for j in 1..=n {
            let c: usize = tokens.next().unwrap().parse().unwrap();
            if c == 1 {
                union(&mut parent, i, j);
            }
        }
    }

    let path: Vec<usize> = (0..m)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();

    let root = find(&mut parent, path[0]);
    
    let result = path.iter()
        .all(|&x| find(&mut parent, x) == root);

    println!("{}", if result { "YES" } else { "NO" });

    
}

fn find(parent: &mut Vec<usize>, x: usize) -> usize {
    if parent[x] != x {
        parent[x] = find(parent, parent[x]);
    }

    parent[x]
}

fn union(parent: &mut Vec<usize>, x: usize, y: usize) -> bool {
    let px = find(parent, x);
    let py = find(parent, y);

    if px == py { return false; }

    if px < py {
        parent[py] = px;
    } else {
        parent[px] = py;
    }

    true

}