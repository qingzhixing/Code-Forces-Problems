use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).into_bytes()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: u64 = next(tokens);
    let m: u64 = next(tokens);
    let l1: u64 = next(tokens);
    let _r1: u64 = next(tokens);
    let l2: u64 = next(tokens);
    let _r2: u64 = next(tokens);

    if n <= l1 {
        println!("Cat");
        return;
    }

    if l1 < l2 {
        println!("Fish");
        return;
    }

    if l1 > l2 {
        println!("Cat");
        return;
    }

    if n - l1 > m {
        println!("Fish");
    } else {
        println!("Cat");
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
