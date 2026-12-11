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
    let _n: usize = next(tokens);
    let s = next_str(tokens);

    let mut prev = None;
    // 当前连续 LR / UD 长度
    let mut cnt = 0usize;
    let mut ans = 0usize;

    for op in s {
        if prev == None {
            prev = Some(op);
            cnt += 1;
            continue;
        }
        let prev_val = prev.unwrap();
        prev = Some(op);
        let prev_horizon = "LR".contains(prev_val);
        let current_horizon = "LR".contains(op);

        // 切换
        if prev_horizon != current_horizon {
            cnt = 1;
            continue;
        }
        if op != prev_val {
            // 结算前置所有点
            ans += cnt;
        }
        cnt += 1;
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
