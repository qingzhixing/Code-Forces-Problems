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
    let a: Vec<i64> = (0..n).map(|_| next(tokens)).collect();

    // [0, i) 前缀和
    let pref_abs_sum: Vec<_> = a
        .iter()
        .scan(0, |acc, &x| {
            *acc += x.abs();
            Some(*acc)
        })
        .collect();

    // [i, n - 1] 后缀和
    let suff_sum: Vec<_> = a
        .iter()
        .rev()
        .scan(0, |acc, &x| {
            *acc += x;
            Some(*acc)
        })
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();

    // 枚举当前翻转点计算最大答案
    let mut max_sum: i64 = a.iter().sum();
    let mut flip_point = None;
    for i in 0..n {
        if a[i] < 0 {
            continue;
        }
        let pref_sum = if i == 0 { 0 } else { pref_abs_sum[i - 1] };
        let suff_sum = if i == n - 1 { 0 } else { suff_sum[i + 1] };
        let sum = pref_sum - a[i] + suff_sum;
        if sum > max_sum {
            max_sum = sum;
            flip_point = Some(i);
        }
    }

    // 构造答案
    if let Some(flip_point) = flip_point {
        let mut result = vec![];
        let mut flip = false;
        for i in (0..flip_point).rev() {
            if (a[i] > 0) == (!flip) {
                result.push(i + 1);
                flip = !flip;
            }
        }
        result.push(flip_point + 1);
        println!("{}", result.len());
        for item in result {
            print!("{item} ");
        }
        println!("");
    } else {
        println!("0");
        println!("");
    }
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
