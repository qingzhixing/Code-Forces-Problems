use std::io::{self, Read};
use std::iter::once;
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

fn cost(a: &Vec<usize>) -> usize {
    let mut ans = 0usize;
    let mut current_max = 0usize;
    for &num in a {
        current_max = current_max.max(num);
        ans += current_max;
    }
    ans
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let x: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);
    // 统计 a[0..=i] 的最大前缀最大值和
    for i in 0..n {
        let mut max_cost = 0usize;
        for j in 0..=i + 1 {
            // x 插入到第 j 个元素前面
            let new_array: Vec<usize> = a[0..j]
                .iter()
                .copied()
                .chain(once(x).chain(a[j..=i].iter().copied()))
                .collect();
            max_cost = max_cost.max(cost(&new_array));
        }
        print!("{max_cost} ");
    }
    println!("");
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
