# B. Cut by GCD

## 题目信息

* **Clist Rating**: 974
* **算法标签**：数论、质因数分解、最大公约数 (GCD)、贪心

## 一句话题意

给定两个正整数 $a$ 和 $b$，求最小的正整数 $c$，使得 $\gcd(a, c) \neq \gcd(b, c)$；如果不存在这样的 $c$，输出 $-1$。

## 我的第一思路

* 特判 $a = b$ 的情况直接输出 $-1$。
* 利用唯一分解定理的视角，分别对 $a$ 和 $b$ 进行试除法质因数分解，用 `BTreeMap` 合并所有出现过的质因子及其在 $a, b$ 中的次数 $(\alpha_p, \beta_p)$。
* 推导出核心结论：只需遍历所有满足 $\alpha_p \neq \beta_p$ 的质因子，用快速幂计算 $p^{\min(\alpha_p, \beta_p) + 1}$ 并取最小值即可。
* 后续进一步优化实现：通过提取 $d = \gcd(a, b)$，转为对 $a/d$ 和 $b/d$ 分解质因子并直接统计在 $d$ 中的次数，省去了 `BTreeMap` 的合并开销。

## 关键观察/转化

* **从质因子次数刻画 $\gcd$ 相等的条件**
* 设 $a = \prod p^{\alpha_p}$，$b = \prod p^{\beta_p}$，$c = \prod p^{\gamma_p}$，则 $\gcd(a, c) = \prod p^{\min(\alpha_p, \gamma_p)}$，$\gcd(b, c) = \prod p^{\min(\beta_p, \gamma_p)}$。
* **证明**：要使 $\gcd(a, c) \neq \gcd(b, c)$，充要条件是存在至少一个质因子 $p$，使得 $\min(\alpha_p, \gamma_p) \neq \min(\beta_p, \gamma_p)$。
* 若 $\alpha_p = \beta_p$，无论 $\gamma_p$ 取何值，两式必然相等；故 $a = b$ 时无解。
* 若 $\alpha_p \neq \beta_p$，不妨设 $\alpha_p < \beta_p$。当 $\gamma_p \le \alpha_p$ 时，两边均为 $\gamma_p$；当 $\gamma_p \ge \alpha_p + 1$ 时，左边等于 $\alpha_p$ 而右边 $\ge \alpha_p + 1$，两者不等。因此 $p$ 能区分 $a, b$ 的充要条件是 $\gamma_p \ge \min(\alpha_p, \beta_p) + 1$。
* **最优的 $c$ 必为单个质数的幂**
* **证明**：只要在某一个满足 $\alpha_p \neq \beta_p$ 的质因子 $p$ 上取 $\gamma_p = \min(\alpha_p, \beta_p) + 1$，其余质因子次数全部取 $0$，即已满足题意。若再增大 $\gamma_p$ 或乘上其他质因子，只会严格增大 $c$ 的值。因此答案为：

$$
\min_{p:\,\alpha_p \neq \beta_p} p^{\min(\alpha_p, \beta_p) + 1}

$$

* **利用 $d = \gcd(a, b)$ 简化质因子筛选与次数统计**
* **证明**：令 $d = \gcd(a, b)$，则质因子 $p$ 在 $d$ 中的次数恰好是 $\min(\alpha_p, \beta_p)$。在 $a/d$ 和 $b/d$ 中，$p$ 的次数分别为 $\alpha_p - \min(\alpha_p, \beta_p)$ 与 $\beta_p - \min(\alpha_p, \beta_p)$。因此 $\alpha_p \neq \beta_p$ 当且仅当 $p$ 整除 $a/d$ 或 $p$ 整除 $b/d$。这样只需分解 $a/d$ 与 $b/d$ 得到候选质因子，再去 $d$ 中数出对应次数即可，无需合并两张质因子表。

## 算法步骤

* 读入 $a, b$，若 $a = b$ 直接输出 `-1` 并结束当前测试用例。
* 计算 $d = \gcd(a, b)$，得到 $a' = a / d$ 与 $b' = b / d$。
* 分别对 $a'$ 和 $b'$ 做试除法质因数分解，收集所有出现的质因子 $p$。
* 对每个候选质因子 $p$，计算它在 $d$ 中的次数 $k$，并计算候选值 $p^{k+1}$。
* 对所有候选值取最小值并输出。

## 复杂度

* **时间复杂度**：$O\left(t \cdot \left(\log(\min(a, b)) + \sqrt{a/d} + \sqrt{b/d}\right)\right)$，最坏情况（$d = 1$）下为 $O\left(t(\sqrt{a} + \sqrt{b})\right)$。在 $t \le 100,\; a, b \le 10^9$ 的范围内运行非常充裕。
* **空间复杂度**：$O(\log(\max(a, b)))$，用于存储单次分解得到的不同质因子（$10^9$ 以内的整数最多只有 $9$ 个不同质因子）。

## 触发信号

* 题目条件围绕 $\gcd(a, c)$ 与 $\gcd(b, c)$ 的相等/不等关系展开，且要求构造极小或极大的 $c$：优先将 $\gcd$ 转化为**每个质因子指数上独立取 $\min$** 的问题。
* 需要寻找两个数 $a, b$ 质因数分解中**指数不同的质因子**及其**较小指数**：第一时间想到先求 $d = \gcd(a, b)$，用 $a/d$ 和 $b/d$ 直接定位差异质因子，用 $d$ 读取较小指数。
* 数据范围满足 $a, b \le 10^9$ 且 $t \le 100$：直接试除法 $O(\sqrt{n})$ 分解质因子完全可行，无需上 Pollard's Rho 或线性筛预处理。
