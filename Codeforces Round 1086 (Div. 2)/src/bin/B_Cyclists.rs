use std::collections::VecDeque;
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
    let n: usize = next(tokens);
    let k: usize = next(tokens);
    let p: usize = next(tokens);
    let mut m: usize = next(tokens);
    let a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();

    let mut q: VecDeque<(bool, usize)> = (0..n)
        .map(|i| {
            if i == p - 1 {
                (false, a[i])
            } else {
                (true, a[i])
            }
        })
        .collect();

    let mut ans = 0usize;
    while m > 0 {
        // 找前 k 个元素中最小的那个下标
        let min_idx = q
            .iter()
            .take(k)
            .enumerate()
            .min_by_key(|&(_, x)| x)
            .unwrap()
            .0;
        if m < q[min_idx].1 {
            break;
        }

        // 当前致胜牌
        m -= q[min_idx].1;
        if !q[min_idx].0 {
            ans += 1;
        }

        let x = q.remove(min_idx).unwrap();
        q.push_back(x);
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
