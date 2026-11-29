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
    let n: usize = next(tokens);
    let k: usize = next(tokens);
    let s = next_str(tokens);

    if k == 0 {
        println!("{}", "0".repeat(n));
        return;
    }

    // 前缀左括号数量
    let prev_left: Vec<_> = s
        .iter()
        .scan(0usize, |prev, &ch| {
            if ch == '(' {
                *prev += 1;
            }
            Some(*prev)
        })
        .collect();

    // 后缀右括号数量
    let suff_right: Vec<_> = s
        .iter()
        .rev()
        .scan(0usize, |prev, &ch| {
            if ch == ')' {
                *prev += 1;
            }
            Some(*prev)
        })
        .collect::<Vec<usize>>()
        .into_iter()
        .rev()
        .collect::<Vec<usize>>();

    // 删除最左侧 left_cnt 个 '(' 和 最右侧 right_cnt 个 ')' 剩下的字符串的代价
    let cost = |left_cnt: usize, right_cnt: usize| -> usize {
        // 区间左闭右开
        let start = prev_left.partition_point(|&cnt| cnt <= left_cnt);
        let end = suff_right.partition_point(|&cnt| cnt > right_cnt);

        // 全删完了
        if start >= end {
            return 0;
        }

        let mut left_cnt = 0usize;
        let mut result = 0usize;
        for &ch in &s[start..end] {
            if ch == '(' {
                left_cnt += 1;
            } else {
                if left_cnt > 0 {
                    left_cnt -= 1;
                    result += 2;
                }
            }
        }
        result
    };

    let mut min_cost = 1e9 as usize;
    let mut best_left_cnt = 0usize;

    for left_cnt in 0..=k {
        let right_cnt = k - left_cnt;
        let current_cost = cost(left_cnt, right_cnt);
        if current_cost <= min_cost {
            min_cost = current_cost;
            best_left_cnt = left_cnt;
            // 剪枝
            if min_cost == 0 {
                break;
            }
        }
    }

    let mut result = vec!['0'; n];

    let mut remain_left = best_left_cnt;
    for i in 0..n {
        if remain_left == 0 {
            break;
        }
        if s[i] == '(' {
            result[i] = '1';
            remain_left -= 1;
        }
    }

    let mut remain_right = k - best_left_cnt;
    for i in (0..n).rev() {
        if remain_right == 0 {
            break;
        }
        if s[i] == ')' {
            result[i] = '1';
            remain_right -= 1;
        }
    }

    println!("{}", result.into_iter().collect::<String>());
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
