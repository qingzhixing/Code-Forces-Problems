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
    let mut posts: Vec<Vec<usize>> = Vec::with_capacity(n);

    let mut visited = [false; 1e6 as usize + 10];

    for _ in 0..n {
        visited.fill(false);
        let l: usize = next(tokens);
        let mut raw: Vec<usize> = (0..l).map(|_| next(tokens)).collect();
        raw.reverse();

        // 单帖子去重
        let mut dedup = vec![];
        for uid in raw {
            if !visited[uid] {
                visited[uid] = true;
                dedup.push(uid);
            }
        }
        posts.push(dedup);
    }

    let mut ans: Vec<usize> = vec![];
    visited.fill(false);

    // 每次动态选出字典序最小的剩余数组，并从其余数组中删去已进入 Q 的元素
    while !posts.is_empty() {
        let (best_idx, _) = posts
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| a.cmp(b))
            .unwrap();

        let best_post = posts.swap_remove(best_idx);
        for uid in best_post {
            visited[uid] = true;
            ans.push(uid);
        }

        for post in posts.iter_mut() {
            post.retain(|&uid| !visited[uid]);
        }
        posts.retain(|post| !post.is_empty());
    }

    for (i, uid) in ans.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{uid}");
    }
    println!();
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
