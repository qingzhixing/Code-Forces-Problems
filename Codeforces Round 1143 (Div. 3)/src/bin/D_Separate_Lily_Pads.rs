use std::collections::BTreeMap;
use std::io::{self, Read};
use std::ops::AddAssign;
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

#[inline]
fn low_bit(x: u64) -> u64 {
    x & x.wrapping_neg()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<u64> = next_list(tokens, n);
    let mut freqs: BTreeMap<u64, u64> = BTreeMap::new();
    for x in a {
        freqs.entry(x).or_default().add_assign(1);
    }
    let mut ans: u64 = 0;
    while let Some((x, freq)) = freqs.pop_first() {
        // 已经满足条件
        if freq <= 1 {
            continue;
        }

        // 最后一项
        if freqs.is_empty() {
            ans += freq * (freq - 1) / 2;
            break;
        }

        // 留一个
        ans += freq - 1;
        let next = x + low_bit(x);
        freqs.entry(next).or_insert(0).add_assign(freq - 1);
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
