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
    let a: usize = next(tokens);
    let d: usize = next(tokens);
    let l: usize = next(tokens);
    let r: usize = next(tokens);
    let k: usize = next(tokens);

    let mut nxt = a;
    let mut last = 0usize;
    for _ in 0..k {
        if (l..=r).contains(&nxt) {
            nxt = r + 1;
        }
        last = nxt;
        nxt += d;
    }
    println!("{last}");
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
