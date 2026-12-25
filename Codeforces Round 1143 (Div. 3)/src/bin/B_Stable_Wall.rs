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
    let _m: usize = next(tokens);
    let mut lines: Vec<u128> = (0..n)
        .map(|_| {
            next_str(tokens)
                .into_iter()
                .enumerate()
                .fold(0, |prev, (i, ch)| {
                    prev | (if ch == b'#' { 1 } else { 0 }) << (i + 1)
                })
        })
        .collect();

    lines.sort_unstable();
    if lines.windows(2).all(|w| w[0] | w[1] == w[1]) {
        println!("YES");
    } else {
        println!("NO");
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
