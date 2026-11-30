use std::collections::BTreeMap;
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

// 返回数 x 在 op 过程中第一次到达每个值的步数
fn get_path(mut x: usize) -> Vec<(usize, usize)> {
    if x == 1 {
        return vec![(1, 0), (2, 1)];
    }
    let mut path = Vec::with_capacity(64);
    let mut steps = 0;
    loop {
        path.push((x, steps));
        if x == 1 {
            break;
        }
        if x % 2 == 0 {
            x /= 2;
        } else {
            x += 1;
        }
        steps += 1;
    }
    path
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let mut a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();
    a.sort_unstable();

    // 合并相同元素为 (值, 频次)
    let mut value_freqs: Vec<(usize, usize)> = Vec::new();
    for x in a {
        if let Some((value, freq)) = value_freqs.last_mut() {
            // 相等则直接加入最后一个的 freq
            if *value == x {
                *freq += 1;
                continue;
            }
        }
        // 不等则插入新数字
        value_freqs.push((x, 1));
    }

    // key: 目标值, value: (到达的元素总数, 总操作步数)
    let mut map: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    let &(first_value, first_freq) = value_freqs.first().unwrap();
    for (value, step) in get_path(first_value) {
        map.insert(value, (first_freq, step * first_freq));
    }

    // 只更新已存在于 map 中的候选目标
    for &(x, freq) in &value_freqs[1..] {
        for (value, step) in get_path(x) {
            if let Some((cnt, cost)) = map.get_mut(&value) {
                *cnt += freq;
                *cost += step * freq;
            }
        }
    }

    let result = map
        .values()
        .filter(|&&(cnt, _)| cnt == n)
        .map(|&(_, cost)| cost)
        .min()
        .unwrap();

    println!("{result}");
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
