use std::collections::BTreeSet;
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
    compile_error!("TODO: Wrong Answer.");
    let n: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);
    let mut k = usize::MAX;
    let mut visited = BTreeSet::new();
    for x in a {
        if let Some(&prev) = visited.range((x + 1)..).next() {
            k = k.min(prev - x);
        }
        visited.insert(x);
    }

    println!("{}", if k == usize::MAX { -1 } else { k as i64 });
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
