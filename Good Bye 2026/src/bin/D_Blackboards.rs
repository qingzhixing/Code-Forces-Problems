use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
#[inline]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
#[inline]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).into_bytes()
}

#[allow(dead_code)]
#[inline]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let m: usize = next(tokens);
    let mut a: Vec<i64> = next_list(tokens, n);
    let mut b: Vec<i64> = next_list(tokens, m);
    a.sort_unstable_by(|x, y| y.cmp(x));
    b.sort_unstable_by(|x, y| y.cmp(x));

    // 初始化前缀和
    let mut presum_a = vec![0; n + 1];
    let mut presum_b = vec![0; m + 1];
    for i in 1..=n {
        presum_a[i] = presum_a[i - 1] + a[i - 1];
    }
    for i in 1..=m {
        presum_b[i] = presum_b[i - 1] + b[i - 1];
    }

    let mut ans = i64::MIN;
    let max_seg = n.min(m);
    for seg in 1..=max_seg {
        // 两侧都选 seg 段
        // 所有非最后数字两倍 + 最后数字的一倍
        ans = ans.max(2 * (presum_a[seg] + presum_b[seg]) - a[seg - 1].min(b[seg - 1]));

        // a 多选一个, 末尾一定是 a
        if seg + 1 <= n {
            ans = ans.max(2 * (presum_a[seg + 1] + presum_b[seg]) - a[seg]);
        }

        // b 多选一个, 末尾一定是 b
        if seg + 1 <= m {
            ans = ans.max(2 * (presum_a[seg] + presum_b[seg + 1]) - b[seg]);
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
