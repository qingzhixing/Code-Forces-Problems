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
    let a: Vec<usize> = next_list(tokens, n);

    let mut suff_min_sum = 0usize;
    let sum: usize = a.iter().sum();
    let mut prev = None;
    let mut max_len = 0usize;
    // 后缀最小值相同的子区间的长度
    let mut current_len = 0usize;
    for num in a.into_iter().rev() {
        if prev.is_none() {
            prev = Some(num);
            current_len = 1;
        } else {
            match prev {
                Some(prev_min) if prev_min > num => {
                    prev = Some(num);
                    current_len = 1;
                }
                Some(prev_min) if prev_min <= num => {
                    current_len += 1;
                }
                Some(_) => {
                    unreachable!()
                }
                None => {
                    unreachable!()
                }
            }
        }
        suff_min_sum += prev.unwrap();
        max_len = max_len.max(current_len);
    }

    let ans = sum - suff_min_sum + max_len - 1;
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
