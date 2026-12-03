use std::io::{self, Read, Write, BufWriter};
use std::collections::HashMap;

fn main() {
    // input
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();
    // output
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let tc: usize = tokens.next().unwrap().parse().unwrap();

    for _ in 0..tc {
        let f: usize = tokens.next().unwrap().parse().unwrap();

        let mut table = HashMap::new();
        let mut increment = 0;

        let mut parent: Vec<usize> = (0.. 2 * f).collect();
        let mut size: Vec<usize> = vec![1; 2 * f];


        for _ in 0..f {
            let a = tokens.next().unwrap();
            let b = tokens.next().unwrap();

            if !table.contains_key(a) {
                table.insert(a, increment);
                increment += 1;
            }

            let a = *table.get(a).unwrap();

            if !table.contains_key(b) {
                table.insert(b, increment);
                increment += 1;
            }

            let b = *table.get(b).unwrap();

            let count = union(&mut parent, &mut size, a, b) as usize;

            writeln!(out, "{}", count).unwrap();

        }

    }

    out.flush().unwrap();
}

fn find(parent: &mut Vec<usize>, x: usize) -> usize {
    if parent[x] != x {
        parent[x] = find(parent, parent[x]);
    }

    parent[x]
}

fn union(
    parent: &mut Vec<usize>, 
    size: &mut Vec<usize>,
    x: usize, 
    y: usize
) -> usize {
    let mut px = find(parent, x);
    let mut py = find(parent, y);

    if px == py { return size[px]; };

    if size[px] < size[py] {
        std::mem::swap(&mut px, &mut py);
    }

    parent[py] = px;
    size[px] += size[py];

    size[px]
}

fn get_id(a: &str, b: &str, table: HashMap<&str, i32>) -> (i32, i32) {
    todo!()
}