use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let c: usize = tokens.next().unwrap().parse().unwrap();

    let mut arr = vec![];
    for _ in 0..n {
        let x: i32 = tokens.next().unwrap().parse().unwrap();
        arr.push(x);
    }

    arr.sort();

    println!("{}", search(n, c, &arr));
    
}

fn search(n: usize, c: usize, arr: &[i32]) -> i32 {
    let mut result = 0;

    let mut left = 1;
    let mut right = arr[n - 1] - arr[0];

    while left <= right {
        let mid = (left + right) / 2;

        if count_routers(&arr, mid) >= c {
            result = mid;
            left = mid + 1;
        } else {
            right = mid - 1;
        }
    }

    result
}

fn count_routers(arr: &[i32], dist: i32) -> usize {
    let mut count = 1;
    let mut last = arr[0];

    for &house in &arr[1..] {
        if house - last >= dist {
            count += 1;
            last = house;
        }
    }

    count
}