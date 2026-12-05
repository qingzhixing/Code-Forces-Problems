use std::io::{self, Read};
use std::println;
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
    let x: usize = next(tokens);
    let y: usize = next(tokens);
    let delta = x.abs_diff(y);

    let result = if delta == 0 {
        1
    } else {
        let mut count = 0usize;
        let mut factor = 1usize;
        while factor <= delta / factor {
            if delta % factor == 0 {
                count += 1;
                if factor * factor != delta {
                    count += 1;
                }
            }
            factor += 1;
        }
        count
    };

    println!("{result}");
    println!("{}{}", "1 ".repeat(x), "-1 ".repeat(y));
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
