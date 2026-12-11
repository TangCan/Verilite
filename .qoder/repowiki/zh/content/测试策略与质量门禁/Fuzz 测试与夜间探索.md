# Fuzz 测试与夜间探索

<cite>
**本文引用的文件**
- [verilite-tests/src/bin/fuzz.rs](file://verilite-tests/src/bin/fuzz.rs)
- [verilite-tests/Cargo.toml](file://verilite-tests/Cargo.toml)
- [.github/workflows/ci.yml](file://.github/workflows/ci.yml)
- [.github/workflows/nightly-fuzz.yml](file://.github/workflows/nightly-fuzz.yml)
</cite>

## 目录

1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能注意事项](#性能注意事项)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：命令行示例与期望输出](#附录命令行示例与期望输出)

## 引言

本文件聚焦 `verilite-tests` 包中的黑盒 Fuzz 驱动程序，说明其双目标设计、随机数生成机制、解析器与图形编辑器输入维度、CI 集成方式以及崩溃定位工作流。读者无需掌握全部实现细节，即可理解如何通过命令行触发 fuzz、如何利用种子保证复现，以及如何从 nightly CI 的产物中定位最小复现实例。

Fuzz 驱动的目标不是生成最优覆盖率，而是在有限时间内尽可能暴露 Verilog 前端解析器和图形编辑器的健壮性问题。它同时覆盖“原始字节”和“结构化图编辑操作”两类路径。

[本节不直接分析具体代码文件，未列出节级来源]

## 项目结构

`fuzz` 以 `verilite-tests` crate 的可执行程序形式存在。相关构建配置位于该包的 `Cargo.toml`，运行时行为集中在 `src/bin/fuzz.rs`，调度由 `.github/workflows` 下的两个 GitHub Actions 流程完成。

```mermaid
graph TB
    Fuzz["可执行文件<br/>target/release/fuzz"]
    Config["参数解析<br/>seed / seconds / iterations / target"]
    Parser["解析器路径<br/>随机字节与种子插入"]
    Graph["图形编辑器路径<br/>节点 / 连线 / 删除 / 属性 / 撤销"]
    CoreParser["verilite-frontend<br/>import"]
    CoreGraph["verilite-core<br/>GraphEditor / Project / CommandHistory"]
    State["工作态文件<br/>target/fuzz-current.txt"]
    Nightly["Nightly CI<br/>nightly-fuzz.yml"]
    PullRequest["PR CI<br/>ci.yml"]

    Fuzz --> Config
    Fuzz --> Parser
    Fuzz --> Graph
    Parser --> CoreParser
    Graph --> CoreGraph
    Fuzz --> State
    Nightly --> Fuzz
    PullRequest --> Fuzz
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:1-40](file://verilite-tests/src/bin/fuzz.rs#L1-L40)
- [verilite-tests/src/bin/fuzz.rs:700-767](file://verilite-tests/src/bin/fuzz.rs#L700-L767)
- [.github/workflows/ci.yml:26-56](file://.github/workflows/ci.yml#L26-L56)
- [.github/workflows/nightly-fuzz.yml:16-36](file://.github/workflows/nightly-fuzz.yml#L16-L36)

**节级来源**
- [verilite-tests/Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [verilite-tests/src/bin/fuzz.rs:1-40](file://verilite-tests/src/bin/fuzz.rs#L1-L40)

## 核心组件

### 双目标枚举与默认值

`Target` 决定当前迭代探测哪类 API：

| 目标值 | CLI 写法 | 含义 |
|---|---|---|
| `Parser` | `--target parser` | 只生成解析器输入 |
| `Graph` | `--target graph` | 只构造并操作 `Project` 与 `GraphEditor` |
| `Both` | `--target both` 或未指定 | 按迭代奇偶交替选择解析器或图编辑 |

主循环在调度前将 `Target::Both` 展开为 `iteration % 2 == 0` 时走解析器，否则走图编辑器；因此实际分派时不会再遇到 `Both`。

默认配置如下：

| 字段 | 类型 | 默认值 | 无效处理 |
|---|---|---|---|
| `seed` | `u64` | `0x4e495246_5a495449` | 非数字时报错 |
| `seconds` | `u64` | `60` | 非数字时报错；零值需配合 `--iterations` |
| `iterations` | `Option<u64>` | 无上限 | 非数字时报错 |
| `target` | `Target` | `Both` | 不接受 `parser`、`graph`、`both` 以外的值 |

`--help` 会打印简短用法并直接返回成功退出码；未知参数会以错误消息终止。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:14-79](file://verilite-tests/src/bin/fuzz.rs#L14-L79)
- [verilite-tests/src/bin/fuzz.rs:720-767](file://verilite-tests/src/bin/fuzz.rs#L720-L767)

### 内置种子集 `PARSER_SEEDS`

`PARSER_SEEDS` 是一段手写的合法与非法 Verilog 片段集合，用于在解析阶段优先覆盖关键分支：

| 类别 | 意图 |
|---|---|
| 空字符串 | 检测空源、长度下界与 token 缺失分支 |
| 空 `module top; endmodule` | 检测最小程序体解析 |
| 含 `assign` 的子模块与基础组合逻辑 | 覆盖端口声明与连续赋值 |
| 边沿敏感表达式 | 覆盖 `always @(posedge ...)` |
| 带常量拼接的表达式 | 覆盖向量字面量、括号与拼接语法 |
| 非法语句 `assign y = ;` | 覆盖缺右侧赋值的诊断路径 |
| 中文标识符 | 覆盖 Unicode 与非 ASCII 标识符分支 |
| 上升沿与下降沿共存事件 | 覆盖多事件敏感列表 |

这些种子会被当作完整源码写入临时文件后调用前端 import；同时也会作为后续 mutate 的起点。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:120-131](file://verilite-tests/src/bin/fuzz.rs#L120-L131)
- [verilite-tests/src/bin/fuzz.rs:179-209](file://verilite-tests/src/bin/fuzz.rs#L179-L209)

### 基于 xorshift + fmix 的 `Rng`

内部 PRNG 采用 64 位 xorshift 状态更新，并在结果上乘以固定魔数，形成轻量伪随机序列。对外接口包括：

| 方法 | 作用 |
|---|---|
| `new(seed)` | 零种子被归一化为常数 `0x9e3779b97f4a7c15`，避免全零序列 |
| `next_u64()` | 返回一次 xorshift 结果再乘以 fmix 魔数 |
| `below(limit)` | 对 `limit` 取模得到 `[0, limit)` 范围内索引；零限直接返回 0 |
| `chance(denominator)` | 若 `denominator != 0` 且随机值为倍数，则返回 true |

重复性有单元测试覆盖：相同 seed 下连续 100 次 `next_u64` 输出必须一致。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:81-117](file://verilite-tests/src/bin/fuzz.rs#L81-L117)
- [verilite-tests/src/bin/fuzz.rs:737-753](file://verilite-tests/src/bin/fuzz.rs#L737-L753)

### 解析器输入生成路径

`parser_input` 使用 `chance(4)` 控制两大分支：

| 概率条件 | 行为 |
|---|---|
| `rng.chance(4)` 为真，约四分之一 | 生成最多 1024 字节的原始字节串 |
| `rng.chance(4)` 为假 | 从 `PARSER_SEEDS` 选一个种子片段作为基础并逐步变异 |

纯随机分支每次按 `chance(3)` 决定是否抽取 `PARSER_TOKENS` 的首字节，否则继续取 `next_u64` 的低 8 位。这使常见 token 起始字符出现频率高于完全随机字节。

基于种子的变异分支每轮随机选择四类 mutation：

1. 插入若干 token 的首字节到随机位置。
2. 从已有字节中删除一段区间。
3. 替换某个位置的字节。
4. 复制某段字节并粘贴到随机位置。

最终长度被截断为不超过 4096 字节。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:161-209](file://verilite-tests/src/bin/fuzz.rs#L161-L209)
- [verilite-tests/src/bin/fuzz.rs:132-160](file://verilite-tests/src/bin/fuzz.rs#L132-L160)

### 图形编辑器输入维度

`run_graph_case` 对每个 iteration 创建独立 `Project`、`CommandHistory`（容量 32）、修订号和诊断缓冲区，然后执行最多 48 步操作。每一步通过 `rng.below(17)` 均匀选择一类命令：

| 步骤编号范围 | 操作的探测维度 |
|---|---|
| 0 | 节点创建；当目标子图节点数达到 32 时回退到安全节点种类 |
| 1 | 删除节点 |
| 2 | 重命名节点 |
| 3 | 设置节点参数 |
| 4 | 移动节点 |
| 5 | 连接两个端点 |
| 6 | 断开线网 |
| 7 | 创建子图 |
| 8 | 删除子图 |
| 9 | 实例化子模块 |
| 10 | 封装节点集为新子模块 |
| 11 | 设置时钟激励 |
| 12 | 设置复位激励 |
| 13 | 设置使能激励 |
| 14 | 设置输入值 |
| 15 | 撤销 |
| 16 | 重做 |

所有步骤都会新建 `GraphEditor` 并使用引用计数式的对象共享；节点名包含空名、含空格名、中文、特殊符号、换行等边缘情况，用于探测名称规范化与显示逻辑。

每第 8 步还会调用全量校验并序列化 JSON，从而把验证和序列化也纳入模糊输入边界。末尾再批量撤销与重做若干次，最后执行全量校验与最终 JSON 序列化。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:347-448](file://verilite-tests/src/bin/fuzz.rs#L347-L448)
- [verilite-tests/src/bin/fuzz.rs:450-719](file://verilite-tests/src/bin/fuzz.rs#L450-L719)

## 架构总览

下图展示 fuzz 主循环如何根据 `Config` 和当前迭代号选择目标，并将当前 case 元数据写入 `target/fuzz-current.txt`。

```mermaid
sequenceDiagram
    participant User as "用户"
    participant Main as "fuzz main"
    participant Parse as "Config::parse"
    participant Seed as "Rng::new"
    participant Worker as "run_parser_case / run_graph_case"
    participant FS as "文件系统"
    participant End as "报告统计信息"

    User->>Main: 启动二进制并提供 --seed 等参数
    Main->>Parse: parse()
    Parse-->>Main: Config 或帮助提示
    Main->>FS: 创建 target 目录
    loop 直到达到迭代次数或时间上限
        Main->>Seed: new(seed ^ iteration_mix)
        Main->>FS: 写入 target/fuzz-current.txt
        alt 目标为 Parser
            Main->>Worker: run_parser_case(...)
        else 目标为 Graph
            Main->>Worker: run_graph_case(...)
        end
        Main->>FS: 清理临时 .v 文件
    end
    Main->>End: 打印已完成统计
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:700-767](file://verilite-tests/src/bin/fuzz.rs#L700-L767)
- [verilite-tests/src/bin/fuzz.rs:144-149](file://verilite-tests/src/bin/fuzz.rs#L144-L149)

## 详细组件分析

### 命令行参数解析流程

```mermaid
flowchart TD
    Start(["进入 Config::parse"]) --> Init["初始化默认 seed、seconds、iterations、target"]
    Init --> Loop{"是否还有参数"}
    Loop -->|否| Return["返回已填充的 Config"]
    Loop -->|--seed| SetSeed["尝试解析 u64"]
    Loop -->|--seconds| SetSeconds["尝试解析 u64"]
    Loop -->|--iterations| SetIter["存入 Some(u64)"]
    Loop -->|--target| SelectTarget["解析 parser / graph / both"]
    Loop -->|--help| Help["打印用法并返回 None"]
    Loop -->|其他| Unknown["报错 unknown argument"]
    SetSeed --> Loop
    SetSeconds --> Loop
    SetIter --> Loop
    SelectTarget --> Loop
    Help --> Done(["程序正常退出"])
    Unknown --> Error(["main 打印错误并退出"])
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:40-79](file://verilite-tests/src/bin/fuzz.rs#L40-L79)

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:40-79](file://verilite-tests/src/bin/fuzz.rs#L40-L79)

### 解析器 fuzz 数据流

```mermaid
flowchart LR
    Iteration["当前迭代号"] --> Mix["mix into Rng seed"]
    SeedInit["初始 seed"] --> Mix
    Mix --> RngNode["Rng 序列确定"]
    RngNode --> Chance["chance(4)"]
    Chance --> Raw["随机字节模式"]
    Chance --> Corpus["从 PARSER_SEEDS 起跳"]
    Corpus --> Mutate["插入 / 删除 / 替换 / 复制"]
    Raw --> TokenChoice["选择 token 首字节或随机字节"]
    TokenChoice --> Truncate["截断至 4096 字节"]
    Mutate --> Truncate
    Truncate --> WriteTemp["写入临时 .v"]
    WriteTemp --> Import["调用前端 import"]
    Import --> Success{"导入成功？"}
    Success -->|是| Next["继续下一次迭代"]
    Success -->|否| Record["继续记录失败但未中止"]
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:144-149](file://verilite-tests/src/bin/fuzz.rs#L144-L149)
- [verilite-tests/src/bin/fuzz.rs:161-209](file://verilite-tests/src/bin/fuzz.rs#L161-L209)
- [verilite-tests/src/bin/fuzz.rs:700-743](file://verilite-tests/src/bin/fuzz.rs#L700-L743)

### 图形编辑器 fuzz 主循环

```mermaid
flowchart TD
    Build["构造 Project、CommandHistory、revision、diagnostics"] --> Step{"是否超过 48 步"}
    Step -->|否| Choice["rng.below(17)"]
    Choice --> OpCreate["添加节点"]
    Choice --> OpDelete["删除节点"]
    Choice --> OpRename["重命名"]
    Choice --> OpParams["修改参数"]
    Choice --> OpMove["移动位置"]
    Choice --> OpConnect["连线"]
    Choice --> OpDisconnect["断线"]
    Choice --> OpSubgraph["创建子图"]
    Choice --> OpDelSubgraph["删除子图"]
    Choice --> OpInst["实例化子模块"]
    Choice --> OpEncap["封装节点集"]
    Choice --> OpStimulus["时钟 / 复位 / 使能 / 输入刺激"]
    Choice --> OpUndo["撤销"]
    Choice --> OpRedo["重做"]
    OpCreate --> Validate{"step % 8 == 0 ?"}
    OpDelete --> Validate
    OpRename --> Validate
    OpParams --> Validate
    OpMove --> Validate
    OpConnect --> Validate
    OpDisconnect --> Validate
    OpSubgraph --> Validate
    OpDelSubgraph --> Validate
    OpInst --> Validate
    OpEncap --> Validate
    OpStimulus --> Validate
    OpUndo --> Validate
    OpRedo --> Validate
    Validate --> ValidateAll["validate::check_all"]
    ValidateAll --> Serialize["serde_json 序列化"]
    Serialize --> Step
    Step -->|是| FinalUndo["批量 undo"]
    FinalUndo --> FinalRedo["批量 redo"]
    FinalRedo --> FinalValidate["最终 validate 与序列化"]
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:450-719](file://verilite-tests/src/bin/fuzz.rs#L450-L719)

### CI 与 Nightly 保护窗口

常规 CI 的 fuzz job 在 `ubuntu-latest` 上构建 release 二进制后，用 `timeout` 包装运行，外层超时为 70 秒，向进程发送 `INT`，若 5 秒未退出则强制终止，而程序自身只做 60 秒 fuzz。

Nightly 流程通过 cron 在每个协调世界时 19:00 触发，单次最长允许 75 分钟；它让 fuzz 实际运行 3600 秒，并用 `$GITHUB_RUN_NUMBER` 提供不同迭代间不同的种子。

```mermaid
graph TB
    PR["pull_request / master push"] --> PRJob["PR CI fuzz job"]
    Schedule["cron 0 19 * * *"] --> NightlyJob["Nightly fuzz job"]
    PRJob --> BuildPR["cargo build --release"]
    BuildPR --> RunPR["timeout 70s，程序 --seconds 60"]
    RunPR --> ArtifactPR["failure 时上传 target/fuzz-current.txt"]
    NightlyJob --> BuildNightly["cargo build --release"]
    BuildNightly --> RunNightly["timeout 3610s，程序 --seconds 3600 --seed $GITHUB_RUN_NUMBER"]
    RunNightly --> ArtifactNightly["failure 时上传 target/fuzz-current.txt"]
```

**图表来源**
- [.github/workflows/ci.yml:26-56](file://.github/workflows/ci.yml#L26-L56)
- [.github/workflows/nightly-fuzz.yml:16-36](file://.github/workflows/nightly-fuzz.yml#L16-L36)

**节级来源**
- [.github/workflows/ci.yml:26-56](file://.github/workflows/ci.yml#L26-L56)
- [.github/workflows/nightly-fuzz.yml:1-36](file://.github/workflows/nightly-fuzz.yml#L1-L36)

## 依赖关系分析

Fuzz 驱动本身不持有业务领域逻辑，而是以 black-box 方式调用公共 crate：

| 依赖来源 | 用途 |
|---|---|
| `verilite_frontend::import` | 将临时 `.v` 文件交给前端解析与导入 |
| `verilite_core::GraphEditor` | 节点创建、连线、删除、参数修改、子图操作 |
| `verilite_core::Project` | 子图、节点、端口、线网、激励容器 |
| `verilite_core::CommandHistory` | 接收撤销栈构造时的调用，用于压力撤销重做 |
| `verilite_core::validate::check_all` | 定期与最终一致性检查 |
| `serde_json` | 将模糊构造出的 project 序列化，暴露序列化路径问题 |
| `std::env`、`std::fs`、`std::path`、`std::time` | 参数读取、状态文件写入、临时文件和计时 |

```mermaid
graph LR
    Bin["fuzz.rs"]
    Frontend["verilite-frontend::import"]
    CoreGraph["verilite-core::GraphEditor"]
    CoreProject["verilite-core::Project"]
    CoreCmd["verilite-core::CommandHistory"]
    Validator["verilite-core::validate"]
    Serde["serde_json"]

    Bin --> Frontend
    Bin --> CoreGraph
    CoreGraph --> CoreProject
    CoreGraph --> CoreCmd
    CoreGraph --> Validator
    Bin --> Serde
    Bin --> Validator
```

**图表来源**
- [verilite-tests/src/bin/fuzz.rs:5-12](file://verilite-tests/src/bin/fuzz.rs#L5-L12)
- [verilite-tests/src/bin/fuzz.rs:144-149](file://verilite-tests/src/bin/fuzz.rs#L144-L149)
- [verilite-tests/src/bin/fuzz.rs:347-350](file://verilite-tests/src/bin/fuzz.rs#L347-L350)
- [verilite-tests/src/bin/fuzz.rs:450-460](file://verilite-tests/src/bin/fuzz.rs#L450-L460)

**节级来源**
- [verilite-tests/Cargo.toml:1-23](file://verilite-tests/Cargo.toml#L1-L23)
- [verilite-tests/src/bin/fuzz.rs:1-12](file://verilite-tests/src/bin/fuzz.rs#L1-L12)

## 性能注意事项

- 每个 iteration 都会为解析器 fuzz 创建一个临时 `.v` 文件；文件生命周期限于整个 fuzz 进程，最后清理。
- 解析器 fuzz 的输入长度上界为 4096 字节，突变次数限制在 `1 + rng.below(8)`，避免长链变异造成的退化。
- 图形 fuzz 的 steps 上限为 48，子图数量控制在 8 以内，节点数上限为 32，port / wire / node id 均使用较小随机上界。
- 每第 8 步做一次全量校验与 JSON 序列化，而不是每次都做，以减少高频成本。
- `below(0)` 的防御分支直接返回 0，避免除零和越界。
- 由于 `--iterations` 与 `--seconds` 可同时参与判定，建议使用显式 `--iterations N` 获得稳定时长与可比较的 iteration 总数。

[本节为通用指导，未直接分析具体文件，未列出节级来源]

## 故障排查指南

### CI 中的 70 秒保护窗口

常规 CI 的 fuzz 工作流会在 `ubuntu-latest` 上构建 `verilite-tests` 包的 `fuzz` 可执行文件，再用 `timeout` 包裹。`--signal=INT --kill-after=5s` 的作用是：先发送中断信号，给程序留出清理状态的机会；若 5 秒仍未退出，则终止并视为主流程失败。外层 `70s` 比 `--seconds 60` 大出约 10 秒，既给清理留出空间，也防止 CI 长时间挂起。

### Nightly 无限模式和种子隔离

Nightly 使用 `timeout-minutes: 75` 和 3610 秒的外层超时，程序内运行 3600 秒。`--seed "$GITHUB_RUN_NUMBER"` 保证不同运行具有不同种子，便于区分随机失败。如果本次构建触发了新的崩溃，GitHub Actions 会在 `failure()` 分支上把 `target/fuzz-current.txt` 作为 artifact 保留。

### 崩溃定位工作流

1. 在对应 Actions run 页面找到 `nightly-fuzz-current-case` 或 `fuzz-current-case` artifact。
2. 下载 `target/fuzz-current.txt`，其中应包含最近一次迭代的 `seed`、`iteration` 和 `target`。
3. 在同一环境用相同的 seed 重新运行 fuzz，并显式设置足够大的 `--iterations` 或 `--seconds`，观察是否能复现失败。
4. 对于解析器输入，可从 `run_parser_case` 使用的临时文件名或日志中取得输入内容。
5. 对于图编辑输入，可通过固定 seed 与 iteration 重新运行 `run_graph_case`，并结合 `diagnostics` 和 `validate::check_all` 的输出缩小差异范围。
6. 将最小输入改写为 `verilite-tests` 的单元测试或 fixture，确保未来改动不会再次引入同一缺陷。

```mermaid
flowchart LR
    Download["下载 CI artifact"] --> ReadMeta["读取 seed、iteration、target"]
    ReadMeta --> Rerun["用相同 seed 本地重跑"]
    Rerun --> Reproduces{"能否复现"}
    Reproduces -->|是| Minimalize["缩减输入或 iteration"]
    Reproduces -->|否| InvestigateEnv["检查平台、编译器版本、依赖版本"]
    Minimalize --> Test["编写回归单元或 fixture"]
    Test --> Commit["提交修复与用例"]
```

**节级来源**
- [.github/workflows/ci.yml:34-56](file://.github/workflows/ci.yml#L34-L56)
- [.github/workflows/nightly-fuzz.yml:24-36](file://.github/workflows/nightly-fuzz.yml#L24-L36)
- [verilite-tests/src/bin/fuzz.rs:700-767](file://verilite-tests/src/bin/fuzz.rs#L700-L767)

## 结论

`verilite-tests` 的 fuzz 驱动是一个资源受控、目标明确的黑盒测试工具。它以 `0x4e495246_5a495449` 为默认种子，以 60 秒为常规运行窗口，分别探測 `verilite-frontend` 的解析路径和 `verilite-core` 中 `GraphEditor`、`Project`、`CommandHistory` 的构造与维护逻辑。`PARSER_SEEDS` 提供高质量起点，`Rng` 提供确定性序列，CI 提供外部保护与 artifact 留存，Nightly 提供更长搜索时间与不同种子隔离。配合 `--seed` 和 `--iterations`，团队可以在失败时快速回到确定性的最小复现序列。

[本节为总结内容，未直接分析具体文件，未列出节级来源]

## 附录：命令行示例与期望输出

以下示例仅展示命令与输出结构，不含仓库私有数据。

**基本用法：运行 60 秒**

| 项目 | 值 |
|---|---|
| 构建命令 | `cargo build --release -p verilite-tests --bin fuzz` |
| 运行命令 | `cargo run --release -p verilite-tests --bin fuzz -- --seconds 60` |
| 保护窗口 | CI 中用 `timeout --signal=INT --kill-after=5s 70s target/release/fuzz --seconds 60` |

预期输出结尾类似：

```text
fuzz complete: seed=2111194989911651489 parser_cases=N graph_cases=M iterations=K elapsed=59.xxx s
```

**仅探测解析器**

命令：

`cargo run --release -p verilite-tests --bin fuzz -- --seconds 60 --target parser`

此时 `graph_cases` 应为 0，`parser_cases` 等于迭代次数。

**仅探测图形编辑器**

命令：

`cargo run --release -p verilite-tests --bin fuzz -- --seconds 60 --target graph`

此时 `parser_cases` 应为 0，`graph_cases` 等于迭代次数。

**固定迭代次数**

命令：

`cargo run --release -p verilite-tests --bin fuzz --iterations 1000 --target both`

适合希望固定工作量而非固定时间的场景。

**固定种子**

命令：

`cargo run --release -p verilite-tests --bin fuzz --seed 42 --seconds 60 --target parser`

适用于需要精确定位和复现的场景；默认种子为 `0x4e495246_5a495449`。

**无限模式的语义**

当 `--seconds 0` 且未提供 `--iterations` 时，主入口返回错误：“--seconds 0 requires --iterations”。要真正进入“无限”模式，应只传 `--iterations 0` 或不传 `--seconds`，并使外部 `timeout` 成为唯一停止条件，例如 CI 中的 3610 秒保护。

**帮助信息**

命令：

`cargo run --release -p verilite-tests --bin fuzz -- --help`

预期输出形式：

```text
verilite-fuzz [--seed N] [--seconds N] [--iterations N] [--target parser|graph|both]
```

**`target/fuzz-current.txt` 的结构**

每次迭代开始前，fuzz 驱动都会写入形如：

```text
seed=<十进制数值> iteration=<迭代号> target=<Parser 或 Graph>
```

此文件是连接 CI failure 与本地复现的核心桥梁。

**节级来源**
- [verilite-tests/src/bin/fuzz.rs:40-79](file://verilite-tests/src/bin/fuzz.rs#L40-L79)
- [verilite-tests/src/bin/fuzz.rs:700-767](file://verilite-tests/src/bin/fuzz.rs#L700-L767)
- [.github/workflows/ci.yml:34-56](file://.github/workflows/ci.yml#L34-L56)
- [.github/workflows/nightly-fuzz.yml:24-36](file://.github/workflows/nightly-fuzz.yml#L24-L36)