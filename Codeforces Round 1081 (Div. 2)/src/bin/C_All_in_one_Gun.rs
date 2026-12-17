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
    let h: usize = next(tokens);
    let k: usize = next(tokens);
    let a: Vec<usize> = next_list(tokens, n);

    let sum: usize = a.iter().sum();
    let loops = h / sum;
    let rest_health = h % sum;
    let mut ans = loops * (n + k);
    if rest_health == 0 {
        ans = ans.saturating_sub(k);
        println!("{ans}");
        return;
    }

    // 初始化前缀最小值与后缀最大值
    let pref_min: Vec<usize> = a
        .iter()
        .scan(usize::MAX, |prev, &value| {
            *prev = (*prev).min(value);
            Some(*prev)
        })
        .collect();
    let suff_max: Vec<usize> = a
        .iter()
        .rev()
        .scan(0usize, |prev, &value| {
            *prev = (*prev).max(value);
            Some(*prev)
        })
        .collect::<Vec<usize>>()
        .into_iter()
        .rev()
        .collect();

    // 求最多操作一次之后当前前缀和的最大值
    let mut pref_sum = 0usize;
    let mut pref_sum_max = vec![0usize; n];
    for i in 0..n {
        pref_sum += a[i];
        let suff_max = suff_max.get(i + 1);
        let pref_min = pref_min[i];
        match suff_max {
            Some(&suff) if suff > pref_min => {
                // 交换更优
                pref_sum_max[i] = pref_sum - pref_min + suff;
            }
            None | Some(_) => {
                // 不交换更优或者无法交换
                pref_sum_max[i] = pref_sum;
            }
        }
    }

    // pref_sum_max 单调递增
    let bullet_cnt = pref_sum_max
        .into_iter()
        .position(|x| x >= rest_health)
        .unwrap()
        + 1;

    ans += bullet_cnt;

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
