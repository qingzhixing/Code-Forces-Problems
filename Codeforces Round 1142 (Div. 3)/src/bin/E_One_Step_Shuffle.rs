use std::io::{self, Read};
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

const INF: u64 = 1e18 as u64;

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<u64> = next_list(tokens, n);

    // f[i]: 下标 i 不交换时，前缀 0..=i 产生的最小值
    let mut f = vec![INF; n];
    // g[i]: 下标 i 与 i - 1 交换时，前缀 0..=i 产生的最小值
    let mut g = vec![INF; n];

    f[0] = 0;
    for i in 1..n {
        f[i] = f[i - 1] + a[i - 1].abs_diff(a[i]);

        if i == 1 {
            g[i] = a[1].abs_diff(a[0]);
        } else {
            f[i] = f[i].min(g[i - 1] + a[i - 2].abs_diff(a[i]));

            let inner = a[i - 1].abs_diff(a[i]);
            g[i] = f[i - 2] + a[i - 2].abs_diff(a[i]) + inner;
            if i >= 3 {
                g[i] = g[i].min(g[i - 2] + a[i - 3].abs_diff(a[i]) + inner);
            }
        }
    }

    println!("{}", f[n - 1].min(g[n - 1]));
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
