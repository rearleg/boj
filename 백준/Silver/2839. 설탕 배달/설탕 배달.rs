use std::io::{self, Read};

fn main() {
    let mut dp: Vec<i32> = vec![i32::MAX; 5001];
    dp[3] = 1;
    dp[5] = 1;

    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();

    for i in 6..=n {
        dp[i] = dp[i-3].min(dp[i-5]).saturating_add(1);
    }

    match dp[n] {
        i32::MAX => println!("-1"),
        result => println!("{}", result),
    }

}