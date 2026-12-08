use std::collections::VecDeque;
use std::io::{self, Write};
use std::process::exit;
use std::str::FromStr;

#[allow(dead_code)]
fn next<T: FromStr>(input: &mut VecDeque<String>) -> T {
    while input.is_empty() {
        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap() == 0 {
            std::process::exit(0);
        }
        for token in line.split_ascii_whitespace() {
            input.push_back(token.to_string());
        }
    }
    input.pop_front().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_resp<T: FromStr>(input: &mut VecDeque<String>) -> T {
    let token: String = next(input);
    if token == "-1" {
        std::process::exit(0);
    }
    token.parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(input: &mut VecDeque<String>) -> Vec<char> {
    next::<String>(input).chars().collect()
}

fn solution(input: &mut VecDeque<String>) {
    let n: usize = next_resp(input);

    let mut query = |a: usize, b: usize| -> usize {
        println!("? {a} {b}");
        io::stdout().flush().unwrap();
        next_resp(input)
    };

    let respond = |result: usize| {
        println!("! {result}");
        io::stdout().flush().unwrap();
    };

    // 先配位后 2n - 4 个数
    for i in 0..n - 2 {
        if query(5 + i * 2, 5 + i * 2 + 1) == 1 {
            respond(5 + i * 2);
            return;
        }
    }

    // 判断前 4 个数
    if query(1, 2) == 1 {
        respond(1);
        return;
    }
    if query(2, 3) == 1 {
        respond(2);
        return;
    }
    if query(1, 3) == 1 {
        respond(1);
        return;
    }
    respond(4);
}

fn main() {
    let mut input = VecDeque::new();

    let t: usize = next(&mut input);
    for _ in 0..t {
        solution(&mut input);
    }
}
