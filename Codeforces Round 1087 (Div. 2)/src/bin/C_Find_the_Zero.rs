use std::collections::VecDeque;
use std::io::{self, Write};
use std::ops::ControlFlow;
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
fn next_str(token: &mut VecDeque<String>) -> Vec<u8> {
    next_resp::<String>(token).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(token: &mut VecDeque<String>, n: usize) -> Vec<T> {
    (0..n).map(|_| next_resp(token)).collect()
}

fn solution(token: &mut VecDeque<String>) -> ControlFlow<()> {
    let n: usize = next_resp(token);

    let respond = |a: usize| -> ControlFlow<()> {
        println!("! {a}");
        io::stdout().flush().unwrap();
        ControlFlow::Break(())
    };

    let mut query = |a: usize, b: usize| -> ControlFlow<()> {
        println!("? {a} {b}");
        io::stdout().flush().unwrap();
        let ret: usize = next_resp(token);
        let ok = ret == 1;
        if ok {
            respond(a)
        } else {
            ControlFlow::Continue(())
        }
    };

    for i in 3..=n {
        query(i * 2 - 1, i * 2)?;
    }

    query(1, 2)?;
    query(2, 3)?;
    query(1, 3)?;
    respond(4)
}

fn main() {
    let mut token = VecDeque::new();

    let t: usize = next_resp(&mut token);
    for _ in 0..t {
        let _ = solution(&mut token);
    }
}
