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
| `crates/assessment` | `nexus-assess` | lib | **测评产品**：题库、打分、报告组装（见第 6 节） |
| `crates/web` | `nexus-web` | lib + `nexus-web` | **测评产品**：HTTP 页面与 JSON API（见第 6 节） |
| `crates/arena` | `nexus-arena` | lib | **MOBA 产品**：确定性 tick 模拟内核（见第 7 节） |
| `crates/arena-content` | `nexus-arena-content` | lib | **MOBA 产品**：TOML 内容包与校验（见第 7 节） |
| `crates/arena-tui` | `nexus-arena-tui` | lib + `arena` | **MOBA 产品**：终端客户端（见第 7 节） |

后五个 crate 分属另外两个产品域，与扫雷引擎**没有任何依赖关系**。三个域共享 workspace，
不共享类型系统。第 6 节与第 7 节说明这条边界为什么必须存在。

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
cargo run -p nexus-web                         # 测评页面（现在就能跑）
```

依赖方向自检（CI 里也跑）：

```bash
cargo tree -p nexus-core --edges normal | grep -E "tokio|ratatui|rmcp|crossterm" && exit 1
```

---

## 6. 测评层（`nexus-assess` / `nexus-web`）

源自 RFC-2026-XHS-001。这是一个与扫雷无关的产品：二十道自测题 → 三维打分 → 一份两千五百字以上的结构化报告 → 一个自包含的网页。

### 6.1 分层

```
                   ┌─────────────────┐
                   │    nexus-web    │   axum · 内嵌 HTML · JSON API
                   └────────┬────────┘
                            ▼
                   ┌─────────────────┐
                   │  nexus-assess   │   纯计算：题库 · 打分 · 语料组装
                   └─────────────────┘
```

`nexus-assess` 只依赖 `serde` 与 `thiserror`，**不依赖 `nexus-core`**。
两个产品域共用一个 workspace 是为了省一套 CI 与发布流程，不是为了共享类型——
一旦有人在两边之间连一条依赖，第 1 节那条「严格单向、无环」的叙事就同时失效了。
`async` 从 `nexus-web` 开始，到 `nexus-web` 结束。

### 6.2 三条铁律 → 代码落点

| 铁律 | 落点 |
|---|---|
| 报告 ≥ 2500 字 | `report::AssessmentReport::char_count` + `tests/constitution.rs::every_band_combination_meets_the_length_floor`（遍历全部 27 种档位组合） |
| 交付延迟预算 | `tests/constitution.rs::delivery_stays_far_inside_the_budget`（实测每份 < 1ms，RFC 预算 3000ms） |
| 免责声明必达 | `compliance::Disclaimer` 是 `AssessmentReport` 的**必填字段**，不是 `Option` |
| 不作健康宣称 | `compliance::BANNED_TERMS` + 对全文与题库的扫描测试 |
| 禁用 `panic!` / `.unwrap()` | 两个 crate 的 `lib.rs` 顶部 `#![deny(clippy::unwrap_used, expect_used, panic, indexing_slicing)]` |

注意最后一条：根 `Cargo.toml` 的 `unsafe_code = "forbid"` 已覆盖 `unsafe`，
但 `clippy::all` **不含** `unwrap_used` 一族（它们在 `restriction` 组，默认关闭），
所以这三条必须显式打开。只在新 crate 上开——老四个 crate 的测试骨架大量使用 `unwrap`。

### 6.3 关键设计决策

**报告是「组装」出来的，不是「生成」出来的。**
LLM 逐字写 2500 汉字需要几十秒，所以「AI 生成正文」与「三秒内交付」不可能同时成立。
解法与第 2 节规约 4 同源：Rust 确定性地算出维度向量，正文从 `corpus.rs` 里预先写好的语料中选取拼装。
于是交付路径是纯计算，结果可复现、可断言、可单测。
若要引入 LLM 润色，它只能作为**异步装饰器**挂在确定性报告已经交付之后，绝不进入交付路径。

**`AssessmentEngine` 是同步的。**
引擎没有 await 点。标成 `async` 会把 `async_trait` 的装箱和运行时传染性带进本该零依赖的一层，
更糟的是它会公开一个「这里可以塞网络调用」的接缝——而那正是延迟预算要防的事。
Trait 保持同步、对象安全、无生命周期参数，与 `nexus_core::Engine` 同构。

