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
    let mut a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();
    a.sort_unstable();

    // 返回当前 target mex 是否可达
    let achievable = |target: usize| -> bool {
        // 标记当前数字在 a 中是否本来就有
        let mut original = vec![false; target];
        // ai 优先填入 original, 剩余的进入 rest
        let mut rest = vec![];

        for &x in &a {
            if x < target && !original[x] {
                original[x] = true;
            } else {
                rest.push(x);
            }
        }

        // 判断 0..target 每个数字是否可达
        for i in (0..target).rev() {
            if original[i] {
                continue;
            }
            match rest.pop() {
                Some(max) if max > 2 * i => {}
                _ => return false,
            }
        }
        true
    };

    let (mut l, mut r) = (0usize, n);
    while l < r {
        let mid = (l + r + 1) >> 1;
        if achievable(mid) {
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
