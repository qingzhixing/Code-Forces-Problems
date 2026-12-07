use std::collections::BTreeMap;
use std::io::{self, Read};
use std::ops::AddAssign;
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
    let a: Vec<i64> = (0..n).map(|_| next(tokens)).collect();
    let b: Vec<i64> = (0..n).map(|_| next(tokens)).collect();

    // 判断首尾元素是否相等
    for i in 0..n - k {
        if b[i] != -1 && a[i] != b[i] {
            println!("NO");
            return;
        }
    }
    for i in k..n {
        if b[i] != -1 && a[i] != b[i] {
            println!("NO");
            return;
        }
    }

    // 判断中间元素是否重排
    let mut freq_a = BTreeMap::<i64, usize>::new();
    let mut freq_b = BTreeMap::<i64, usize>::new();
    let mut freq_neg_1 = b
        .get(n - k..k)
        .unwrap_or(&[])
        .iter()
        .filter(|&&x| x == -1)
        .count();
    for i in n - k..k {
        freq_a.entry(a[i]).or_default().add_assign(1);
        if b[i] != -1 {
            freq_b.entry(b[i]).or_default().add_assign(1);
        }
    }

    for (value, cnt) in freq_a {
        let b_cnt = freq_b.get(&value).copied().unwrap_or_default();
        if b_cnt > cnt {
            println!("NO");
            return;
        }
        if b_cnt == cnt {
            continue;
        }
        if freq_neg_1 >= cnt - b_cnt {
            freq_neg_1 -= cnt - b_cnt;
            continue;
        } else {
            println!("NO");
            return;
        }
    }

    println!("YES");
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
