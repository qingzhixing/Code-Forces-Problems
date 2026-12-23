# D. Ooowl

## 题目信息 (Problem Info)

* **Clist Rating**: 1071
* **算法标签**：贪心、字符串、前后缀分解

## 一句话题意 (One-Sentence Summary)

给定长度为 $n$ 的小写字母字符串 $s$，最多可修改其中 $k$ 个字符，求修改后能作为子序列出现的最长形如 $\mathtt{o\dots owl}$（至少一个 $\mathtt{o}$，后接恰好一个 $\mathtt{w}$ 和一个 $\mathtt{l}$）的字符串长度；若无法构成则输出 $0$。

## 我的第一思路 (Initial Approach)

* **有效发现与推导**：
* 抓住了从左向右扫描分界位置、增量维护前缀中 $\mathtt{o}$ 与非 $\mathtt{o}$ 字符数量（`cnt_o` 与 `not_o`）的线性推进框架，避免了重复统计前缀。
* 正确推导出了修改预算 $k$ 的贪心分配顺序：先扣除凑齐结尾 $\mathtt{w}$ 和 $\mathtt{l}$ 所需的修改次数得到剩余预算 `rest`，再将 `rest` 全部用于把左侧的非 $\mathtt{o}$ 字符改为 $\mathtt{o}$（最多新增 $\min(\text{not\_o}, \text{rest})$ 个 $\mathtt{o}$），并在保证左侧至少有 $1$ 个 $\mathtt{o}$ 时用 `cnt_o + not_o.min(rest) + 2` 更新答案。
* **思路偏差**：
* 在枚举结尾时将下标 `(i - 1, i)` 绑定为紧邻的 $\mathtt{w}$ 和 $\mathtt{l}$，把子序列的结尾匹配限制成了连续子串，导致无法处理 $\mathtt{w}$ 与 $\mathtt{l}$ 之间隔有其他字符的情况（如 `owoll`、`owooll`）。

## 关键观察/转化 (Key Observations/Transformations)

* **观察一：唯一字符 $\mathtt{w}$ 的位置 $i$ 是将问题拆分为独立前后缀的天然分界点**
* **证明**：任意合法 owl 子序列的结构均为 $\underbrace{\mathtt{o\dots o}}_{\ge 1}\mathtt{wl}$，其中 $\mathtt{w}$ 恰好出现一次。设该子序列中的 $\mathtt{w}$ 对应原串（修改后）的下标 $i$，由子序列下标严格递增可知：所有被选入的 $\mathtt{o}$ 下标均严格小于 $i$（落在前缀 $s[0..i-1]$），唯一的 $\mathtt{l}$ 下标严格大于 $i$（落在后缀 $s[i+1..n-1]$），且合法下标必满足 $1 \le i \le n - 2$（左右两侧至少各留 $1$ 个位置）。前缀选 $\mathtt{o}$ 与后缀选 $\mathtt{l}$ 的操作区间完全不相交，因此枚举 $i \in [1, n - 2]$ 即可不重不漏地覆盖所有合法方案。
* **观察二：固定 $\mathtt{w}$ 在位置 $i$ 时，后缀凑出 $\mathtt{l}$ 的最小代价由全局最右 $\mathtt{l}$ 的下标 $\mathit{last\_l}$ 唯一决定**
* **证明**：后缀 $s[i+1..n-1]$ 只需提供恰好一个 $\mathtt{l}$，$\mathtt{w}$ 与该 $\mathtt{l}$ 之间的任何字符均可在取子序列时直接跳过。
* 后缀中原本存在至少一个 $\mathtt{l}$，当且仅当全局所有 $\mathtt{l}$ 的最大下标 $\mathit{last\_l}$ 满足 $\mathit{last\_l} > i$（若原串无 $\mathtt{l}$ 则记 $\mathit{last\_l} = -1$）。此时直接选取 $s[\mathit{last\_l}]$ 作为结尾的 $\mathtt{l}$，后缀修改代价为 $0$。
* 若 $\mathit{last\_l} \le i$，说明 $i$ 右侧没有任何现成的 $\mathtt{l}$；因 $i \le n - 2$ 保证后缀至少有一个位置，任选右侧一个字符改为 $\mathtt{l}$ 即可，最小代价为 $1$。
* 结合位置 $i$ 本身变为 $\mathtt{w}$ 的代价 $[s_i \ne \mathtt{w}]$，固定分界点 $i$ 时凑齐结尾 $\mathtt{wl}$ 的充要最小修改次数为：

$$
\mathit{cost} = [s_i \ne \mathtt{w}] + [\mathit{last\_l} \le i]

$$

