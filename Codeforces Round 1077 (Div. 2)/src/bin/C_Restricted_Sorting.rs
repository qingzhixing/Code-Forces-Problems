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
    let a: Vec<usize> = next_list(tokens, n);

    // 已经是非降序
    if a.windows(2).all(|w| w[0] <= w[1]) {
        println!("-1");
        return;
    }

    let mut b = a.clone();
    b.sort_unstable();

    let min = a.iter().copied().min().unwrap();
    let max = a.iter().copied().max().unwrap();
    let mut k = usize::MAX;

    for i in 0..n {
        if a[i] != b[i] {
            k = k.min(max.abs_diff(a[i]).max(min.abs_diff(a[i])));
        }
    }

    println!("{k}");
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
