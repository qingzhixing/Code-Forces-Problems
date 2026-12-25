use std::collections::VecDeque;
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
    let a: Vec<u64> = next_list(tokens, n);

    // 判断有解性
    if a.windows(2).any(|w| w[0].abs_diff(w[1]) > 1) {
        println!("-1");
        return;
    }

    // 获取 a 的最小值下标顺序
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_unstable_by_key(|&i| a[i]);

    let mut q = VecDeque::new();
    let mut visited = vec![false; n];
    let mut ans = 0usize;

    for idx in order {
        if visited[idx] {
            continue;
        }

        // 当前点一定是当前未访问的最小值点

        ans += 1;
        visited[idx] = true;
        q.push_back(idx);

        while let Some(cur) = q.pop_front() {
            let cur_val = a[cur];
            for nxt in cur.saturating_sub(1)..=(cur + 1).min(n - 1) {
                if !visited[nxt] && a[nxt] == cur_val + 1 {
                    visited[nxt] = true;
                    q.push_back(nxt);
                }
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