**校验在边界完成一次。**
`AnswerSheet::try_new` 是构造答卷的唯一入口，拒绝题数不符、未知题号、重复作答与选项越界，
并在错误里指名具体题号。这是规约 1 那个守门员模式（`MineLayout::validate_against`）的同一招：
边界校验一次，核心此后无需再防御，也就不需要任何会 panic 的路径。

**打分只在服务端。**
`UserAnswer` 只携带 `{ question_id, choice_index }`——没有 score，没有 dimension。
权重与阈值全部留在 `nexus-assess` 内，客户端无法为自己指定分数（`tests/api.rs` 有对应断言）。

**语料按「差值」而非「档位三元组」索引。**
维度间的交互文案键是 `(Pair, Relation)` 共 9 段，而不是 27 种档位组合。
「情绪明显高于精力」是一个有意义的模式；穷举 27 个绝对档位只会写出 27 段近似重复的话。

### 6.4 类型速查

| 类型 | 说明 |
|---|---|
| `Dimension` / `Band` / `Relation` | 情绪·社交·精力 / 偏低·中等·偏高 / 领先·相当·落后（阈值 15 分） |
| `Question` / `Choice` / `QUESTIONS` | 静态题库，20 题，选项权重 `0..=3`，题目→维度映射的唯一来源 |
| `UserAnswer` / `AnswerSheet` | 原始作答 / 受校验的答卷（守门员） |
| `DimensionScores` | 三轴 `0..=100`，整数运算，无浮点无随机 |
| `Archetype` | 27 种档位组合 → 27 个互不相同的命名画像 |
| `ReportSection` / `ActionItem` / `Horizon` | 结构化正文 / 行动项 / 今天·本周·本月 |
| `AssessmentReport` | 报告本体。`to_markdown()` 是一种渲染，不是存储形态 |
| `AssessmentError` | 结构化错误。**刻意不叫 `EngineError`**——那个名字属于 `nexus-core` |
| `AssessmentEngine` / `RuleBasedEngine` | 同步、对象安全的引擎契约与参考实现 |

### 6.5 HTTP 接口

| 方法 | 路径 | 说明 |
|---|---|---|
| `GET` | `/` | 页面本体。`include_str!` 内嵌，无外部资源、无构建步骤 |
| `GET` | `/api/questions` | 题库 + 三轴说明 + 免责声明 |
| `POST` | `/api/report` | `{ answers: [...] }` → 报告 JSON + markdown + 字数。校验失败返回 400 并指明题号 |
| `GET` | `/api/health` | 存活探针 |

环境变量：`NEXUS_WEB_ADDR`（默认 `127.0.0.1:8787`）、`NEXUS_LOG`（默认 `info`）。
与 `nexus-mcp` 不同，这里 stdout 不是传输通道，正常打日志即可。

### 6.6 后续阶段的接缝

Typst / PDF 渲染、支付 Webhook、网盘交付、小红书图文卡片均不在当前范围内。
接缝已经留好：`AssessmentReport` 是结构化数据，在 `to_markdown()` 之外再加 `to_typst()`
是纯增量工作，不需要改动任何既有类型。

---

## 7. MOBA 层（`nexus-arena` / `nexus-arena-content` / `nexus-arena-tui`）

代号 **NEXUS ARENA**：一个原创的 1v1 MOBA。玩法机制（推塔、兵线、技能、装备、经济）
是通用的，可以照着做；英雄名、台词、美术一律原创。英雄与装备全部数据驱动，
仓库里那份只是默认内容。

### 7.1 分层

```
                   ┌──────────────────────┐
                   │   nexus-arena-tui    │   ratatui · 定步长主循环
                   └──────────┬───────────┘
                              ▼
                   ┌──────────────────────┐
                   │ nexus-arena-content  │   TOML 解析 · 校验 · 内置内容
                   └──────────┬───────────┘
                              ▼
                   ┌──────────────────────┐
                   │     nexus-arena      │   纯模拟，零运行时依赖
                   └──────────────────────┘
```

`nexus-arena` 只依赖 `thiserror` 与 `serde`——**不认识 TOML，也不认识终端**。
CI 里有一条与 `nexus-core` 同款的 `cargo tree` 检查盯着这件事。
它同样**不依赖 `nexus-core`**：三个产品域共享 workspace，不共享类型系统。

### 7.2 八条设计决策

