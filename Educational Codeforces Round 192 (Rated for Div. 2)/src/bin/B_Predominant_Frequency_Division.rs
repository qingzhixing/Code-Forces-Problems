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
    // 扩展第一段结束点直到满足条件
    let mut balance = 0i64;
    let mut end_1 = None;
    for i in 0..n - 2 {
        match a[i] {
            1 => {
                if i > 0 && balance >= 0 {
                    end_1 = Some(i - 1);
                    break;
                }
                balance += 1;
                if balance >= 0 {
                    end_1 = Some(i);
                }
            }
            2 => {
                if i > 0 && balance >= 0 {
                    end_1 = Some(i - 1);
                    break;
                }
                balance -= 1;
            }
            3 => {
                if balance > 0 {
                    end_1 = Some(i);
                    balance -= 1;
                    continue;
                }
                if i > 0 && balance == 0 {
                    end_1 = Some(i - 1);
                    break;
                }
                balance -= 1;
            }
            _ => {
                unreachable!();
            }
        }
    }

    if end_1.is_none() {
        println!("NO");
        return;
    }

    let mut balance = 0i64;
    let end_1 = end_1.unwrap();
    let mut end_2 = None;
    for i in (end_1 + 1)..(n - 1) {
        match a[i] {
            1 | 2 => {
                if i > end_1 + 1 && balance >= 0 {
                    end_2 = Some(i - 1);
                    break;
                }
                balance += 1;

                if balance >= 0 {
                    end_2 = Some(i);
                    break;
                }
            }
            3 => {
                if i > end_1 + 1 && balance >= 0 {
                    end_2 = Some(i - 1);
                    break;
                }
                balance -= 1;
            }
            _ => {
                unreachable!();
            }
        }
    }

    if end_2.is_none() {
        println!("NO");
        return;
    }

    println!("YES");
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
