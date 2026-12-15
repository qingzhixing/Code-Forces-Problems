use std::collections::BTreeMap;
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

fn prime_factors(mut x: usize) -> Vec<(usize, usize)> {
    if x <= 1 {
        return vec![];
    }

    let mut factors = vec![];
    let mut factor = 2usize;
    while factor <= x / factor {
        if x % factor == 0 {
            let mut cnt = 0usize;
            while x % factor == 0 {
                cnt += 1;
                x /= factor;
            }
            factors.push((factor, cnt));
        }
        factor += 1;
    }
    if x > 1 {
        factors.push((x, 1));
    }
    factors
}

fn quick_power(mut base: usize, mut power: usize) -> usize {
    let mut ans = 1usize;
    while power > 0 {
        if power & 1 == 1 {
            ans *= base;
        }
        base *= base;
        power >>= 1;
    }
    ans
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let a: usize = next(tokens);
    let b: usize = next(tokens);

    if a == b {
        println!("-1");
        return;
    }

    let a_facs = prime_factors(a);
    let b_facs = prime_factors(b);

    // 合并 prime freqs
    let mut all: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for &(prime, freq) in &a_facs {
        all.entry(prime).or_default().0 = freq;
    }
    for &(prime, freq) in &b_facs {
        all.entry(prime).or_default().1 = freq;
    }

    let mut ans = usize::MAX;
    for (&prime, &(freq_a, freq_b)) in &all {
        if freq_a != freq_b {
            ans = ans.min(quick_power(prime, freq_a.min(freq_b) + 1));
        }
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