这些不是风格偏好。每一条都对应一个具体的、会真的发生的失败，且都能在代码里指到位置。

#### 决策 1：实体表是只追加的槽表，不是 `HashMap`

`std` 的 `HashMap` 每进程换一次哈希种子，遍历顺序在两次运行之间就不一样。
「同 seed + 同指令 = 同结果」当场失效。

`World::units` 是只追加的 `Vec`，`UnitId` 就是下标：查找 O(1)，遍历顺序由构造保证。
`World::alive` 是**升序**的存活 id 列表，这条升序是别处若干不变量的地基
（伤害结算顺序、RNG 抽取顺序）。删除走 `retain`（保序），
**复活必须二分插入**——`push` 会让遍历顺序取决于谁先死过。

槽位**永不回收**，于是「死亡是一种状态，不是一次移除」：英雄原地重置复活，
小兵留成尸体，`UnitId` 整局有效。Bot 的目标锁、界面的镜头、在飞的弹道因此都不会失效。

根目录 `clippy.toml` 用 `disallowed-types` 把 `HashMap`/`HashSet` 全 workspace 禁掉了。

#### 决策 2：`alive` 成员资格不是存活判定

死亡在写段当场生效，`alive` 在 tick 末尾才压缩。**两者之间**，本 tick 刚死的单位
仍在 `alive` 里。所以「谁能拿经验 / 谁能被选中」一律查 `Unit::is_alive()`，
绝不查 `alive` 成员资格——否则本 tick 先死的英雄会躺在尸体上分走旁边小兵的经验。

#### 决策 3：定点整数，微单位，带残余累加器

1 格 = 1_000_000 µu，坐标 `i32`，中间乘积 `i64`，扇形判定 `i128`，百分比走千分数。

整数除法会截断。近轴向移动时 `Δ * speed / distance` 的次轴分量每 tick 都截断成 0，
单位永远走不到。`Unit::residual` 把每 tick 的余数带进下一 tick，于是必然进位。
残余绑定在一对特定的 `(Δ, distance)` 上，**换移动目标必须清零**。

不用浮点的真正理由不是「浮点不确定」——IEEE 754 的四则与 `sqrt` 在 Rust 里跨平台是确定的。
真正的风险是 `sin`/`cos`/`atan2`/`powf` 这类 libm 函数不保证逐位一致，
外加长局累积舍入让状态哈希变脆。`crates/arena` 上开了 `clippy::float_arithmetic`。

命中判定**全程不开方**：射程比平方距离，扇形比点乘的平方，弹道用点到线段的平方距离。
`isqrt` 只出现在移动归一化（舍入被残余吸收）与界面显示两处。

扇形的不等式**必须分段**。条件是 `cos α ≥ cos θ`；平方两侧只在同号时保序：

- `cos θ ≥ 0`（张角 ≤ 180°）：右侧非负，故 `dot` 必须非负，平方不翻转。
- `cos θ < 0`（张角 > 180°）：`dot ≥ 0` 必中；`dot < 0` 时两侧同负，**平方翻转不等号**。

一句 `dot > 0 && dot² ≥ …` 会把广角技能背后本该命中的目标全部漏掉。

#### 决策 4：每个 tick 是「读 → 算 → 写」

槽表的直接后果是 `&mut units[a]` 与 `&mut units[b]` 不能共存，而战斗恰好需要
（A 打 B、B 反伤 A、A 吸血）。`split_at_mut` 能绕过 `a != b`，
但**自我治疗 / 自我施法 / 反伤打到自己**时 `a == b`，它直接 panic——
而这个 crate 同时禁了 `panic` 和 `unsafe`。

所以读段只持 `&World` 并产出 `Mutation`，写段逐条 `get_mut` 应用。
额外收益：`a == b` 天然成立；结算顺序 = 入队顺序 = `alive` 顺序，确定性由构造保证；
「同 tick 互相击杀」有明确语义；伤害计算成为纯函数，测试不需要构造 `World`。

七个阶段，顺序本身是契约：推进时间 → 维护（buff 过期、DoT、回复、复活、收入、出兵）
→ 读算 → 写 → 视野 → 压缩 `alive` → 判定胜负。

#### 决策 5：`Mutation` 里没有 `Kill`

5 血小兵在同一 tick 被英雄和塔同时命中会产生两条 `Damage`。
若「击杀」可以入队，赏金和击杀事件会发两次。

