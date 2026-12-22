use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let s: usize = next(tokens);
    if n * (n + 1) > 2 * s {
        println!("-1");
        return;
    }
    let diff = s - n * (n + 1) / 2;
    let global_delta = diff / n;
    let rest = diff % n;
    for i in 1..=n {
        let num = i + global_delta + (if i + rest > n { 1 } else { 0 });
        print!("{num} ");
    }
    println!();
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
