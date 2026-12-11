---
name: algorithm-problem-review
description: Generate a structured retrospective/review (复盘) for competitive programming and algorithmic problems ONLY when the user explicitly requests a review, summary, or retrospective (e.g., '生成复盘', '帮我复盘', '写个复盘'). Do NOT use when the user merely shares a problem, asks for a solution or explanation, or debugs code without explicitly requesting a review.
---
# Algorithm Problem Review

## Trigger Condition (Strict)

**ONLY** generate this structured review when the user **explicitly** requests a review, retrospective, or structured summary in their prompt (e.g., "生成复盘", "帮我复盘一下", "总结这道题", "review this problem").

  - **Do NOT** generate this review when the user merely shares an algorithm problem, asks for hints/solutions, discusses approaches, or debugs code without explicitly asking for a review.
  - Even if this skill is already loaded in the current conversation, respond normally to regular problem-solving or coding questions and **only** output the review format when explicitly asked.

## Output Rules

When triggered, summarize the problem and solution using the following structured format. Do not deviate from this structure. Start with a `#` top-level heading for the problem title, followed by `##` headers exactly as shown below, without any numbered lists. If an optional section is omitted, do not include its header.

  - **公式一律用 LaTeX**: write inline math with `$...$`, e.g. `$O(n \log n)$`, `$a_i$`, `$\lfloor x \rfloor$`. Never write formulas, variables, or complexity in plain text (no `O(n log n)` without `$`).

## Structure

# <Problem Name>

Use the exact problem title (e.g., `# B. Merge to Match`) as the `#` top-level heading at the very beginning of the review.

## 题目信息 (Problem Info)

Provide the **Clist Rating** and algorithmic tags/categories.

  - **Do NOT** include a problem link or repeat the problem name/title inside `题目信息` (the title is already in the `#` top-level heading).
  - **Difficulty / Clist Rating**: Format as `- **Clist Rating**: <rating>`. Look up or provide the exact Clist difficulty rating if reliably known/accessible; if Clist cannot be accessed or the exact rating is unknown, **do NOT guess or estimate**—leave a placeholder (e.g., `- **Clist Rating**: [待填]`) for the user to fill in themselves.
  - **Algorithm tags** (`- **算法标签**：...`) must be in Chinese.

## 一句话题意 (One-Sentence Summary)

Restate the core problem requirements in your own words. Do not copy the original problem statement.

## 我的第一思路 (Initial Approach)

**OPTIONAL**: Include this section if the user shared their initial approach, partial discoveries, or if their initial approach was wrong/failed (e.g., TLE, MLE). If neither an initial approach nor personal discoveries were provided, **omit this section entirely**.

  - **Include the user's discoveries**: Always record the user's valid discoveries, observations, and partial deductions (用户的有效发现与推导), not just the wrong parts or failure reasons (e.g., TLE/WA).

## 关键观察/转化 (Key Observations/Transformations)

Highlight the core insight or trick needed to solve the problem efficiently (e.g., "monotonicity", "converting to prefix sums", "only adjacent elements matter").

  - **Include Proofs / Derivations (包含证明)**: Always provide a clear, concise proof or mathematical derivation for each key observation, greedy property, invariant, or formula (e.g., why a condition is necessary and sufficient, how a counting formula is derived, or why a greedy/DP transition is correct).

## 算法步骤 (Algorithm Steps)

Outline the solution in 3 to 5 clear, concise steps. Do not paste long code blocks here.

## 复杂度 (Complexity)

State the Time Complexity and Space Complexity.

## 我的卡点与错误点 (My Sticking Points & Mistakes)

**OPTIONAL (Strict)**: **ONLY** include this section if the user **actually** encountered sticking points or made mistakes during the conversation (e.g., bugs in the user's code, wrong deductions/assumptions, missed conditions, or specific points the user explicitly got stuck on).

  - **NEVER** invent, speculate, or list generic/hypothetical "common pitfalls" (易错点) or general implementation warnings that the user did not actually make or encounter.
  - If the user did not make any mistakes or mention any personal sticking points, **omit this section entirely** (do not output the header).

## 触发信号 (Trigger Signals)

Note the specific problem characteristics or keywords that should remind the user to use this method in the future.