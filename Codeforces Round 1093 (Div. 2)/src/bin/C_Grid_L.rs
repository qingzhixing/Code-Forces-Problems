use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let p: usize = next(tokens);
    let q: usize = next(tokens);

    let s = 2 * p + 4 * q + 1;
    let mut ans = None;
    let mut a = 3usize;
    while a <= s / a {
        if s % a == 0 {
            let b = s / a;
            let n = (a - 1) / 2;
            let m = (b - 1) / 2;
            if m - n <= p {
                ans = Some((n, m));
                break;
            }
        }
        a += 2
    }

    match ans {
        Some((n, m)) => println!("{} {}", n, m),
        None => println!("-1"),
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let t: usize = next(&mut tokens);
    for _ in 0..t {
        solution(&mut tokens);
    }
}
