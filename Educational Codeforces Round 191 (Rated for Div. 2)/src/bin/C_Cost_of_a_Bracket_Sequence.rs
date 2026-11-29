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
    let k: usize = next(tokens);
    let s = next_str(tokens);

    // 分割点为 i 时
    // [0,i) 的 '(' 个数
    let mut pref_left = 0usize;
    // [i,n) 的 ')' 个数
    let mut suff_right = s.iter().filter(|&&ch| ch == ')').count();

    let mut min_pairs = pref_left + suff_right;
    let mut best_separate = 0usize;

    // 当前分割点为 i + 1, 1 - indexed
    for (i, &ch) in s.iter().enumerate() {
        if ch == '(' {
            pref_left += 1;
        } else {
            suff_right -= 1;
        }

        if pref_left + suff_right < min_pairs {
            min_pairs = pref_left + suff_right;
            best_separate = i + 1;
        }
    }

    let mut result = vec![b'0'; n];
    let mut rest: usize = k;
    // 删除左括号
    for i in 0..best_separate {
        if rest == 0 {
            break;
        }
        if s[i] == '(' {
            result[i] = b'1';
            rest -= 1;
        }
    }

    // 删除右括号
    for i in best_separate..n {
        if rest == 0 {
            break;
        }
        if s[i] == ')' {
            result[i] = b'1';
            rest -= 1;
        }
    }

    println!("{}", str::from_utf8(&result).unwrap());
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