* **观察三：剩余修改次数全额投入前缀非 $\mathtt{o}$ 位置时，最大 $\mathtt{o}$ 个数为 $\min(i, \mathit{cnt\_o} + k - \mathit{cost})$**
* **证明**：当 $\mathit{cost} \le k$ 时，剩余可用修改次数为 $\mathit{rest} = k - \mathit{cost}$。在长度为 $i$ 的前缀 $s[0..i-1]$ 中，设原有 $\mathit{cnt\_o}$ 个 $\mathtt{o}$ 与 $i - \mathit{cnt\_o}$ 个非 $\mathtt{o}$ 字符。原有 $\mathit{cnt\_o}$ 个 $\mathtt{o}$ 可免费全部选入子序列；每花费 $1$ 次修改可将 $1$ 个非 $\mathtt{o}$ 字符改为 $\mathtt{o}$，至多转化 $\min(i - \mathit{cnt\_o}, k - \mathit{cost})$ 个（未修改的非 $\mathtt{o}$ 字符直接跳过不选）。故前缀能提供的最大 $\mathtt{o}$ 数量为：

$$
\mathit{len} = \mathit{cnt\_o} + \min(i - \mathit{cnt\_o}, k - \mathit{cost}) = \min(i, \mathit{cnt\_o} + k - \mathit{cost})

$$

当且仅当 $\mathit{len} \ge 1$ 时构成合法的 owl，此时分界点 $i$ 对应的最优长度为 $\mathit{len} + 2$。

## 算法步骤 (Algorithm Steps)

* **预处理全局最右 $\mathtt{l}$ 的下标**：扫描字符串 $s$，找出字符 $\mathtt{l}$ 最后一次出现的位置 $\mathit{last\_l}$（若原串不含 $\mathtt{l}$ 则记为 $-1$ 或空值）。
* **枚举分界点 $\mathtt{w}$ 并维护前缀计数**：初始化答案 $\mathit{ans} = 0$ 与前缀 $\mathtt{o}$ 的计数 $\mathit{cnt\_o} = 0$（或前缀非 $\mathtt{o}$ 计数），从左到右枚举 $\mathtt{w}$ 的位置 $i \in [0, n - 2]$。
* **计算结尾最小修改代价**：对当前下标 $i$，计算凑齐位置 $i$ 的 $\mathtt{w}$ 与 $i$ 右侧的 $\mathtt{l}$ 所需代价 $\mathit{cost} = [s_i \ne \mathtt{w}] + [\mathit{last\_l} \le i]$。
* **贪心结算前缀并更新答案**：若 $\mathit{cost} \le k$，计算前缀可取得的最大 $\mathtt{o}$ 数量 $\mathit{len} = \min(i, \mathit{cnt\_o} + k - \mathit{cost})$；若 $\mathit{len} > 0$，用 $\mathit{len} + 2$ 更新 $\mathit{ans}$ 的最大值，随后将当前字符是否为 $\mathtt{o}$ 累加入 $\mathit{cnt\_o}$。

## 复杂度 (Complexity)

* **时间复杂度**：$\mathcal{O}(n)$。单组测试数据仅需两次线性遍历（一次预处理 $\mathit{last\_l}$，一次枚举 $\mathtt{w}$ 的下标），总时间复杂度为 $\mathcal{O}(\sum n)$。
* **空间复杂度**：$\mathcal{O}(1)$（除存储输入字符串的 $\mathcal{O}(n)$ 空间外，仅需常数个辅助变量）。

## 我的卡点与错误点 (My Sticking Points & Mistakes)

* **将子序列结尾的 $\mathtt{wl}$ 误写成必须相邻的子串匹配**：代码中绑定检查了相邻下标 `s[i - 1] != b'w'` 和 `s[i] != b'l'`，忽略了子序列可以跳过 $\mathtt{w}$ 和 $\mathtt{l}$ 之间的任意多余字符。面对 `owoll` 或样例中的 `owooll`（$k = 0$）时，虽然跳过中间的 $\mathtt{o}$ 即可直接选出子序列 `"owl"`，但因为原串不存在紧挨着的 `"wl"` 而匹配失败。

## 触发信号 (Trigger Signals)

* **目标子序列含“唯一分界字符”（如 $A^+ B C$、$A^* B C^*$ 型结构）**：当模式串中某个字符（如本题的 $\mathtt{w}$）恰好出现一次并将前后部分隔开时，优先**只枚举该唯一分界字符在原串中的下标 $i$**，将原问题拆解为互不干扰的前缀与后缀独立求解。
* **求子序列（Subsequence）时的相邻下标警报**：只要题目求的是子序列而非子串，写代码时一旦出现 `s[i - 1]` 与 `s[i]` 紧邻绑定的匹配逻辑就要立刻警觉；对于“位置 $i$ 右侧存在至少一个字符 $c$”的子序列条件，直接用**全局最右下标 $\mathit{last}_c > i$** 即可 $\mathcal{O}(1)$ 判定（同理，“左侧存在至少一个 $c$”等价于全局最左下标 $\mathit{first}_c < i$）。
* **带修改次数上限 $k$ 的最长特定子序列**：固定分界锚点后，先把修改预算优先分配给“必须恰好凑够个数的硬约束”（如结尾的 $\mathtt{w}$ 和 $\mathtt{l}$），再将剩余预算 $k - \mathit{cost}$ 贪心全额投入到“每改一个就能使总长度 $+1$”的可扩展部分。
