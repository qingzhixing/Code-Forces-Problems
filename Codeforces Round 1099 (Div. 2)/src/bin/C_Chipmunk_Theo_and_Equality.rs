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

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

// 返回每个数字变为循环的中间过程
fn get_path(mut x: usize) -> Vec<(usize, usize)> {
    let mut ans = vec![(x, 0)];
    if x == 1 {
        ans.push((2, 1));
        return ans;
    }
    let mut step = 0usize;
    while x > 1 {
        step += 1;
        if x % 2 == 0 {
            x /= 2;
        } else {
            x += 1;
        }
        ans.push((x, step));
    }
    ans
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);
    let mut freqs = BTreeMap::<usize, usize>::new();
    for num in a {
        freqs.entry(num).or_default().add_assign(1);
    }

    let (&min_num, &min_freq) = freqs.first_key_value().unwrap();

    // key: 候选目标值, value: (到达的元素总数, 总操作步数)
    let mut candidates = BTreeMap::<usize, (usize, usize)>::new();
    for (val, step) in get_path(min_num) {
        candidates.insert(val, (min_freq, step * min_freq));
    }

    for (&num, &freq) in freqs.iter().skip(1) {
        for (val, step) in get_path(num) {
            if let Some((cnt, cost)) = candidates.get_mut(&val) {
                *cnt += freq;
                *cost += freq * step;
            }
        }
    }

    let ans = candidates
        .values()
        .filter(|&&(cnt, _)| cnt == n)
        .map(|&(_, cost)| cost)
        .min()
        .unwrap();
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
