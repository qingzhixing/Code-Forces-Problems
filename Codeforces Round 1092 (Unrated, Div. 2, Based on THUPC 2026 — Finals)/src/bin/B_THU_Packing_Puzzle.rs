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
    let mut ct: usize = next(tokens);
    let mut ch: usize = next(tokens);
    let mut cu: usize = next(tokens);

    let mut n = 0usize;
    let tu = ct.min(cu);

    n += tu * 4;

    ct -= tu;
    cu -= tu;

    let th = ct.min(ch * 2);

    n += ch * 3 + th * 2;
    ct -= th;
    ch = 0;

    if ct > 0 {
        n += 2 * ct + 1;
    }

    n += (ch + cu) * 3;

    println!("{n}");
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
