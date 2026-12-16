use std::collections::{HashMap, HashSet};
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

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let mut file_users = HashMap::<String, HashSet<String>>::new();
    for _pid in 0..n {
        let u: String = next(tokens);
        let f: usize = next(tokens);
        for _fid in 0..f {
            let filename: String = next(tokens);
            let users = file_users.entry(filename).or_default();
            users.insert(u.clone());
        }
    }
    let files: Vec<_> = file_users
        .into_iter()
        .filter(|(_, users)| users.len() >= 2)
        .map(|(filename, _)| filename)
        .collect();

    println!("{}", files.len());
    for filename in files {
        println!("{filename}");
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    solution(&mut tokens);
}
