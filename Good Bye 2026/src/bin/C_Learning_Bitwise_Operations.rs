use std::io::{self, Read};
use std::println;
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
#[inline]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
#[inline]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).into_bytes()
}

#[allow(dead_code)]
#[inline]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

/// 原地将 a 按第 bit 位划分：
/// 划分后 a[..mid] 的第 bit 位全为 0，a[mid..] 的第 bit 位全为 1
/// 返回第 bit 位为 0 的元素个数 mid
fn partition_by_bit(a: &mut [u64], bit: u64) -> usize {
    let mask = 1u64 << bit;
    let mut mid = 0;
    for i in 0..a.len() {
        if (a[i] & mask) == 0 {
            a.swap(mid, i);
            mid += 1;
        }
    }
    mid
}

/// 在候选集 a 中选 k 个数，只考虑 0..=bit 位的最小惩罚
fn get_min_cost(a: &mut [u64], k: usize, bit: i64) -> u64 {
    if bit < 0 {
        // 存在 >= k 个一样的数字
        return 0;
    }
    // 剪枝：候选数恰好等于 k 时别无选择，直接计算剩余低位的 (OR ^ AND)
    if a.len() == k {
        let or_val = a.iter().fold(0, |prev, &val| prev | val);
        let and_val = a.iter().fold(!0, |prev, &val| prev & val);
        let low_mask = (1u64 << (bit + 1)) - 1;
        return (or_val ^ and_val) & low_mask;
    }

    let mid = partition_by_bit(a, bit as u64);
    let left_size = mid; // 当前位为 0 的个数 (对应 Trie 左子树 weight)
    let right_size = a.len() - mid; // 当前位为 1 的个数 (对应 Trie 右子树 weight)

    if left_size >= k || right_size >= k {
        // 至少一边能凑齐 k 个数，当前位惩罚必为 0；若两边都够则两边都试取较小值
        let mut best = u64::MAX;
        if left_size >= k {
            best = best.min(get_min_cost(&mut a[..mid], k, bit - 1));
        }
        if right_size >= k {
            best = best.min(get_min_cost(&mut a[mid..], k, bit - 1));
        }
        best
    } else {
        // 两边都不足 k 个，当前位惩罚必为 1 << bit，保留全部候选元素继续看低位
        (1u64 << bit) | get_min_cost(a, k, bit - 1)
    }
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let k: usize = next(tokens);
    let mut a: Vec<u64> = next_list(tokens, n);

    let ans = get_min_cost(&mut a, k, 19);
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
