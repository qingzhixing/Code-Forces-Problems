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
    let n: usize = next(tokens);
    if n % 2 == 0 {
        for i in 1..=n / 2 {
            let a = i * 2 - 1;
            let b = i * 2;
            let pair = [b, a, a, b, a, b, b, a];
            for x in pair {
                print!("{x} ");
            }
        }
        println!();
    } else {
        print!("1 1 2 1 2 3 1 3 2 2 3 3 ");
        for i in 1..=(n - 3) / 2 {
            let a = i * 2 - 1 + 3;
            let b = i * 2 + 3;
            let pair = [b, a, a, b, a, b, b, a];
            for x in pair {
                print!("{x} ");
            }
        }
        println!();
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
