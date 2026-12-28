use std::collections::BTreeSet;
use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).into_bytes()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let q: usize = next(tokens);
    let mut a: Vec<i64> = next_list(tokens, n);

    let between = |x: i64, u: i64, v: i64| -> bool { u.min(v) <= x && x <= u.max(v) };

    // val, idx
    let mut s = BTreeSet::<(i64, usize)>::new();
    for (i, &x) in a.iter().enumerate() {
        s.insert((x, i));
    }

    for _ in 0..q {
        let op: usize = next(tokens);
        match op {
            1 => {
                let p: usize = next(tokens);
                let p = p - 1;
                let v: i64 = next(tokens);
                s.remove(&(a[p], p));
                a[p] = v;
                s.insert((a[p], p));
            }
            2 => {
                let x: i64 = next(tokens);
                let &(min, min_idx) = s.first().unwrap();
                let &(max, max_idx) = s.last().unwrap();

                if !(min..=max).contains(&x) {
                    println!("-1");
                    continue;
                }

                // 二分搜索
                let mut l = min_idx.min(max_idx);
                let mut r = min_idx.max(max_idx);
                while r > l + 1 {
                    let m = (l + r) >> 1;
                    // 离散介质定理
                    if between(x, a[l], a[m]) {
                        r = m;
                    } else {
                        l = m;
                    }
                }
                println!("{}", l + 1);
            }
            _ => {
                unreachable!();
            }
        }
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
