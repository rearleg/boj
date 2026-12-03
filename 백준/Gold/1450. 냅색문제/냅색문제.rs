use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let c: usize = tokens.next().unwrap().parse().unwrap();

    let mut arr: Vec<i32> = (0..n)
        .map(|_| tokens.next().unwrap().parse().unwrap())
        .collect();

    let mid = n / 2;
    let mut left_sum: Vec<i64> = vec!();
    let mut right_sum: Vec<i64> = vec!();
    dfs(&arr[0..mid], c as i64,&mut left_sum, 0, 0);
    dfs(&arr[mid..], c as i64, &mut right_sum, 0, 0);

    right_sum.sort_unstable();

    let mut result = 0;
    for &weight in &left_sum {
        result += right_sum.partition_point(|&x| x <= c as i64 - weight);
    }

    println!("{}", result);
}

fn dfs(arr: &[i32], c: i64, result: &mut Vec<i64>, idx: usize, sum: i64){

    if sum > c {
        return;
    }

    if idx == arr.len() {
        result.push(sum);
        return;
    }

    dfs(arr, c, result, idx + 1, sum);
    dfs(arr, c, result, idx + 1, sum + arr[idx] as i64);
}