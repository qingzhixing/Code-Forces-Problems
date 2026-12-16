use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

/// 求最大公约数
fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

/// (prime, freq)
fn prime_factors(mut x: u64) -> Vec<(u64, u64)> {
    let mut factors = vec![];
    let mut p = 2;
    while p * p <= x {
        if x % p == 0 {
            let mut cnt = 0;
            while x % p == 0 {
                cnt += 1;
                x /= p;
            }
            factors.push((p, cnt));
        }
        p += 1;
    }
    if x > 1 {
        factors.push((x, 1));
    }
    factors
}

fn quick_power(mut base: u64, mut power: u64) -> u64 {
    let mut ans: u64 = 1;
    while power > 0 {
        if power & 1 == 1 {
            ans *= base;
        }
        power >>= 1;
        base *= base;
    }
    ans
}

/// 计算质因子 p 在 x 中出现了多少次
fn prime_freq(mut x: u64, p: u64) -> u64 {
    let mut cnt = 0;
    while x % p == 0 {
        x /= p;
        cnt += 1;
    }
    cnt
}

/// 找出能构造出的最小合法 c, x 用来筛对应质因子
fn calc(x: u64, d: u64) -> u64 {
    let mut best = u64::MAX;
    // best = min {p ^ (min_freq + 1)}
    for (p, _) in prime_factors(x) {
        let min_freq = prime_freq(d, p); // min(a_freq, b_freq)
        let cand = quick_power(p, min_freq + 1); // 构造 p ^ (min_freq + 1)
        best = best.min(cand);
    }
    best
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let a: u64 = next(tokens);
    let b: u64 = next(tokens);

    if a == b {
        println!("-1");
        return;
    }

    let d = gcd(a, b);
    // 所有在 a, b 中次数不同的质因子，必然出现在 a/d 或 b/d 中
    let ans = calc(a / d, d).min(calc(b / d, d));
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
