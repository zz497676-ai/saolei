# NEXUS-SWEEPER

AI 原生的 Rust 扫雷游戏。一个严谨的约束求解引擎，加上一个能被 LLM Agent 原生操控的 MCP 接口。

设计上只有一句话：**Rust 负责数学，LLM 负责叙事。**
引擎算出 `{ x: 3, y: 2, probability: 1.0, reason: "must_be_mine" }`，
模型读到这个结论，然后用赛博朋克的腔调把它说出来。模型不数邻居，也不推坐标。

## 结构

```
crates/core         纯逻辑层：盘面、状态机、布雷与一致性校验（零运行时依赖）
crates/solver       算法层：CSP 精确求解 + 蒙特卡洛概率估算
crates/mcp-server   AI 协议层：把引擎暴露成 MCP 工具
crates/tui          渲染层：ratatui 终端界面，带概率热力图
```

依赖严格单向：`tui`/`mcp-server` → `solver` → `core`。

## 另一个产品：三维状态自测

同一个 workspace 里还住着一个与扫雷无关的东西——一个自测网页。

```
crates/assessment   纯计算：20 题题库、三维打分、报告组装（不依赖 nexus-core）
crates/web          HTTP 层：axum + 一个自包含的内嵌页面
```

```bash
cargo run -p nexus-web      # http://127.0.0.1:8787
```

它遵循和扫雷同一条原则，只是切分点在别处：**Rust 确定性地算出维度向量，
正文从预先写好的语料里组装**。报告因此是可复现的、能被单测断言的，
而且生成耗时在毫秒量级——LLM 逐字写 2500 字要几十秒，那和「三秒内交付」不可能同时成立。

三条产品铁律都有对应的测试盯着，见 `crates/assessment/tests/constitution.rs`：
报告 ≥ 2500 字（遍历全部 27 种档位组合）、交付路径保持纯计算、免责声明必达、不使用临床词汇。

## 当前状态

**扫雷引擎：Phase 1 已完成** —— Workspace、核心数据结构、Trait 定义、106 个待实现的测试骨架。
业务逻辑目前是 `todo!()`，等待 Phase 2 填充。

**测评产品：可用** —— `cargo run -p nexus-web` 就能打开页面走完全流程。

`cargo check` / `cargo clippy -D warnings` / `cargo test` 三绿。

```bash
cargo test --workspace                      # 全绿（未实现的测试被 ignore）
cargo test --workspace -- --ignored --list  # 看 Phase 2 待办清单
```

## 文档

架构规约、类型速查、Phase 2 实现顺序与注意事项，全部在 [`ARCH.md`](./ARCH.md)。
测评层单独在第 6 节。动手写代码之前先读它。
