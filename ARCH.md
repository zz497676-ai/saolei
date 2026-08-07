# NEXUS-SWEEPER — 架构说明

> AI 原生的 Rust 扫雷引擎。Rust 负责数学，LLM 负责叙事。

本文件是三方协作（Claude Code 定架构 / Codex·Luna 填实现 / Cargo 做裁决）的共同契约。
**修改任何跨 crate 的类型或 Trait 之前，先改这里。**

---

## 1. 分层与依赖方向

```
        ┌───────────────┐        ┌───────────────┐
        │   nexus-tui   │        │   nexus-mcp   │
        │  ratatui 渲染 │        │  MCP / JSON-RPC│
        └───────┬───────┘        └───────┬───────┘
                │                        │
                └───────────┬────────────┘
                            ▼
                   ┌─────────────────┐
                   │  nexus-solver   │   CSP + 蒙特卡洛
                   └────────┬────────┘
                            ▼
                   ┌─────────────────┐
                   │   nexus-core    │   纯逻辑，零运行时依赖
                   └─────────────────┘
```

依赖是**严格单向**的，没有环。`nexus-core` 只依赖 `thiserror`（外加可选的 `serde`）——
不依赖 `tokio`、`ratatui`、`rmcp`，甚至不依赖 `rand`。CI 会用 `cargo tree` 检查这条规则。

| Crate | 包名 | 产物 | 职责 |
|---|---|---|---|
| `crates/core` | `nexus-core` | lib | 盘面、格子、状态机、布雷与校验 |
| `crates/solver` | `nexus-solver` | lib | 约束提取、连通分量分解、精确/采样求解 |
| `crates/mcp-server` | `nexus-mcp` | lib + `nexus-mcp` | MCP 工具接口 |
| `crates/tui` | `nexus-tui` | lib + `nexus-sweeper` | 赛博朋克终端界面 |

Edition 统一 **2021**（不是 2024）。项目不使用任何 2024-only 特性，而 2021 对
LLM 生成的 Rust 代码容错更好，能省掉 `unsafe_op_in_unsafe_fn`、`gen` 关键字一类的无谓返工。

---

## 2. 四条铁律 → 代码落点

这四条不是风格建议，是防止 LLM 写 Rust 时陷入死循环的硬约束。每一条都能在代码里指到具体位置。

### 规约 1：严格的数学逻辑自洽（严禁凭空造雷）

盘面生成或坍缩必须严格落在当前的约束满足解空间内。两道防线：

| 机制 | 位置 |
|---|---|
| 首击延迟布雷：`Ready` 状态下**根本不存在雷**，首次 `Reveal` 才布，并排除点击格及其 8 邻域 | `core::engine::MinesweeperEngine::ensure_mines_placed` + `core::layout::place_mines` |
| 坍缩必须落在解空间内 | `core::layout::Collapser`（trait 在 core，实现在 `solver::collapse::CspCollapser`） |
| **守门员**：任何 layout 被采纳前逐条校验 | `core::layout::MineLayout::validate_against` |

关键点在于**职责倒置**：`nexus-core` 不知道怎么搜索解空间，它只定义 `Collapser` trait；
求解器把候选 layout 交回来，core **再自己校验一遍**才接受。所以即使 solver 写错了，
最坏结果也只是「盘面不再坍缩」，绝不会变成一局自相矛盾的游戏。

写入雷位的唯一入口是 `Board::apply_layout`，其他任何地方都碰不到 `is_mine`。

### 规约 2：求解器双引擎（防 NP-Hard 卡顿）

```
build → simplify → decompose → 每个分量: size <= 20 ? exact : monte_carlo
```

| 步骤 | 位置 |
|---|---|
| 提取约束 | `solver::constraint::build` |
| 子集消去化简 | `solver::constraint::simplify` |
| **连通分量分解（不可跳过）** | `solver::components::decompose` |
| 阈值分流（唯一的判断点） | `solver::monte_carlo::choose_method` |
| 精确枚举 | `solver::exact::enumerate`（`EXACT_THRESHOLD = 20`） |
| 采样估算 | `solver::monte_carlo::estimate` |
| 16ms 预算 | `solver::probability::Budget::default()` |