在写段加一句 `if target.is_alive()` 能挡住，但那是防御，需要在每一个未来的调用点被记得。
改成**让击杀根本不可表达**：写段丢弃打向死人的伤害，并检测
`hp > 0 → hp <= 0` 这**一次**跃迁，赏金、经验、连杀、事件全挂在它上面。
第二次伤害自然变成无事发生——不是被拦住，是没有状态可改了。

#### 决策 6：破局哈希不含 tick

`tie_key(seed, attacker, candidate)`。**签名里没有 tick**：混进 tick 会让两个完全对称的
候选目标每 tick 换一次排序，塔于是每 tick 换靶、前摇无限重置、一炮都打不出来。
散开集火的效果来自 `attacker`，从来不来自 tick。

再加引擎级目标黏性：锁定后保持到目标死亡、出射程或自身被打断。

`Rng64` 是有状态的，抽取会影响后续全部结果，因此只保留三处：暴击、出兵抖动、野怪刷新。

#### 决策 7：数值公式整体可换，分两层

**数据层**决定「按什么缩放」：`DamageSpec` 带 AD / AP / 目标最大生命 / 目标已损生命
等系数，所以「按最大生命 8% 造成法术伤害」是 TOML 写得出来的。
**模型层**决定「怎么减伤」：`Formulas` trait 管穿透、护甲、暴击、冷却、成长。

这是两个正交的轴。`mitigate(raw, armor)` 那种签名把它们合并了，
既表达不了穿透，也表达不了百分比生命伤害。

所有中间乘积走 `i64`，最后饱和回 `i32`——debug 构建下整数溢出是 panic，
而 `cargo test` 正是 debug，一个高数值 Mod 会把测试打成崩溃而不是错误结果。

#### 决策 8：迷雾有记忆，且投影层唯一

`WorldView` 是 `nexus-arena` 对外**唯一**的盘面投影。`bot::decide` 的签名是
`&WorldView`，它拿不到 `&World`——所以「Bot 不作弊」是签名保证的，不是自觉。

视野只给当前 tick 会让 Bot 在草丛边缘抽搐：目标一进草就丢，一出来就重新锁。
`WorldView` 因此带两张表：`visible` 与 `remembered`（最后已知位置）。
记忆放在 view 层而不是 Bot 内部，因为界面也要画那个灰色残影。

`view_into` 复用缓冲区。这在 release 下只值几十毫秒，但 `cargo test` 跑 debug，
逐 tick 分配在那里会放大 20–50 倍。

### 7.3 类型速查

| 类型 | 说明 |
|---|---|
| `Vec2` / `UU` / `Tick` | 微单位坐标 / 1 格 = 1e6 µu / 20 tick 一秒 |
| `Hasher64` | 手写 SplitMix64，显式小端喂入。**不用 `std::hash`** |
| `Rng64` / `tie_key` | 有状态 PRNG / 无状态破局哈希（不含 tick） |
| `Stats` / `Growth` | 全整数属性块（千分数百分比）/ 每级成长 |
| `Formulas` / `ConfigurableFormulas` | 可换的数值模型；`model_id` 进回放指纹 |
| `DamageSpec` / `DamageInput` | 缩放来源（数据）/ 减伤上下文（模型） |
| `UnitId` / `Unit` / `LifeState` | 槽表下标 / 特权实体 / 死亡是状态 |
| `Buff` / `StackPolicy` / `ChannelState` | 效果 / 同名合并策略 / 吟唱与打断 |
| `Mutation` | 写段唯一的状态变更表达。**没有 `Kill`** |
| `World` / `WorldView` | 特权状态 / 脱敏投影（`visible` + `remembered`） |
| `Command` / `MatchEvent` | 意图（持久令，非事件队列）/ 引擎的回报 |
| `RuleSet` / `Escalation` / `BotTuning` | 地图与节奏 / 终局升级 / Bot 难度旋钮 |
| `SimFingerprint` | `content_hash` + `formulas_id` + `tick_ms` + `engine_version` |
| `ArenaError` | **刻意不叫 `EngineError`**——那名字属于 `nexus-core` |

### 7.4 内容包

四个 TOML：`heroes.toml` · `items.toml` · `rules.toml` · `formulas.toml`，
用 `include_str!` 内嵌（同 `crates/web/src/routes.rs:22`）。
`NEXUS_ARENA_CONTENT=<目录>` 可**逐文件**覆盖——只想换一个护甲模型时，
丢一个 `formulas.toml` 进去就够了，不必复制另外三个。

