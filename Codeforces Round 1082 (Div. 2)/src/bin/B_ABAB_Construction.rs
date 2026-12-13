use std::io::{self, Read};
use std::println;
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
	compile_error!("TODO: Wrong Answer.");
    let n: usize = next(tokens);
    let s = next_str(tokens);
    let cnt_a = s.iter().filter(|&&ch| ch == 'a').count();
    let cnt_b = s.iter().filter(|&&ch| ch == 'b').count();
    let cnt_q = s.iter().filter(|&&ch| ch == '?').count();
    let is_odd = n % 2 == 1;

    if is_odd {
        if cnt_q != cnt_a.abs_diff(cnt_b + 1) {
            println!("NO");
            return;
        }
    } else {
        if cnt_q != cnt_a.abs_diff(cnt_b) {
            println!("NO");
            return;
        }
    }

    if is_odd {
        if s[0] == 'b' {
            println!("NO");
            return;
        }
    }

    let mut first_double = None;
    let mut prev = None;
    let mut cnt = 0usize;
    for ch in s {
        if Some(ch) == prev {
            cnt += 1;
            if cnt == 2 && first_double == None {
                first_double = Some(ch);
            }
            if cnt >= 3 {
                println!("NO");
                return;
            }
        } else {
            prev = Some(ch);
            cnt = 1;
        }
    }

    match first_double {
        Some(ch) => {
            if (ch == 'a') != is_odd {
                println!("NO");
                return;
            }
        }
        None => {}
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
