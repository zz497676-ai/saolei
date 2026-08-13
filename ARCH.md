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

后两个 crate 属于另一个产品域，与扫雷引擎**没有任何依赖关系**。它们共享 workspace，
不共享类型系统。第 6 节说明这条边界为什么必须存在。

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

## 7. 个人站（`nexus-site` / `nexus-site-cli`）

第三条产品线，和前两条都没有依赖关系：一个人的博客。
`content/` 里的 Markdown 进去，`dist/` 里一棵自包含的 HTML 树出来，GitHub Pages 免费托管。

它的切分点与前两条同源，只是位置不同：

| 产品 | Rust 负责 | 另一边负责 |
|---|---|---|
| 扫雷 | 数学 | LLM 叙事 |
| 自测 | 维度向量 | 预写语料 |
| **个人站** | **结构** | **人写内容** |

凡是能被检查的——日期、slug、链接目标、排序、转义、部署前缀——都是一个类型或一条测试；
剩下的是作者自己的 Markdown，而且随时能带走。

### 7.1 分层

```
                   ┌──────────────────┐
                   │  nexus-site-cli  │   读 content/ · 写 dist/ · axum 预览
                   └────────┬─────────┘
                            ▼
                   ┌──────────────────┐
                   │    nexus-site    │   纯计算：解析 · 渲染 · 索引
                   └──────────────────┘
```

`nexus-site` **一次文件系统调用都没有**：收 `SourceDoc` 值，还 `RenderedSite` 值。
所以 `crates/site/tests/constitution.rs` 能用内存 fixture 跑通整条流水线——
不需要 tempdir，正如 `nexus-web` 的测试不需要绑端口。CI 用 `cargo tree` 守这条线。

依赖只有两个：`thiserror` 和 `pulldown-cmark`。

**关于那一个外部 crate。** CommonMark 有几千条边角规则，手写不现实，而这个站是拿来写长文的。
`pulldown-cmark` 是确定性纯函数，不破坏可复现性，所以破例。除它之外——日期、front matter、
slug、HTML 转义、百分号编解码、命令行参数——**全部手写**，理由与 `Rng64` 不用 `rand` 完全一样：
固定的实现才是可复现的实现。`markdown.rs` 是唯一 `use pulldown_cmark` 的文件。

`nexus-site-cli` 那边：`axum` + `tokio`（只为预览）、`tracing`。没有 `clap`——
三个子命令四个参数不值 30 个传递依赖，而且 `Cli::parse_from` 写成纯函数就能单测。
也没有 `notify`，理由见 7.3 铁律 3。

### 7.2 四条铁律 → 代码落点

| 铁律 | 落点 | 测试 |
|---|---|---|
| **1. 零成本部署** | 产物是 `RenderedSite`（`BTreeMap<OutputPath, Vec<u8>>`），没有任何需要进程的东西 | `the_product_is_a_tree_of_static_files` |
| —— 免费托管的前缀 | `config::BasePath` + `route::Route::href`：**唯一**能造链接的地方 | `every_internal_link_carries_the_deployment_prefix` |
| **2. 页面自包含** | `theme::STYLESHEET` 与 `theme::FAVICON` 内联进每个页面；`render::layout::document` 是唯一发 `<html>` 的函数 | `every_page_is_self_contained` |
| **3. 构建可复现** | `Renderer` 同步、对象安全、无生命周期参数；全程 `BTreeMap` 与显式排序，无时钟无随机 | `the_build_is_byte_reproducible`、`the_order_documents_arrive_in_does_not_matter` |
| —— 构建预算 | 50 篇整站构建 < 100ms | `a_fifty_post_corpus_builds_well_inside_the_budget` |
| **4. 内容能带走** | `content/` 是纯 Markdown；`SourceDoc` 值语义，解析器只读 | `the_parser_never_rewrites_the_source` |
| **守门员** | `content::SiteContent::try_new` 是唯一入口，错误指名文件与行号 | `every_authoring_mistake_names_the_file_it_is_in` |
| 禁用 `panic!` / `.unwrap()` | 两个新 crate 的 `lib.rs` 顶部 `#![deny(clippy::unwrap_used, expect_used, panic, indexing_slicing)]` | 编译器 |

