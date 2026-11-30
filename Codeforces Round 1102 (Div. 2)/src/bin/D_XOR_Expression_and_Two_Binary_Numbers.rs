use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};
use std::sync::LazyLock;

// a[1], (a[1] xor a[2 ^ k + 1]), a[2 ^ k + 1]
static CNT: LazyLock<[[usize; 3]; 31]> = LazyLock::new(|| {
    let mut result = [[0usize; 3]; 31];
    result[1] = [1, 1, 1];
    for k in 2..31 {
        let [a1, xor, an] = result[k - 1];
        result[k] = [a1 + xor, a1 + an - 1, an + xor];
    }
    result
});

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

    let s = next_str(tokens);
    let z = next_str(tokens);
    let xor: Vec<_> = s
        .iter()
        .zip(z.iter())
        .map(|(&x, &y)| if x != y { '1' } else { '0' })
        .collect();

    let eval = |str: &Vec<char>| -> usize {
        let cnt1 = str.iter().filter(|&&ch| ch == '1').count();
        let cnt0 = n - cnt1;
        cnt0 * cnt1
    };

    let first_val = eval(&s);
    let xor_val = eval(&xor);
    let last_val = eval(&z);

    let [first_cnt, xor_cnt, last_cnt] = CNT[k];
    let result = first_cnt * first_val + xor_cnt * xor_val + last_cnt * last_val;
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
