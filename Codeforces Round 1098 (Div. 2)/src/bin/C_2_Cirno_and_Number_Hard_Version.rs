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
    let d_none_zero = d.iter().copied().find(|&x| x > 0);

    // 拆分 a 每一位
    let digits: Vec<u128> = a
        .to_string()
        .bytes()
        .map(|ch| (ch - b'0') as u128)
        .collect();
    let len = digits.len();

    // 预处理 pow10 和 全 1 乘法表
    let mut pow10 = vec![1u128; len + 2];
    let mut all_one = vec![0u128; len + 2];
    for i in 1..=len + 1 {
        pow10[i] = pow10[i - 1] * 10;
        all_one[i] = all_one[i - 1] * 10 + 1;
    }

    let mut result = u128::MAX;

    // 长度为 len - 1, 全填 d_max
    if len > 1 {
        let b = all_one[len - 1] * d_max;
        result = result.min(a.abs_diff(b));
    }

    // 长度为 len + 1, 第一位非 0, 剩余全填 d_min
    if let Some(d_none_zero) = d_none_zero {
        let b = d_none_zero * pow10[len] + d_min * all_one[len];
        result = result.min(a.abs_diff(b));
    }

    // 长度为 len, 找最长公共前缀
    let mut common_pref = 0u128;
    let mut all_in_d = true;
    for (i, digit) in digits.into_iter().enumerate() {
        // 后续未考虑的数字
        let rest = len - (i + 1);

        // 尝试填入比当前位更大的最小数字
        if let Some(bigger) = d.iter().find(|&&x| x > digit) {
            let b = (common_pref * 10 + bigger) * pow10[rest] + d_min * all_one[rest];
            result = result.min(a.abs_diff(b));
        }

        // 尝试填入比当前为更小的最大数字
        if let Some(smaller) = d.iter().rev().find(|&&x| x < digit) {
            let b = (common_pref * 10 + smaller) * pow10[rest] + d_max * all_one[rest];
            result = result.min(a.abs_diff(b));
        }

        if d.contains(&digit) {
            // 记录公共前缀
            common_pref = common_pref * 10 + digit;
        } else {
            all_in_d = false;
            break;
        }
    }

    if all_in_d {
        println!("0");
        return;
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
