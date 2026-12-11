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
    let n: usize = next(tokens);
    // bananas, original_idx
    let mut boxes: Vec<(usize, usize)> = (0..n).map(|idx| (next(tokens), idx + 1)).collect();
    boxes.sort_by(|x, y| y.cmp(x));

    let mut prev_pos = 1usize;
    let mut ans = 0usize;
    for (_, idx) in boxes {
        ans += prev_pos.abs_diff(idx);
        prev_pos = idx;
    }

    println!("{ans}");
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
