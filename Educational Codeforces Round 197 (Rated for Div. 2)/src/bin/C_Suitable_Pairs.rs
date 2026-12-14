use std::collections::{HashMap, HashSet};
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

fn is_unique(slice: &[usize]) -> bool {
    let mut seen = HashSet::new();
    slice.iter().all(|&x| seen.insert(x))
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    compile_error!("TODO: Time limit exceeded on test 3.");
    let n: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);

    // 离散化
    let mut sorted = a.clone();
    sorted.sort_unstable();
    sorted.dedup();

    let ranks: Vec<usize> = a
        .into_iter()
        .map(|x| sorted.binary_search(&x).unwrap())
        .collect();

    // 维护每个值的最小区间集合
    // x, [(start, end)...]
    let mut ranges_group = HashMap::<usize, Vec<(usize, usize)>>::new();
    // x, prev_pos
    let mut prev = HashMap::<usize, usize>::new();
    for (i, &num) in ranks.iter().enumerate() {
        if let Some(&p) = prev.get(&num) {
            ranges_group.entry(num).or_default().push((p, i));
        }
        prev.insert(num, i);
    }

    // 对每个数字统计答案
    let mut ans = 0usize;
    for (_, ranges) in ranges_group {
        let valid: Vec<_> = ranges
            .into_iter()
            .filter(|&(start, end)| is_unique(&ranks[start + 1..end]))
            .collect();
        ans += valid.len();
        valid.windows(2).for_each(|w| {
            let start = w[0].0;
            let end = w[1].1;
            if is_unique(&ranks[start + 1..end]) {
                ans += 1;
            }
        });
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
