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
    let mut a: Vec<usize> = next_list(tokens, n);
    a.sort_unstable();
    let a = a;

    let reachable = |target_mex: usize| -> bool {
        // 对应值能在 a 数组本身中取到
        let mut original = vec![false; target_mex];
        let mut rest = vec![];
        for &x in &a {
            if (0..target_mex).contains(&x) && !original[x] {
                original[x] = true;
            } else {
                rest.push(x);
            }
        }

        // 从大到小使用 rest 从后往前进行当前值的匹配
        for target in (0..target_mex).rev() {
            // 已匹配
            if original[target] {
                continue;
            }

            // 剩余数中最大值在 rest 末尾
            match rest.pop() {
                Some(rest_max) if rest_max > 2 * target => {}
                _ => return false,
            }
        }
        return true;
    };

    let mut l = 0;
    let mut r = n;
    while l < r {
        let mid = (l + r + 1) >> 1;
        if reachable(mid) {
            l = mid;
        } else {
            r = mid - 1;
        }
    }

    println!("{l}");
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
