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

## 当前状态

**Phase 1 已完成**：Workspace、核心数据结构、Trait 定义、106 个待实现的测试骨架。
业务逻辑目前是 `todo!()`，等待 Phase 2 填充。

`cargo check` / `cargo clippy -D warnings` / `cargo test` 三绿。

```bash
cargo test --workspace                      # 全绿（未实现的测试被 ignore）
cargo test --workspace -- --ignored --list  # 看 Phase 2 待办清单
```

## 文档

架构规约、类型速查、Phase 2 实现顺序与注意事项，全部在 [`ARCH.md`](./ARCH.md)。
动手写代码之前先读它。
