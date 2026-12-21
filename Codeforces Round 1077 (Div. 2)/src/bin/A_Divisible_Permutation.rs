use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(token: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(token).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let mut ans = vec![];
    let mut visited = vec![false; n + 1];
    ans.push(1usize);
    let mut prev = 1usize;
    visited[prev] = true;
    for i in (1..n).rev() {
        if prev > i && !visited[prev - i] {
            prev -= i;
            visited[prev] = true;
            ans.push(prev);
            continue;
        }
        if prev + i <= n && !visited[prev + i] {
            prev += i;
            visited[prev] = true;
            ans.push(prev);
            continue;
        }
    }
    ans.reverse();
    println!(
        "{}",
        ans.into_iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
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