最后一条沿用第 6.2 节的先例：只在新 crate 上开，老四个 crate 的测试骨架大量使用 `unwrap`。
注意 `clippy::todo` **没有**打开——Phase 1 的骨架全是 `todo!()`，待办清单清空之后再开。

### 7.3 关键设计决策

**「自由」在这里的意思是不花钱。**
产物是静态文件，公开仓库的 Pages 托管免费，CI 在免费额度内。没有服务器要续费，
没有数据库要备份，没有第三方会在某天变成付费套餐。

代价只有一条，但很尖锐：项目站点的地址是 `https://<用户名>.github.io/<仓库名>/`，
所有根相对链接都必须带 `/<仓库名>/` 前缀，否则**整站一起 404**。
这种细节写的那天没问题，半年后必然出错——所以它是个类型。`BasePath` 构造时归一化，
`Route::href` 是唯一被允许产出链接的函数，渲染层想手写一个裸的 `/posts/…` 得特意绕路。

**一个页面，三种写法。**
`route.rs` 是这套设计的核心，因为同一个页面在三个地方有三种拼法，写错任何一对都会坏：

| | `Route::output_path` | `Route::authored_href` | `Route::href(base)` |
|---|---|---|---|
| 是什么 | 磁盘上的文件 | 作者在 Markdown 里手写的链接 | 渲染器产出的链接 |
| `Post("hello")` | `posts/hello/index.html` | `/posts/hello/` | `/saolei/posts/hello/` |
| `Tag("随笔")` | `tags/随笔/index.html` | `/tags/随笔/` | `/saolei/tags/%E9%9A%8F%E7%AC%94/` |

注意 `Tag` 那一行的不对称：输出路径是目录名，保留原字；href 是 URL，百分号编码。
搞反了就是中文标签页 404 的经典死法。三者由同一个枚举算出，所以不可能各自漂移，
`every_internal_link_resolves_to_a_real_page` 因此是在验证一个设计上已经成立的性质。

**Slug 允许 Unicode。**
显而易见的规则是 `[a-z0-9-]`，但这里是中文博客——「随笔」应该拿到 `/tags/随笔/`，
不是 `/tags/tag-3/`。所以 `Slug` 按**安全性**拒绝而不是按字母表：不许有分隔符、
不许有点段、不许有必须转义才能过路径的字符。剩下的一律放行，出 href 时精确编码一次。

**front matter 是手写解析器。**
字段集合是封闭的（文章六个键，`site.toml` 五个）。通用 TOML 会带来日期、整数、浮点、
表、表数组、多行字符串——下游一个都消费不了——换来一个依赖和更差的报错。
更差的报错才是关键：守门员的承诺是「失败时指名文件**和行号**」，八十行解析器是兑现它的方式。
数组因此只支持单行，正是为了让行号永远精确。`site.toml` 复用同一个解析器，一套语法两个调用点。

**预览服务器每次请求重建整站。**
听起来浪费，实际是个位数毫秒（预算测试压着 50 篇 < 100ms）。换来的是整整一类 bug 的消失：
没有缓存要失效，没有防抖窗口，没有「编辑器写临时文件绕过了监听」，没有重命名后的残留页面，
也没有 `notify` 这个每个平台一套实现的依赖。存盘、刷新、看见。
附带好处是预览走的就是真实构建路径，会让 CI 红的错误当场就红。

**报错必须指名现场。**
`SiteError` 的每个变体都带文件名，front matter 相关的还带行号。
构建挂了要能直接打开对应的文章、跳到对应的行——「invalid input」等于让作者二分自己的博客。
刻意不叫 `EngineError`：那个名字属于 `nexus-core`，理由同 6.3 节 `AssessmentError`。