分解是这条规则的核心。真实盘面的前沿会碎成很多互不影响的小块，
把一个 100 变量的难解问题变成十几个 8 变量的易解问题——不分解就没有 16ms。
性能门禁写在 `crates/solver/tests/budget.rs`。

### 规约 3：避免复杂生命周期陷阱

核心 Trait 与 Struct 一律**不带生命周期参数**：

- 索引句柄而非引用：`CellIdx = usize`，盘面扁平存储，坐标math集中在 `Grid`（`Copy`）。
- 值语义快照：`BoardView` 是 owned 的，可跨线程移动、可放进 `Arc`、可直接序列化。
- 共享用 `Arc`：`SharedCollapser = Arc<Mutex<dyn Collapser>>`，`mcp::ServerState` 同理。
- `Engine` 与 `ProbabilityEngine` 都是**对象安全**的（无泛型方法），可以 `Box<dyn _>`。

### 规约 4：职责分离（Rust 算坐标，LLM 做叙事）

这条由类型系统强制，不靠自觉：

- `Cell` 的 `is_mine` 字段是私有的，只有 `nexus-core` 内部能读。
- `Engine` trait 上**唯一**的盘面访问器是 `fn view(&self) -> BoardView`。
- `BoardView` 里隐藏格一律是 `CellView::Hidden`，无论底下是什么。

于是 solver / mcp / tui **在物理上拿不到雷位**——求解器不作弊不是靠约定，是拿不到数据。

对外的数据契约是 `solver::probability::ProbabilityMap`，序列化后正是：

```json
{ "x": 3, "y": 2, "probability": 1.0, "reason": "must_be_mine" }
```

MCP 层不提供任何需要 LLM 自己数邻居、自己推坐标的工具。`get_hint` 连
`threat_level` 和一句事实性的 `explanation` 都由 Rust 生成好，LLM 只负责配音。

---

## 3. 核心类型速查

### nexus-core

| 类型 | 说明 |
|---|---|
| `Pos { x, y }` / `CellIdx` | 坐标与扁平索引句柄 |
| `Grid` | 宽高 + 索引运算（`idx` / `pos` / `neighbors`），`Board` 与 `BoardView` 共用 |
| `Neighbors` | 最多 8 个邻居的无堆分配容器（Phase 1 已实现） |
| `Cell` | 私有字段：`state` / `is_mine` / `adjacent_mines` |
| `CellView` | 脱敏投影：`Hidden` `Flagged` `Revealed{n}` `Detonated` `Mine` `MisplacedFlag` |
| `Board` | 特权盘面。唯一能读写雷位的类型 |
| `BoardView` | 对外快照。solver/mcp/tui 只能拿到它 |
| `Difficulty` | `BEGINNER` / `INTERMEDIATE` / `EXPERT` + `validate()` |
| `GameState` | `Ready` → `Playing` → `Won` \| `Lost{detonated}` |
| `Action` | `Reveal` / `ToggleFlag` / `Chord` |
| `MoveOutcome` | 这一步**具体改了什么**，调用方无需 diff 两张盘面 |
| `MineLayout` | 值语义雷位掩码 + `validate_against`（规约 1 守门员） |
| `LayoutPolicy` / `CollapseBias` / `Collapser` | 坍缩机制 |
| `Rng64` | SplitMix64。不用 `rand` 是为了**跨平台跨版本可复现** |
| `Engine` | 对象安全的引擎 Trait |

### nexus-solver

| 类型 | 说明 |
|---|---|
| `Constraint` | 「这 N 格里恰好 k 个雷」 |
| `ConstraintSet` | 全部约束 + `frontier` + `isolated` + `mines_left` |
| `Component` | 独立子问题 |
| `SolveMethod` | `Exact` \| `MonteCarlo{samples}` —— 区分「证明」与「估计」 |
| `Reason` | `MustBeMine` `MustBeSafe` `Constrained` `Estimated` `Isolated` `Contradiction` |
| `CellVerdict` / `ProbabilityMap` | 对外结论 |
| `Budget` | `max_micros: 16_000`、`exact_threshold: 20`、`mc_samples`、`seed` |

