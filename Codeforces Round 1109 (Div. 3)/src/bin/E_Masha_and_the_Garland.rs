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
    let q: usize = next(tokens);
    let s = next_str(tokens);

    // 1 - indexed 前 1 ~ i - 1 中, s[j] == s[j + 1] 个数
    let mut prefix_equal = vec![0usize; n + 1];
    for i in 1..n {
        prefix_equal[i] = prefix_equal[i - 1] + (s[i - 1] == s[i]) as usize;
    }
    prefix_equal[n] = prefix_equal[n - 1];

    for _ in 0..q {
        let l: usize = next(tokens);
        let r: usize = next(tokens);
        let k: usize = next(tokens);

        let bad = prefix_equal[r - 1] - prefix_equal[l - 1];
        if k >= bad.div_ceil(2) {
            println!("YES");
        } else {
            println!("NO");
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