**草稿先校验，后丢弃。**
`draft = true` 的文章照样完整解析和校验，只在渲染前被剔除。所以写坏的草稿在动笔那天报错，
而不是发布那天。指向草稿的站内链接同样算断链——那个页面不会被产出，链接就是坏的。

**输出目录有个守卫。**
`build` 会清空 `--out`。清空一个打错的路径是不可恢复的，所以非空目录必须含有 `.nojekyll`
（每次构建都会写）才允许清空，否则 `UnsafeOutputDir`。这是全套代码里唯一一个
「缺了它就会造成不可挽回后果」的检查。

### 7.4 类型速查

#### nexus-site

| 模块 | 类型 | 说明 |
|---|---|---|
| `source` | `DocPath` / `SourceDoc` | 受校验的相对路径（拒绝 `..`、绝对路径、反斜杠）+ 未解析原文 |
| `date` | `Date` | 手写。严格 `YYYY-MM-DD`，闰年校验，字段序即 `Ord` 序 |
| `slug` | `Slug` / `Tag` | 安全的 URL 段（允许 Unicode）；`Tag` 分开保存 label 与 slug |
| `frontmatter` | `Table` / `Entry` / `Value` / `Document` | 手写解析器，`Value` 三态：字符串 / 字符串数组 / 布尔 |
| `markdown` | `render` / `link_targets` / `to_plain_text` | 唯一接触 `pulldown-cmark` 的模块 |
| `post` | `FrontMatter` / `Post` | 必填 `title` `date`；阅读时长按 CJK 300 字·英文 200 词/分 |
| `content` | `SiteContent` / `TagGroup` / `YearGroup` | **守门员** + 三个显式排序的索引 |
| `config` | `SiteConfig` / `BasePath` | 站点设置；`BasePath` 是铁律 1 的落点 |
| `route` | `Route` / `OutputPath` | 页面枚举与三种拼法（见 7.3） |
| `theme` | `PALETTE` / `STYLESHEET` / `FAVICON` | 移植自 `tui/theme.rs` 的色板。**Phase 1 已写全** |
| `html` | `escape_text` / `escape_attribute` / `encode_path_segment` | 三个上下文，不可互换 |
| `render` | `Renderer` / `DefaultRenderer` / `RenderedSite` | 对外契约 |
| `render::layout` | `PageShell` / `document` / `nav` / `entry` … | 页面外壳与共享片段 |
| `render::pages` | `home` / `post` / `tags` / `tag` / `archive` / `not_found` | 六种页面 |
| `error` | `SiteError` | 结构化错误。**Phase 1 已写全** |

#### nexus-site-cli

| 模块 | 说明 |
|---|---|
| `cli` | 手写参数解析。**Phase 1 已写全**：`parse_from` / `Command::parse` / `USAGE` |
| `load` | 递归读 `content/`，字典序，跳过点文件 |
| `build` | `run` / `check` / `write_site` / `ensure_safe_to_clear` |
| `serve` | axum 预览、请求路径→输出路径、百分号解码 |
| `error` | `CliError`。**Phase 1 已写全** |
| `testing` | `Scratch` 临时目录。**Phase 1 已写全**（测试跑不起来就没法填实现） |

### 7.5 产物与命令

```
dist/
  index.html               文章列表，日期倒序
  posts/<slug>/index.html  单篇
  tags/index.html          标签总览
  tags/<tag>/index.html    单标签
  archive/index.html       按年归档
  404.html                 GitHub Pages 自动使用
  .nojekyll                挡住 Jekyll，兼作输出目录的身份标记
```

```bash
cargo run -p nexus-site-cli -- serve                      # 本地预览 127.0.0.1:8788
cargo run -p nexus-site-cli -- build --base-path /saolei/ # 构建到 dist/
cargo run -p nexus-site-cli -- check                      # 只校验，CI 用
```

