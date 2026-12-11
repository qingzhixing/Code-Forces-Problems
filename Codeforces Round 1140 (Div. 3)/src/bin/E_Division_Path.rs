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
struct FenwickTree {
    tree: Vec<usize>,
    size: usize,
}

impl FenwickTree {
    // size = max_y + 1
    fn new(size: usize) -> Self {
        FenwickTree {
            tree: vec![0; size + 1], // 树状数组习惯从 1 开始索引
            size,
        }
    }

    // 在位置 i 增加 val (内部 1-indexed)
    fn add(&mut self, mut i: usize, val: usize) {
        while i <= self.size {
            self.tree[i] += val;
            i += i & i.wrapping_neg();
        }
    }

    // 查询前缀和 sum(1..=i) (内部 1-indexed)
    fn query(&self, mut i: usize) -> usize {
        let mut sum = 0;
        while i > 0 {
            sum += self.tree[i];
            i -= i & i.wrapping_neg();
        }
        sum
    }
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    compile_error!("TODO: Wrong Answer.");
    let n: usize = next(tokens);
    let mut points: Vec<(usize, usize)> = (0..n).map(|_| (next(tokens), next(tokens))).collect();

    // 按照 (x, y) 逆序排序
    points.sort_by(|x, y| y.cmp(x));

    // 二维偏序 树状数组统计 xj >= xi, yj >= yi 的 (xj, yj) 数量
    let mut inserted = 0usize;
    let mut ans = 0usize;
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
