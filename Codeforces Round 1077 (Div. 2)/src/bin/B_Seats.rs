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

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let s = next_str(tokens);
    let mut ans = 0usize;
    // 连续未锁定 0 的个数
    let mut cnt = 0usize;
    for (i, &ch) in s.iter().enumerate() {
        if ch == b'1' {
            // 结算
            ans += cnt.div_ceil(3);
            cnt = 0;
            ans += 1;
            continue;
        }

        // 判断当前位是否被锁定
        let left_ok = i == 0 || s[i - 1] != b'1';
        let right_ok = i == n - 1 || s[i + 1] != b'1';
        if left_ok && right_ok {
            cnt += 1;
        } else {
            // 结算
            ans += cnt.div_ceil(3);
            cnt = 0;
        }
    }
    // last
    ans += cnt.div_ceil(3);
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
