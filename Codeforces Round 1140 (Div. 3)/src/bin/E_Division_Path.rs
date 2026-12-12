use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};
use std::{println, vec};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

// 维护前序最大值的树状数组
struct MaxFenwick {
    n: usize,
    tree: Vec<usize>,
}

impl MaxFenwick {
    fn new(n: usize) -> Self {
        Self {
            n,
            tree: vec![0; n + 1],
        }
    }

    fn update(&mut self, mut idx: usize, val: usize) {
        while idx <= self.n {
            self.tree[idx] = self.tree[idx].max(val);
            idx += idx & idx.wrapping_neg();
        }
    }

    fn query(&self, mut idx: usize) -> usize {
        let mut res = 0;
        while idx > 0 {
            res = res.max(self.tree[idx]);
            idx &= idx - 1;
        }
        res
    }
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let mut points: Vec<(usize, usize)> = (0..n).map(|_| (next(tokens), next(tokens))).collect();

    let max_y = points.iter().map(|&(_, y)| y).max().unwrap();

    // 双关键字排序
    points.sort_unstable();

    // 维护二维前缀最大权单调链
    let mut max_fenwick = MaxFenwick::new(max_y);
    let mut ans = 0usize;
    for (_, y) in points {
        // 查所有满足 xj <= xi 且 yj <= yi 的最大 dp[j]，并 + 1
        let max_pre_dp = max_fenwick.query(y) + 1;
        // 把当前点的 dp[i] 存入纵坐标 y 的位置
        max_fenwick.update(y, max_pre_dp);
        ans = ans.max(max_pre_dp);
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
