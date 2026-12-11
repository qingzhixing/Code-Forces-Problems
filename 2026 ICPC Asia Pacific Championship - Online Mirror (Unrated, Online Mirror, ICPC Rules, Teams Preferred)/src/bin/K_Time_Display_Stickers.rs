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

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let s = next_str(tokens);
    let mut freq = [0usize; 10];
    for ch in s {
        let i = ch as usize - '0' as usize;
        freq[i] += 1;
    }

    // 答案上界
    let max_pairs = n / 4;

    // 返回构造 hour_cnt 个 HH 时能产生的最大匹配数
    // 无法分配够 hour_cnt 个 时返回 0
    let max_match = |hour_cnt: usize| -> usize {
        let mut freq = freq.clone();
        let mut current_hour = 0usize;
        while current_hour < hour_cnt {
            // 无法继续分配
            if freq[0] == 0 && freq[1] < 2 {
                return 0;
            }

            if freq[0] > 0 {
                freq[0] -= 1;
                // 从后往前找还有剩余的数字
                let last_nonzero = freq.iter().rposition(|&x| x != 0);
                match last_nonzero {
                    Some(pos) => {
                        freq[pos] -= 1;
                    }
                    None => {
                        // 分配失败
                        return 0;
                    }
                }
                // 分配成功
                current_hour += 1;
                continue;
            }

            // freq[0] == 0, HH = 11
            if freq[1] >= 2 {
                freq[1] -= 2;
                current_hour += 1;
                continue;
            } else {
                return 0;
            }
        }

        let mut minute_cnt = 0usize;
        while minute_cnt < hour_cnt {
            let m1_num = freq[..=5].iter().rposition(|&x| x != 0);
            match m1_num {
                Some(pos) => {
                    freq[pos] -= 1;
                }
                None => {
                    // 分配失败
                    return minute_cnt;
                }
            }

            let m2_num = freq.iter().rposition(|&x| x != 0);
            match m2_num {
                Some(pos) => {
                    freq[pos] -= 1;
                }
                None => {
                    // 分配失败
                    return minute_cnt;
                }
            }

            minute_cnt += 1;
        }
        minute_cnt
    };

    let mut l = 1usize;
    let mut r = max_pairs;
    while l < r {
        let mid = (l + r) >> 1;
        let mid_match = max_match(mid);
        let mid_add_1_match = max_match(mid + 1);

        // HH 分配超限
        if mid_match == 0 && mid_add_1_match == 0 {
            r = mid - 1;
            continue;
        }

        // 达到或超过最优
        if mid_match >= mid_add_1_match {
            r = mid;
            continue;
        }

        // 未达到最优
        if mid_match < mid_add_1_match {
            l = mid + 1;
            continue;
        }
    }

    let ans = max_match(l);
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
