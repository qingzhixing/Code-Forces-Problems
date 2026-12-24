# B. Crimson Triples

## 题目信息 (Problem Info)

* **Clist Rating**: 838
* **算法标签**：数论、最大公约数与最小公倍数、整除性质、枚举计数

## 一句话题意 (One-Sentence Summary)

给定正整数 $n$，求满足 $1 \le a, b, c \le n$ 且 $\gcd(\operatorname{lcm}(a, b), \operatorname{lcm}(b, c)) = \gcd(a, c)$ 的有序三元组 $(a, b, c)$ 的个数。

## 我的第一思路 (Initial Approach)

* **有效发现与初步推导**：利用恒等式 $\operatorname{lcm}(x, y) = \frac{xy}{\gcd(x, y)}$ 将内层的最小公倍数展开，把原等式左边正确等价变形为 $\gcd\left(\frac{ab}{\gcd(a, b)}, \frac{bc}{\gcd(b, c)}\right)$。
* **推导受阻点**：代入分式后两项分母分别带有不同的 $\gcd(a, b)$ 与 $\gcd(b, c)$，代数结构耦合在一起，难以直接约分提取出 $a, b, c$ 之间简洁的约束关系。

## 关键观察/转化 (Key Observations/Transformations)

* **观察一：等式成立的充要条件为 $b \mid a$ 且 $b \mid c$**
* **结论**：三元组 $(a, b, c)$ 满足 $\gcd(\operatorname{lcm}(a, b), \operatorname{lcm}(b, c)) = \gcd(a, c)$，当且仅当 $a$ 和 $c$ 都是 $b$ 的倍数。
* **证明（整除传递法）**：
* **充分性**：若 $b \mid a$ 且 $b \mid c$，则 $\operatorname{lcm}(a, b) = a$，$\operatorname{lcm}(b, c) = c$，左式直接化为 $\gcd(a, c)$，与右式相等。
* **必要性**：根据最小公倍数的定义，$b \mid \operatorname{lcm}(a, b)$ 且 $b \mid \operatorname{lcm}(b, c)$。因为公因数整除最大公因数，所以 $b \mid \gcd(\operatorname{lcm}(a, b), \operatorname{lcm}(b, c))$。结合原等式可得 $b \mid \gcd(a, c)$；又因为 $\gcd(a, c) \mid a$ 且 $\gcd(a, c) \mid c$，由整除传递性推出 $b \mid a$ 且 $b \mid c$。
* **证明（质因数指数视角）**：对任意质因子 $p$，设其在 $a, b, c$ 中的幂次分别为 $x, y, z$，原等式等价于对所有质因子均满足 $\min(\max(x, y), \max(y, z)) = \min(x, z)$。由于左端两项 $\max(x, y) \ge y$ 且 $\max(y, z) \ge y$，左端最小值满足 $\ge y$，故右端 $\min(x, z) \ge y$，即 $x \ge y$ 且 $z \ge y$ 对所有质因子成立，等价于 $b \mid a$ 且 $b \mid c$。
* **观察二：固定中间变量 $b$ 后的独立乘法计数**
* **结论**：合法三元组总数为 $\sum_{b=1}^{n} \left\lfloor \frac{n}{b} \right\rfloor^2$。
* **推导**：当固定 $b \in [1, n]$ 时，$[1, n]$ 区间内 $b$ 的倍数为 $b, 2b, \dots, \left\lfloor \frac{n}{b} \right\rfloor b$，共计 $\left\lfloor \frac{n}{b} \right\rfloor$ 个。充要条件只要求 $a$ 和 $c$ 各自为 $b$ 的倍数，两者选择互不影响，由乘法原理可知对应 $(a, c)$ 有 $\left\lfloor \frac{n}{b} \right\rfloor \times \left\lfloor \frac{n}{b} \right\rfloor = \left\lfloor \frac{n}{b} \right\rfloor^2$ 种方案；遍历所有 $b$ 求和即得答案。

## 算法步骤 (Algorithm Steps)

* 读入正整数 $n$，初始化 64 位整型累加变量 `ans = 0`。
* 从 $1$ 到 $n$ 依次枚举中间元素 $b$，计算 $[1, n]$ 内 $b$ 的倍数个数 $cnt = \left\lfloor \frac{n}{b} \right\rfloor$。
* 将当前 $b$ 对应的合法对数 $cnt^2$ 累加进 `ans`。
* 循环结束后输出 `ans`。

## 复杂度 (Complexity)

* **时间复杂度**：单组数据 $\mathcal{O}(n)$（若数据范围更大，可通过数论分块进一步优化至 $\mathcal{O}(\sqrt{n})$）。
* **空间复杂度**：$\mathcal{O}(1)$。

## 我的卡点与错误点 (My Sticking Points & Mistakes)

* **过早把 $\operatorname{lcm}$ 拆成乘积除以 $\gcd$ 掩盖了整除结构**：看到 $\gcd$ 与 $\operatorname{lcm}$ 混用时，第一反应套用了代数公式 $\operatorname{lcm}(x, y) = \frac{xy}{\gcd(x, y)}$，引入分母后反而把最直观的“$\operatorname{lcm}(a, b)$ 与 $\operatorname{lcm}(b, c)$ 天然都是 $b$ 的倍数”这一整除特征藏了起来，导致化简卡壳。

## 触发信号 (Trigger Signals)

* **多层嵌套的 $\gcd$ 与 $\operatorname{lcm}$ 等式/不等式** $\Rightarrow$ 暂缓使用 $\frac{xy}{\gcd(x, y)}$ 展开分式，优先从两个方向切入：一是直接提取公共变量的**整除上下界**（利用 $x \mid \operatorname{lcm}(x, y)$ 与 $\gcd(x, y) \mid x$ 做整除传递）；二是切换到**唯一分解指数视角**，把 $\gcd$ 和 $\operatorname{lcm}$ 翻译成指数上的 $\min$ 和 $\max$ 不等式。
* **多个变量同时受同一个约数整除（如 $b \mid a, b \mid c$）的计数问题** $\Rightarrow$ 优先**枚举公共约数 $b$**，利用 $[1, n]$ 中 $b$ 的倍数有 $\left\lfloor \frac{n}{b} \right\rfloor$ 个以及其余变量的独立性直接用乘法原理求解。
