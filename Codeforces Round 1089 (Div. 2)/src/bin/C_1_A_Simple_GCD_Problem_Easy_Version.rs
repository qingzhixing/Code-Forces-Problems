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

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn lcm(a: usize, b: usize) -> usize {
    a / gcd(a, b) * b
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let a: Vec<usize> = (0..n).map(|_| next(tokens)).collect();
    let _: Vec<usize> = (0..n).map(|_| next(tokens)).collect();

    // g[i] = gcd(a[i], a[i + 1])
    let g: Vec<_> = a.windows(2).map(|w| gcd(w[0], w[1])).collect();

    let mut result = 0usize;

    for i in 0..n {
        // a[i] 可变下界
        let lower = if i == 0 {
            g[0]
        } else if i == n - 1 {
            g[n - 2]
        } else {
            lcm(g[i - 1], g[i])
        };

        // 未被锁死
        if a[i] > lower {
            result += 1;
        }
    }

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
