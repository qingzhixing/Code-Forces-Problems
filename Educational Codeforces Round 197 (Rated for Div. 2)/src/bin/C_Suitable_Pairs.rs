use std::collections::HashMap;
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

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);

    // left_bound[r] = 最小的 l，使得 a[l..=r] 无重复元素
    let mut left_bound = vec![0usize; n];
    let mut last_pos = HashMap::<usize, usize>::new();
    let mut current_bound = 0usize;

    for (r, &x) in a.iter().enumerate() {
        // 将左端点至少移动到 x 上一次出现的位置右边
        if let Some(&prev) = last_pos.get(&x) {
            current_bound = current_bound.max(prev + 1);
        }
        left_bound[r] = current_bound;
        last_pos.insert(x, r);
    }

    // a[l..r] 是否无重复元素
    let is_unique = |l: usize, r: usize| -> bool {
        if l >= r {
            true // 空区间默认合法
        } else {
            l >= left_bound[r - 1]
        }
    };

    // 维护每个数字出现的位置
    let mut value_positions = HashMap::<usize, Vec<usize>>::with_capacity(n);
    for (i, &x) in a.iter().enumerate() {
        value_positions.entry(x).or_default().push(i);
    }

    // 统计答案
    let mut ans = 0usize;
    for positions in value_positions.values() {
        // 同一区间内部: (p_k, p_{k+1})
        for w in positions.windows(2) {
            if is_unique(w[0] + 1, w[1]) {
                ans += 1;
            }
        }
        // 相邻两区间: (p_k, p_{k+2})
        for w in positions.windows(3) {
            if is_unique(w[0] + 1, w[2]) {
                ans += 1;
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