### nexus-mcp 工具清单

`new_game` · `get_board_state` · `reveal_cell` · `toggle_flag` · `chord` ·
`get_probability_map` · `get_hint`

---

## 4. Phase 2 工作清单（Codex / Luna）

当前状态：**`cargo check` / `clippy -D warnings` / `test` 三绿**，106 个测试标着
`#[ignore]` 等待实现。查看完整待办：

```bash
cargo test --workspace -- --ignored --list
```

### 建议实现顺序

依赖关系决定了顺序——上面没通，下面的测试跑不起来。

| # | 目标 | 文件 | 解锁的测试 |
|---|---|---|---|
| 1 | `Rng64` | `core/src/rng.rs` | `rng::tests::*`（含 SplitMix64 标准向量） |
| 2 | `Grid::idx/pos/contains/neighbors` | `core/src/geometry.rs` | `geometry::tests::*` |
| 3 | `Difficulty::max_mines/validate` | `core/src/game.rs` | `game::tests::*`、`board::tests::*` |
| 4 | `BoardView::hidden_cells/revealed_numbers/frontier/isolated` | `core/src/view.rs` | `view::tests::*` |
| 5 | `MineLayout::*` + `place_mines` | `core/src/layout.rs` | `layout::tests::*`（**规约 1 守门测试**） |
| 6 | `Board::apply_layout/counts/is_cleared/view` | `core/src/board.rs` | `board::tests::*` |
| 7 | 引擎：`reveal`/`flood_reveal`/`toggle_flag`/`chord`/`update_win_state`/`ensure_mines_placed` | `core/src/engine.rs` | `tests/gameplay.rs` 全部 |
| 8 | `constraint::build/simplify` | `solver/src/constraint.rs` | — |
| 9 | `components::decompose` + `local_index` | `solver/src/components.rs` | `components::tests::*` |
| 10 | `exact::enumerate` | `solver/src/exact.rs` | `tests/deduction.rs` 大部分 |
| 11 | `monte_carlo::estimate` | `solver/src/monte_carlo.rs` | `tests/budget.rs` |
| 12 | `CspSolver::analyze` + `ProbabilityMap::headline` | `solver/src/probability.rs` | `tests/deduction.rs` 全部 |
| 13 | `CspCollapser::collapse` | `solver/src/collapse.rs` | `collapse::tests::*` |
| 14 | `maybe_collapse` | `core/src/engine.rs` | — |

Phase 3（MCP）：`protocol::render_row` · `ThreatLevel::from_risk` · `tools::*` ·
`session::analyze` · `main.rs` 接 `rmcp` stdio transport。
Phase 4（TUI）：`theme::heat_color/number_color` · `event::map_key/handle` ·
`app::*` · `widgets::*`。

### 实现时的约定

1. **一次一个函数。** 摘掉对应测试的 `#[ignore]`，跑绿，再动下一个。
2. **不要改签名。** 需要改就先改本文件，并说明为什么。
3. **`#[allow(dead_code)]` 是临时的。** `core/src/cell.rs`、`board.rs`、`engine.rs` 上有几处，
   相应函数实现完就删掉。
4. **不要给 core 加依赖。** 尤其不要加 `rand`——`Rng64` 的可复现性是测试的前提。
5. **别在 `nexus-mcp` 的 `main.rs` 里 `println!`。** stdout 是 MCP 传输通道，日志走 stderr。
6. **`nexus-tui` 不要直接依赖 `crossterm`。** 走 `ratatui::crossterm` 重导出，
   否则迟早撞上 semver 大版本错配，报出诡异的 "expected `Event`, found `Event`"。

---

## 5. 命令

```bash
cargo check --workspace --all-targets          # 类型检查
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace                         # 必须全绿
cargo test --workspace -- --ignored --list     # 待办清单
cargo fmt --all --check
cargo run -p nexus-tui                         # 终端界面（Phase 4 后可用）
cargo run -p nexus-mcp                         # MCP 服务器（Phase 3 后可用）
```

依赖方向自检（CI 里也跑）：

```bash
cargo tree -p nexus-core --edges normal | grep -E "tokio|ratatui|rmcp|crossterm" && exit 1
```
