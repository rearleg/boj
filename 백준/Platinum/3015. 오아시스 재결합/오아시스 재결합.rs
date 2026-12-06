use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let n: usize = tokens.next().unwrap().parse().unwrap();
    let mut result: i64 = 0;

    let mut stack: Vec<(i32, i64)> = Vec::new();

    for _ in 0..n {
        let h: i32 = tokens.next().unwrap().parse().unwrap();
        let mut count = 1;

        while let Some(&(top, cnt)) = stack.last() {
            if top < h {
                result += cnt;
                stack.pop();
            } else if top == h {
                result += cnt;
                count += cnt;
                stack.pop();
            } else {
                result += 1;
                break;
            }
        }

        stack.push((h, count));
        
    }

    println!("{}", result);
}