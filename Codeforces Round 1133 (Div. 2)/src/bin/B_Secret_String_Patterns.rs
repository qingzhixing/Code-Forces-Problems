use std::collections::VecDeque;
use std::io::{self, Write};
use std::str::FromStr;

#[allow(dead_code)]
fn next<T: FromStr>(token: &mut VecDeque<String>) -> T {
    while token.is_empty() {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 {
            std::process::exit(0);
        }
        for item in line.split_ascii_whitespace() {
            token.push_back(item.to_string());
        }
    }
    token.pop_front().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_resp<T: FromStr>(token: &mut VecDeque<String>) -> T {
    let token: String = next(token);
    if token == "-1" {
        std::process::exit(0);
    }
    token.parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(token: &mut VecDeque<String>) -> Vec<char> {
    next::<String>(token).chars().collect()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(token: &mut VecDeque<String>, n: usize) -> Vec<T> {
    (0..n).map(|_| next(token)).collect()
}

fn query(l: usize, r: usize, token: &mut VecDeque<String>) -> usize {
    println!("? {l} {r}");
    io::stdout().flush().unwrap();
    next(token)
}

fn respond(t: bool) {
    println!("! {}", if t { "YES" } else { "NO" });
    io::stdout().flush().unwrap();
}

fn solution(token: &mut VecDeque<String>) {
    let n: usize = next(token);
    let ans1 = query(1, n, token);
    if ans1 == 0 || ans1 == n {
        respond(false);
        return;
    }
    let ans2 = query(1, ans1, token);
    if ans2 == ans1 {
        respond(false);
    } else {
        respond(true);
    }
}

fn main() {
    let mut token = VecDeque::new();

    let t: usize = next(&mut token);
    for _ in 0..t {
        solution(&mut token);
    }
}
