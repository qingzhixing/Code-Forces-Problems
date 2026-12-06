use std::collections::BTreeMap;
use std::io::{self, Read};
use std::ops::AddAssign;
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

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<i64> = (0..n).map(|_| next(tokens)).collect();
    // [0, i) 前缀和
    let mut pre_sum = vec![0i64; n + 1];
    for i in 1..=n {
        pre_sum[i] = pre_sum[i - 1] + a[i - 1];
    }

    let sum = pre_sum[n];

    let mut freq = BTreeMap::<i64, usize>::new();
    let mut result = 0usize;
    for i in (1..=n - 2).rev() {
        // 将新的合法 R 加入候选
        let new_r = sum - pre_sum[i + 1];
        freq.entry(new_r).or_insert(0).add_assign(1);

        let l = pre_sum[i];

        // 统计答案
        if l + 1 == 0 {
            if sum + 1 == 0 {
                result += n - 1 - i;
            }
        } else {
            if (sum + 1) % (l + 1) == 0 {
                let r = (sum + 1) / (l + 1) - 1;
                result += freq.get(&r).copied().unwrap_or(0);
            }
        }
    }

    println!("{result}");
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
