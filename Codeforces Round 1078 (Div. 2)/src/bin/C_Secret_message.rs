use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};
use std::vec;

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).as_bytes().to_vec()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let k: usize = next(tokens);
    let s: Vec<Vec<_>> = (0..k).map(|_| next_str(tokens)).collect();
    let mut mask: Vec<usize> = vec![0usize; n];
    for i in 0..n {
        for j in 0..k {
            mask[i] |= 1 << (s[j][i] as usize - 'a' as usize);
        }
    }

    let construct = |d: usize| -> Option<String> {
        (0..d)
            .map(|i| {
                let rest = (i..n).step_by(d).fold(!0usize, |acc, j| acc & mask[j]);
                (rest != 0).then(|| char::from(b'a' + rest.trailing_zeros() as u8))
            })
            .collect::<Option<String>>()
    };

    for d in (1..=n).filter(|x| n % x == 0) {
        if let Some(ans) = construct(d) {
            println!("{}", ans.repeat(n / d));
            break;
        }
    }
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
