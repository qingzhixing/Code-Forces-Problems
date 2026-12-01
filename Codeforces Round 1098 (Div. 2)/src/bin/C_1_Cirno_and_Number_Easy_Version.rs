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
    let a: u128 = next(tokens);
    let n: usize = next(tokens);
    let d: Vec<u128> = (0..n).map(|_| next(tokens)).collect();

    let d_min = d[0];
    let d_max = d[n - 1];

    let d_nz = d.iter().copied().find(|&x| x > 0);

    // 拆出 a 的每一位（从高位到低位）
    let digits: Vec<u128> = a.to_string().bytes().map(|b| (b - b'0') as u128).collect();
    let len = digits.len();

    // 预处理 pow10[k] = 10^k，ones[k] = k 个 1（即 11...1）
    let mut pow10 = vec![1u128; len + 2];
    let mut ones = vec![0u128; len + 2];
    for i in 1..=len + 1 {
        pow10[i] = pow10[i - 1] * 10;
        ones[i] = ones[i - 1] * 10 + 1;
    }

    let mut result = u128::MAX;

    // 1. 长度 L - 1：全填 d_max
    if len > 1 {
        // candidate
        let cand = ones[len - 1] * d_max;
        result = result.min(a.abs_diff(cand));
    }

    // 2. 长度 L + 1：首位 d_nz，后面 L 位全填 d_min
    if let Some(d_nz) = d_nz {
        // candidate
        let cand = d_nz * pow10[len] + ones[len] * d_min;
        result = result.min(a.abs_diff(cand));
    }

    // 3. 长度 L：枚举最长公共前缀长度 i
    // 公共前缀
    let mut prefix = 0u128;
    let mut all_in_d = true;
    for (i, &cur) in digits.iter().enumerate() {
        let rest = len - 1 - i;

        // 找大于 cur 的最小数字 -> 后面全填 d_min
        if let Some(&y) = d.iter().find(|&&x| x > cur) {
            // candidate
            let cand = (prefix * 10 + y) * pow10[rest] + ones[rest] * d_min;
            result = result.min(a.abs_diff(cand));
        }

        // 找小于 cur 的最大数字 -> 后面全填 d_max
        if let Some(&y) = d.iter().rev().find(|&&x| x < cur) {
            // candidate
            let cand = (prefix * 10 + y) * pow10[rest] + ones[rest] * d_max;
            result = result.min(a.abs_diff(cand));
        }

        if d.contains(&cur) {
            // 记录公共前缀
            prefix = prefix * 10 + cur;
        } else {
            all_in_d = false;
            break;
        }
    }

    if all_in_d {
        result = 0;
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
