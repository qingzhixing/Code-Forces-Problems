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

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let p: usize = next(tokens);
    let q: usize = next(tokens);
    let s = 4 * q + 2 * p + 1;
    // 枚举奇数因子
    let mut factor = 3usize;
    while factor <= s / factor {
        if s % factor == 0 {
            let n = (factor - 1) / 2;
            let m = (s / factor - 1) / 2;
            if p >= m - n {
                println!("{n} {m}");
                return;
            }
        }
        factor += 2;
    }
    println!("-1");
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
