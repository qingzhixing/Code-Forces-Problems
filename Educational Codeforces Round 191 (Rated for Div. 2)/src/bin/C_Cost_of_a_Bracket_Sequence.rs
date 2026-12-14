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
    let mut min_pairs = pref_open + suff_close;

    // 分割点在 s[best_cut - 1] 和 s[best_cut] 之间
    let mut best_cut = 0;
    for (i, &ch) in s.iter().enumerate() {
        // 当前分割点在 s[i] 和 s[i + 1] 之间
        let current_cut = i + 1;
        if ch == '(' {
            pref_open += 1;
        } else {
            suff_close -= 1;
        }
        if pref_open + suff_close < min_pairs {
            min_pairs = pref_open + suff_close;
            best_cut = current_cut;
        }
    }

    // 构造答案
    let mut ans = vec!['0'; n];
    let mut remain = k;

    // 删除分割点左侧的左括号
    for i in 0..best_cut {
        if remain == 0 {
            break;
        }
        if s[i] == '(' {
            ans[i] = '1';
            remain -= 1;
        }
    }

    // 删除分割点右侧的右括号
    for i in best_cut..n {
        if remain == 0 {
            break;
        }
        if s[i] == ')' {
            ans[i] = '1';
            remain -= 1;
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
