use std::collections::HashMap;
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

    // key: (swapped, offset), value: 该状态在之前前缀中出现的次数
    let mut prev_freqs: HashMap<(bool, i64), u64> = HashMap::with_capacity(n + 1);
    let mut swapped: bool = false;
    let mut offset: i64 = 0;
    let mut ans: u64 = 0;

    prev_freqs.insert((swapped, 0), 1);

    for _ in 0..n {
        let op = next_str(tokens);
        if op == b"S" {
            swapped = !swapped;
        } else {
            let x: i64 = next(tokens);
            if !swapped {
                offset += x;
            } else {
                offset -= x;
            }
        }

        let freq = prev_freqs.entry((swapped, offset)).or_insert(0);
        // 统计答案
        ans += *freq;
        // 更新
        *freq += 1;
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