`.github/workflows/pages.yml` 负责发布。**它现在只留了 `workflow_dispatch` 手动触发**——
`build` 还是 `todo!()`，自动触发会让 main 每次都红。待办清单清空后，把里面 `push:` 那一段
和 `ci.yml` 里 `Content validates` 那一步一起取消注释。

首次部署还需要在仓库的 Settings → Pages 里把 Source 设成 GitHub Actions。

### 7.6 Phase 2 工作清单

依赖关系决定顺序，上面没通下面跑不起来。

| # | 目标 | 文件 |
|---|---|---|
| 1 | `Date::new` / `parse` / `is_leap_year` / `days_in_month` / 两种格式化 | `site/src/date.rs` |
| 2 | `Slug::parse` / `normalise` / `from_file_stem`、`Tag::new` | `site/src/slug.rs` |
| 3 | `DocPath::parse` 及其四个查询 | `site/src/source.rs` |
| 4 | `escape_text` / `escape_attribute` / `encode_path_segment` | `site/src/html.rs` |
| 5 | `frontmatter::split` / `parse_table` + `Table` 的取值方法（**行号必须精确**） | `site/src/frontmatter.rs` |
| 6 | `markdown::render` / `link_targets` / `to_plain_text` | `site/src/markdown.rs` |
| 7 | `BasePath::parse` / `join`、`SiteConfig::parse` | `site/src/config.rs` |
| 8 | `OutputPath::parse`、`Route` 的三种拼法 | `site/src/route.rs` |
| 9 | `Post::from_source` / `excerpt`、`reading_minutes` | `site/src/post.rs` |
| 10 | `SiteContent::try_new`（**守门员**）+ 索引 + `routes` | `site/src/content.rs` |
| 11 | `RenderedSite` 的增删查、`layout::*` | `site/src/render/{mod,layout}.rs` |
| 12 | `pages::*`、`DefaultRenderer::render` | `site/src/render/{pages,mod}.rs` |
| 13 | `load::*`、`build::*` | `site-cli/src/{load,build}.rs` |
| 14 | `serve::*`、`main::dispatch` | `site-cli/src/{serve,main}.rs` |

第 1~10 步跑完，`crates/site` 的单测应该全绿；第 12 步跑完，`constitution.rs` 全绿；
第 13 步跑完，`cargo run -p nexus-site-cli -- build` 就能吐出 `dist/`。

`cli::parse_from` 与 `Command::parse` **Phase 1 已经写完并且测试全绿**——它们是纯函数，
而且 `--help` 得先能用，否则骨架连自我介绍都做不到。

实现时的约定与第 4 节那六条相同：一次一个函数、不改签名（要改先改本文件）、
`#[allow(dead_code)]` 是临时的（`markdown.rs::options` 上有一处）、不给 `nexus-site` 加依赖。

### 7.7 后续阶段的接缝

RSS/Atom、sitemap、关于页、项目展示页、评论、搜索、分页、代码高亮**都不在当前范围**，
但接缝已经留好，而且都是纯增量：

| 想加什么 | 怎么加 |
|---|---|
| 关于页 / 项目页 | `Route` 加一个变量，编译器会指出每一处需要新分支的 `match` |
| RSS / sitemap | `render::pages` 加一个函数；`RenderedSite` 本来就装任意字节，不限于 HTML |
| 换主题 | 再实现一个 `Renderer`；`DefaultRenderer` 是 unit struct，没有开关要改 |
| 代码高亮 | `markdown.rs` 里给 `CodeBlock` 事件加一层处理。代价是 `syntect` 那套语法与主题文件 |
| 分页 | `pages::home` 内部的事，`Route::Home` 变成带页码的变量 |
| 自定义域名 | `base_path` 改回 `/`，删掉 CI 里的 `--base-path` |

不在范围内但值得先说清的一条：**LLM 不进构建路径**。
和 6.3 节同源——构建必须是纯计算才可复现、才免费、才能在预览里每次请求跑一遍。
真要用模型润色，它只能是离线的写作辅助，产出照样是签进仓库的 Markdown。
