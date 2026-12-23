use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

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
    let s = next_str(tokens);
    let mut ans = 0usize;

    // 最靠右的 'l' 的位置
    let last_l = s.iter().rposition(|&c| c == b'l');

    // 记录 0 ~ i - 2 的 非 'o' 数量
    let mut not_o = 0usize;

    // 枚举 'w' 的下标 i：左边至少留 1 个位置给 'o'，右边至少留 1 个位置给 'l'
    for i in 1..n - 1 {
        if s[i - 1] != b'o' {
            not_o += 1;
        }

        let cnt_o = i - not_o;
        let mut rest = k;

        // 位置 i 的 'w'
        if s[i] != b'w' {
            if rest == 0 {
                continue;
            }
            rest -= 1;
        }

        // i 右边的 'l'
        if last_l.map_or(true, |pos| pos <= i) {
            if rest == 0 {
                continue;
            }
            rest -= 1;
        }

        // i 左边最多能拿到的 'o' 的数量（至少要有 1 个 'o'）
        let total_o = cnt_o + not_o.min(rest);
        if total_o == 0 {
            continue;
        }
        ans = ans.max(total_o + 2);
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
