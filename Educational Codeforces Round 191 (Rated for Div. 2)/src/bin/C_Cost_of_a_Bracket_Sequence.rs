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

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let k: usize = next(tokens);
    let s = next_str(tokens);

    let mut pref_open = 0usize;
    let mut suff_close = s.iter().filter(|&&ch| ch == ')').count();
    let mut min_pair = pref_open + suff_close;
    // best_cut = i 表示 分段点在 i - 1和 i 之间
    let mut best_cut = 0usize;
    for (i, &ch) in s.iter().enumerate() {
        if ch == '(' {
            pref_open += 1;
        } else {
            suff_close -= 1;
        }
        if pref_open + suff_close < min_pair {
            min_pair = pref_open + suff_close;
            best_cut = i + 1;
        }
    }

    let mut ans = vec!['0'; n];
    let mut rest = k;
    for i in 0..best_cut {
        if rest > 0 {
            if s[i] == '(' {
                ans[i] = '1';
                rest -= 1;
            }
        } else {
            break;
        }
    }
    for i in best_cut..n {
        if rest > 0 {
            if s[i] == ')' {
                ans[i] = '1';
                rest -= 1;
            }
        } else {
            break;
        }
    }

    println!("{}", ans.into_iter().collect::<String>());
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
