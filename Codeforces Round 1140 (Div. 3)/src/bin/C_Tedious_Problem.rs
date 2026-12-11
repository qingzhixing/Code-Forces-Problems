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
    let x: usize = next(tokens);
    let mut a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();

    let mut ans = "-".to_string();
    for i in 1..n {
        let mut op_val = [('-', a[i]), ('+', a[i] + x), ('*', a[i] * x)];
        op_val.sort_by_key(|&(_, val)| val);
        let mut current_op = None;
        for (op, val) in op_val {
            if val >= a[i - 1] {
                a[i] = val;
                current_op = Some(op);
                break;
            }
        }
        match current_op {
            Some(op) => ans.push(op),
            None => {
                println!("-1");
                return;
            }
        }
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
