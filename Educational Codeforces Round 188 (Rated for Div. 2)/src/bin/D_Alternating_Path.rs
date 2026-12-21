use std::collections::VecDeque;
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
    let m: usize = next(tokens);
    let mut adj = vec![vec![]; n + 1];

    for _ in 0..m {
        let u: usize = next(tokens);
        let v: usize = next(tokens);
        adj[u].push(v);
        adj[v].push(u);
    }

    let mut ans = 0usize;

    // 染色法判断奇偶环
    let mut colors = vec![None; n + 1];
    for i in 1..=n {
        // 当前点被访问过
        if colors[i].is_some() {
            continue;
        }
        let mut cnt = [0usize; 2];
        let mut valid = true;
        // current_id
        let mut q = VecDeque::new();
        colors[i] = Some(0usize);
        cnt[0] += 1;
        q.push_back(i);
        while let Some(current) = q.pop_front() {
            let current_color = colors[current].unwrap();
            let nxt_color = current_color ^ 1;
            for &nxt in &adj[current] {
                match colors[nxt] {
                    Some(color) => {
                        if color != nxt_color {
                            valid = false;
                        }
                    }
                    None => {
                        colors[nxt] = Some(nxt_color);
                        cnt[nxt_color] += 1;
                        q.push_back(nxt);
                    }
                }
            }
        }
        if valid {
            ans += cnt[0].max(cnt[1]);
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
