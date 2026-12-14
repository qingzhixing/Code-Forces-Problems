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
    let a: u128 = next(tokens);
    let n: usize = next(tokens);
    let d: Vec<u128> = next_list(tokens, n);

    let d_min = d.first().unwrap();
    let d_max = d.last().unwrap();
    let d_none_zero = d.iter().copied().find(|&x| x > 0);

    let digits: Vec<u128> = a
        .to_string()
        .bytes()
        .map(|ch| (ch - b'0') as u128)
        .collect();
    let len = digits.len();

    // 预处理 pow10 与 all_zero
    // 10 ^ i
    let mut pow10 = vec![1u128; len + 2];
    // i 个 1 的十进制拼接
    let mut all_one = vec![0u128; len + 2];
    for i in 1..=len + 1 {
        pow10[i] = pow10[i - 1] * 10;
        all_one[i] = all_one[i - 1] * 10 + 1;
    }

    let mut ans = u128::MAX;

    // 小于 a 长度的最大值
    if len > 1 {
        ans = ans.min(a.abs_diff(d_max * all_one[len - 1]));
    }

    // 大于 a 长度的最小值
    if let Some(d_none_zero) = d_none_zero {
        ans = ans.min(a.abs_diff(d_none_zero * pow10[len] + d_min * all_one[len]));
    }

    // 等于 a 长度，匹配最长公共前缀
    let mut common_pref = 0u128;
    let mut all_in_d = true;
    for (i, digit) in digits.into_iter().enumerate() {
        // 当前这一位往后还有多少位没填
        let rest = len - (i + 1);

        // 填入前缀比当前前缀小的最大的数字
        if let Some(smaller) = d.iter().rfind(|&&x| x < digit) {
            ans = ans.min(
                a.abs_diff((common_pref * 10 + smaller) * pow10[rest] + d_max * all_one[rest]),
            );
        }

        // 填入比当前前缀大的最小数字
        if let Some(bigger) = d.iter().find(|&&x| x > digit) {
            ans = ans
                .min(a.abs_diff((common_pref * 10 + bigger) * pow10[rest] + d_min * all_one[rest]));
        }

        if d.contains(&digit) {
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
