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
    let m: usize = next(tokens);
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let u: usize = next(tokens);
        let v: usize = next(tokens);
        adj[u].push(v);
        adj[v].push(u);
    }

    // 二分图染色
    let mut color = vec![None::<usize>; n + 1];
    let mut ans = 0usize;
    for i in 1..=n {
        if color[i].is_some() {
            continue;
        }

        let mut q = VecDeque::new();
        color[i] = Some(0);
        q.push_back(i);

        let mut cnt = [1_usize, 0_usize];
        let mut is_bipartite = true;

        while let Some(current) = q.pop_front() {
            let cur_color = color[current].unwrap();
            for &nxt in &adj[current] {
                match color[nxt] {
                    None => {
                        // 未染色则染色并扩展
                        let nxt_color = cur_color ^ 1;
                        color[nxt] = Some(nxt_color);
                        cnt[nxt_color] += 1;
                        q.push_back(nxt);
                    }
                    // 染色冲突
                    Some(c) if c == cur_color => is_bipartite = false,
                    _ => {}
                }
            }
        }

        if is_bipartite {
            ans += cnt.iter().max().unwrap();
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
