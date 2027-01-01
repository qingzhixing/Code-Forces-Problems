use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<u8> {
    next::<String>(tokens).into_bytes()
}

#[allow(dead_code)]
fn next_list<T: FromStr>(tokens: &mut SplitAsciiWhitespace, n: usize) -> Vec<T> {
    (0..n).map(|_| next(tokens)).collect()
}

#[derive(Clone, Copy)]
struct BinNode {
    next: [u32; 2],
    pass: u32,
}

impl BinNode {
    #[inline]
    const fn new() -> Self {
        Self {
            next: [0; 2],
            pass: 0,
        }
    }
}

#[allow(dead_code)]
pub struct BinaryTrie<const BITS: u32 = 31> {
    nodes: Vec<BinNode>,
}

#[allow(dead_code)]
impl<const BITS: u32> BinaryTrie<BITS> {
    /// n 个元素最多产生 n * BITS + 1 个节点
    pub fn with_capacity(max_elements: usize) -> Self {
        let cap = max_elements * (BITS as usize) + 1;
        let mut nodes = Vec::with_capacity(cap.max(1));
        nodes.push(BinNode::new());
        Self { nodes }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.nodes.clear();
        self.nodes.push(BinNode::new());
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.nodes[0].pass == 0
    }

    pub fn insert(&mut self, x: u64) {
        debug_assert!(BITS == 64 || x < (1u64 << BITS));
        let mut u = 0usize;
        self.nodes[u].pass += 1;
        for i in (0..BITS).rev() {
            let bit = ((x >> i) & 1) as usize;
            if self.nodes[u].next[bit] == 0 {
                let new_idx = self.nodes.len() as u32;
                self.nodes.push(BinNode::new());
                self.nodes[u].next[bit] = new_idx;
            }
            u = self.nodes[u].next[bit] as usize;
            self.nodes[u].pass += 1;
        }
    }

    pub fn contains(&self, x: u64) -> bool {
        debug_assert!(BITS == 64 || x < (1u64 << BITS));
        let mut u = 0usize;
        for i in (0..BITS).rev() {
            let bit = ((x >> i) & 1) as usize;
            let nxt = self.nodes[u].next[bit] as usize;
            if nxt == 0 || self.nodes[nxt].pass == 0 {
                return false;
            }
            u = nxt;
        }
        true
    }

    /// 软删除一个 x；若不存在返回 false
    pub fn remove(&mut self, x: u64) -> bool {
        if !self.contains(x) {
            return false;
        }
        let mut u = 0usize;
        self.nodes[u].pass -= 1;
        for i in (0..BITS).rev() {
            let bit = ((x >> i) & 1) as usize;
            u = self.nodes[u].next[bit] as usize;
            self.nodes[u].pass -= 1;
        }
        true
    }

    /// 查询多重集合中与 x 异或的最大值：max { x ^ y }
    /// 若树为空返回 None
    pub fn max_xor(&self, x: u64) -> Option<u64> {
        debug_assert!(BITS == 64 || x < (1u64 << BITS));
        if self.is_empty() {
            return None;
        }
        let mut u = 0usize;
        let mut res = 0u64;
        for i in (0..BITS).rev() {
            let bit = ((x >> i) & 1) as usize;
            let want = bit ^ 1; // 贪心优先走相反位
            let nxt_want = self.nodes[u].next[want] as usize;
            if nxt_want != 0 && self.nodes[nxt_want].pass > 0 {
                res |= 1u64 << i;
                u = nxt_want;
            } else {
                u = self.nodes[u].next[bit] as usize;
            }
        }
        Some(res)
    }

    /// 查询多重集合中与 x 异或的最小值：min { x ^ y }
    pub fn min_xor(&self, x: u64) -> Option<u64> {
        debug_assert!(BITS == 64 || x < (1u64 << BITS));
        if self.is_empty() {
            return None;
        }
        let mut u = 0usize;
        let mut res = 0u64;
        for i in (0..BITS).rev() {
            let bit = ((x >> i) & 1) as usize;
            let nxt_same = self.nodes[u].next[bit] as usize;
            if nxt_same != 0 && self.nodes[nxt_same].pass > 0 {
                u = nxt_same;
            } else {
                res |= 1u64 << i;
                u = self.nodes[u].next[bit ^ 1] as usize;
            }
        }
        Some(res)
    }

    /// 统计集合中有多少个元素 y 满足 (x ^ y) < limit
    pub fn count_xor_lt(&self, x: u64, limit: u64) -> u32 {
        debug_assert!(BITS == 64 || x < (1u64 << BITS));
        if BITS < 64 && limit >= (1u64 << BITS) {
            return self.nodes[0].pass;
        }
        let mut u = 0usize;
        let mut ans = 0u32;
        for i in (0..BITS).rev() {
            if self.nodes[u].pass == 0 {
                break;
            }
            let x_bit = ((x >> i) & 1) as usize;
            let k_bit = ((limit >> i) & 1) as usize;
            if k_bit == 1 {
                // 若异或结果该位取 0（y 取 x_bit），则必然严格小于 limit，整棵子树直接累加
                let same = self.nodes[u].next[x_bit] as usize;
                if same != 0 {
                    ans += self.nodes[same].pass;
                }
                // 继续贴着上界走（异或结果该位取 1，即 y 取 x_bit ^ 1）
                let diff = self.nodes[u].next[x_bit ^ 1] as usize;
                if diff == 0 {
                    return ans;
                }
                u = diff;
            } else {
                // k_bit == 0 时，异或结果该位只能为 0（y 只能取 x_bit）
                let same = self.nodes[u].next[x_bit] as usize;
                if same == 0 {
                    return ans;
                }
                u = same;
            }
        }
        ans
    }
}

fn solution(tokens: &mut SplitAsciiWhitespace) {}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    let t: usize = next(&mut tokens);
    for _ in 0..t {
        solution(&mut tokens);
    }
}