`ContentPack::try_new` 是唯一入口，一次拒绝并指名 id：

- id 重复、悬空引用、数值越界（`stats::limits`）
- **合成树成环**：迭代式三色 DFS。递归 DFS 在畸形内容上正好会栈溢出，
  而那正是这个 crate 禁 panic 的原因
- **刷钱配方**：成品价 ≥ 子件价之和，且退款率 < 1000‰
- **面板倒退**：默认拒绝，`allow_stat_downgrade = true` 显式豁免。
  「让渡面板换强被动」是正当设计，但意图必须写下来。这条必须排在成环检测**之后**
- 通过后按 id 规范化排序，再对**结构体**求哈希

指纹对结构体而不是文件字节求值：CRLF 检出、加一行注释、调换两个 key 的书写顺序
都会改变字节却不改变行为，而那些都不该让跨机器回放被拒。

### 7.5 Phase 2 / 4 工作清单

`nexus-arena` 的 `hash` / `rng` / `geometry` 三个模块**已实现**——它们编码的是精确算法
（分段扇形不等式、残余累加器、投影排序、小端哈希），留成 `todo!()` 会被重新推导，
而重新推导大概率会重现那些算法本来就要避免的 bug。其余是带 `todo!()` 的类型骨架。

```bash
cargo test --workspace -- --ignored --list   # 完整待办
```

建议顺序（上面没通，下面跑不起来）：

| # | 目标 | 文件 |
|---|---|---|
| 1 | `Stats::sanitized` · `Buff::total_modifier` · `merge_buff` | `stats.rs` · `buff.rs` |
| 2 | `ConfigurableFormulas` 全部方法 · `assemble_raw_damage` | `formulas.rs` |
| 3 | `Unit::set_move_target` / `step_toward_target` / `effective_stats` | `unit.rs` |
| 4 | `Inventory::plan_purchase`（多重集）· `apply_purchase` | `item.rs` |
| 5 | `RuleSet` 的四个查询 · `HeroDef` 的两个 | `rules.rs` · `hero.rs` |
| 6 | `World` 的 `spawn` / `mark_alive` / `compact_alive` / `state_hash` | `world.rs` |
| 7 | `apply_mutations` + `resolve_death` | `mutation.rs` |
| 8 | `view_into` + `TeamMemory::observe` | `view.rs` · `world.rs` |
| 9 | `combat` 全部 | `combat.rs` |
| 10 | `wave` · `economy` | `wave.rs` · `economy.rs` |
| 11 | `Simulation::new` + 七阶段 `step` | `sim.rs` |
| 12 | `bot::decide` 状态机 | `bot.rs` |
| 13 | `Replay` + `SimFingerprint::check` | `replay.rs` |
| 14 | `ContentPack::try_new` 与三个校验函数 | `arena-content/src/lib.rs` |
| 15 | Phase 4：`input` · `render` · `app` 主循环 | `arena-tui/src/*` |

`crates/arena/tests/match_ends.rs` 是「能打完一局」的完成定义：
它同时验证兵线、经济、AI、推塔与胜利条件真的接通了。
它的循环有 tick 上限，所以僵局是**断言失败**而不是 CI 挂住——
默认规则下终局靠超级兵与塔停回复推动，那是强趋势而非定理。

### 7.6 实现时的约定

1. **一次一个函数。** 摘掉对应测试的 `#[ignore]`，跑绿，再动下一个。
2. **不要改签名。** 需要改就先改本节，并说明为什么。
3. **不要给 `nexus-arena` 加依赖。** 尤其不要加 `toml`——解析属于内容层。
4. **不要在 `nexus-arena` 里写 `HashMap`、浮点运算或 `std::hash`。** 三者都有 lint 盯着。
5. **`#[allow(dead_code)]` 是临时的。** `sim.rs`、`world.rs`、`arena-tui` 上有几处，
   相应函数实现完就删掉。
6. **`nexus-arena-tui` 不要直接依赖 `crossterm`。** 走 `ratatui::crossterm` 重导出，
   理由与第 4 节第 6 条相同。
7. **界面不做游戏判断。** 命中、射程、买不买得起全由内核裁决，经 `MatchEvent` 回报。
