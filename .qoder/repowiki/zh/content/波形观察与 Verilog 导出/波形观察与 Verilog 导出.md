# 波形观察与 Verilog 导出

<cite>
**本文档引用的文件**
- [wave.rs](file://verilite-app/src/ui/wave.rs)
- [waveform_export.rs](file://verilite-app/src/waveform_export.rs)
- [time.rs（仿真时间）](file://verilite-sim/src/time.rs)
- [emit.rs](file://verilite-emit/src/emit.rs)
- [naming.rs（命名规范）](file://verilite-emit/src/naming.rs)
- [roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [check_waveform.py](file://tools/check_waveform.py)
- [check_golden.py](file://tools/check_golden.py)
- [test_check_waveform.py](file://tools/test_check_waveform.py)
- [test_check_golden.py](file://tools/test_check_golden.py)
- [t4_05_behavior.rs](file://verilite-tests/tests/t4_05_behavior.rs)
- [t4_05_golden.rs](file://verilite-tests/tests/t4_05_golden.rs)
- [T4_05_behavior.golden.txt](file://verilite-tests/fixtures/waveform/T4_05_behavior.golden.txt)
- [T4_05_behavior.vvec](file://verilite-tests/fixtures/waveform/T4_05_behavior.vvec)
- [summary.json](file://evidence/reference/5ac3f81/summary.json)
- [environment.json](file://evidence/reference/5ac3f81/environment.json)
- [commands.txt](file://evidence/reference/5ac3f81/commands.txt)
</cite>

## 目录
1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键组件详解](#关键组件详解)
6. [依赖关系分析](#依赖关系分析)
7. [性能考虑](#性能考虑)
8. [疑难排解指南](#疑难排解指南)
9. [结论](#结论)
10. [附录：一次完整操作示例](#附录一次完整操作示例)

## 简介

本文档聚焦于 Verilite 中与「波形」和「Verilog 导出」相关的全链路能力，覆盖四类内容：

- **波形观察**：UI 面板如何从仿真网表的信号历史中采样 `WaveSlice`，并以阶梯折线图形式绘制；zoom、spike 行为由画布决定，本面板只做「高亮聚焦」而非过滤。
- **波形导出**：VCD 与 CSV 两种格式的字段顺序、时间单位、四态表示约定，以及 `tools/check_waveform.py` 对 Icarus Verilog 输出的回归比对流程。
- **Golden 回归**：`tools/check_golden.py` 如何调用 Icarus 编译并对照 `.golden.txt`；`.vvec`、`.golden.txt`、`tb.v` 三者的角色分工。
- **Verilog 导出与回导互逆**：`emit.rs` 的结构化输出语法、`naming.rs` 的命名规范如何保证 export → import → 结构对比一致，`roundtrip.rs` 如何批量驱动这一流程。
- **产物位置**：`evidence/reference/.../acceptance/` 下 summary.json、criterion report、commands.txt、environment.json 的含义。
- **常见问题与操作示例**：CSV/VCD 时间戳不对齐、VCD 缺信号、导出后无法回导等问题的定位方法，以及一次完整的「仿真→取样→CSV 导出→Icarus 对照」示例。

## 项目结构

波形与导出功能横跨四个 crate：应用层 UI（`verilite-app`）、仿真内核（`verilite-sim`）、代码生成器（`verilite-emit`）、前端导入器（`verilite-frontend`），并通过 Python 脚本完成外部工具（Icarus Verilog）的回归校验。

```mermaid
graph TB
    subgraph "应用层 verilite-app"
        WAVE["wave.rs<br/>波形面板 + 步进转阶点"]
        EXPORT["waveform_export.rs<br/>collect_signals / render_vcd / render_csv"]
    end

    subgraph "仿真内核 verilite-sim"
        TIME["time.rs<br/>TimeCursor / WaveSlice"]
        SIM["simulator.rs<br/>查询信号历史"]
    end

    subgraph "代码生成 veriltie-emit"
        EMIT["emit.rs<br/>结构化模块/子模块/Stubs 输出"]
        NAMING["naming.rs<br/>端口命名与合法性校验"]
    end

    subgraph "前端导入 veriltie-frontend"
        IMPORT["import.rs<br/>解析 Verilog 回 Project"]
    end

    subgraph "测试与回归 tools/"
        CHECK_WF["check_waveform.py<br/>VCD/CSV 解析与 Golden 比对"]
        CHECK_GOLDEN["check_golden.py<br/>Icarus 逐案例比对 golden.txt"]
    end

    FIXTURES["fixtures/waveform/<br/>.golden.txt / .vvec / tb.v"]
    EVIDENCE["evidence/reference/<br/>summary.json environment.json commands.txt"]

    EXPORT --> TIME
    WAVE --> SIM
    EMIT --> NAMING
    EMIT --> IMPORT
    CHECK_WF --> FIXTURES
    CHECK_GOLDEN --> FIXTURES
    SIM --> TIME
    EXPORT --> EMIT
    CHECK_GOLDEN --> EVIDENCE
    CHECK_WF --> EVIDENCE
```

**图示来源**
- [wave.rs:1-100](file://verilite-app/src/ui/wave.rs#L1-L100)
- [waveform_export.rs:1-120](file://verilite-app/src/waveform_export.rs#L1-L120)
- [time.rs（仿真时间）:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [emit.rs:1-60](file://verilite-emit/src/emit.rs#L1-L60)
- [naming.rs:1-60](file://verilite-emit/src/naming.rs#L1-L60)
- [check_waveform.py:1-40](file://tools/check_waveform.py#L1-L40)
- [check_golden.py:1-60](file://tools/check_golden.py#L1-L60)

### 各层职责速览

| 层次 | 负责代码 | 主要职责 |
| --- | --- | --- |
| 应用层 | `wave.rs`、`waveform_export.rs` | 渲染波形面板、收集信号历史、写入 VCD/CSV |
| 仿真层 | `verilite-sim/src/time.rs` | 时间游标、波形切片数据结构 |
| 代码生成 | `verilite-emit/src/emit.rs`、`naming.rs` | 结构化 Verilog 输出、端口命名与约束 |
| 前端导入 | `verilite-frontend/import.rs` | 解析上一步输出的 Verilog，重建 Project |
| 回归脚本 | `check_waveform.py`、`check_golden.py` | 调用 Icarus，比对 golden 表与彼此一致性 |
| 回归用例 | `t4_05_behavior.rs`、`t4_05_golden.rs` | 构造工程、跑仿真、断言输出与 golden 表一致 |

**本节来源**
- [wave.rs:1-40](file://verilite-app/src/ui/wave.rs#L1-L40)
- [waveform_export.rs:1-20](file://verilite-app/src/waveform_export.rs#L1-L20)
- [time.rs（仿真时间）:1-29](file://verilite-sim/src/time.rs#L1-L29)

## 核心组件

### 波形切片与时间游标

`verilite-sim/src/time.rs` 定义了波形数据在运行期的最小公共结构：

- `TimeCursor` 包含 `tick`、`cycle`、`phase`、`delta` 四个字段。无主时钟时 `cycle` 恒为 `None`（需求 §4.6.7），`Phase` 默认 `Rising`，`delta` 默认 0。
- `WaveSlice<'a>` 是只读切片引用，仅持有 `changes: &'a [(u64, LogicVec)]`，不占有内存，直接指向仿真器内部历史缓冲区。

这种设计意味着面板不需要拷贝整个波形历史，只消费被选信号的历史数组。

```mermaid
classDiagram
    class TimeCursor {
        +u64 tick
        +Option~u64~ cycle
        +Phase phase
        +u32 delta
    }

    class WaveSlice {
        +changes : (u64, LogicVec)[]
    }

    class WaveformSignal {
        +SignalId signal
        +String name
        +u32 width
        +changes : (u64, LogicVec)[]
    }

    TimeCursor --> WaveSlice : "驱动取样窗口"
    WaveSlice --> WaveformSignal : "被收集为导出样本"
```

**图示来源**
- [time.rs（仿真时间）:1-29](file://verilite-sim/src/time.rs#L1-L29)
- [waveform_export.rs:14-26](file://verilite-app/src/waveform_export.rs#L14-L26)

**本节来源**
- [time.rs（仿真时间）:1-29](file://verilite-sim/src/time.rs#L1-L29)

### 信号收集与波形导出

`waveform_export.rs` 定义了三类核心对象：

- `WaveformSignal`：单个信号的元信息，含 `signal`、`name`、`width`、`changes`。
- `WaveformFormat`：枚举，当前支持 `Vcd` 与 `Csv`。
- `collect_signals`：从 `SimHandle` 读取 root 图所有已连接 net 的变化序列，并按 `SignalId` 排序。

`render_vcd` 负责生成标准 VCD 文本：先写 `$date`、`$version`、`$timescale`（常量 `VCD_TIMESCALE = "1ns"`）、`$scope module top`，再逐个 `$var wire` 声明；之后把全部变化按 `(tick, index)` 排序后写入 `$dumpvars`，单比特直接写电平字符，多比特按高位在前写二进制前缀 `b`。

`render_csv` 生成四列 `tick,cycle,signal,value`。当工程存在主时钟时，`cycle_ticks` 取主时钟周期×2，否则为空；每一行用该 tick 整除得到 cycle 编号。值按位宽反转输出，使最低位在最右侧。

`export_file` 是入口，依次校验：路径非空、编辑器未待处理修改、存在仿真网表、根图等于当前图、图存在于工程内。随后走 `collect_signals`，再分派到 VCD 或 CSV。

```mermaid
flowchart TD
    Start(["export_file(path, format, sim, editor, graph, sink)"]) --> CheckPath{"路径为空?"}
    CheckPath -->|是| FailEmpty["记录错误: path empty"]
    CheckPath -->|否| CheckPending{"编辑器待处理修改?"}
    CheckPending -->|是| FailPending["记录错误: 未应用修改"]
    CheckPending -->|否| CheckSim{"有仿真网表?"}
    CheckSim -->|否| FailNoSim["记录错误: 无仿真网表"]
    CheckSim -->|是| CheckRoot{"project.root == graph?"}
    CheckRoot -->|否| FailRoot["记录错误: 阶段 1a 只导出 root"]
    CheckRoot -->|是| Collect["collect_signals()"]
    Collect --> Render{"format"}
    Render -->|VCD| Rcvd["render_vcd(signals)"]
    Render -->|Csv| Rcsc["render_csv(signals, primary_cycle_ticks)"]
    Rcvd --> Write["std::fs::write(path, text)"]
    Rcsc --> Write
    Write --> Done(true)
    FailEmpty --> Done(false)
    FailPending --> Done(false)
    FailNoSim --> Done(false)
    FailRoot --> Done(false)
```

**图示来源**
- [waveform_export.rs:96-145](file://verilite-app/src/waveform_export.rs#L96-L145)

**本节来源**
- [waveform_export.rs:1-200](file://verilite-app/src/waveform_export.rs#L1-L200)

## 架构总览

整体数据流分为两条独立但可交叉验证的链路：GUI 观察链路与自动化回归链路。

```mermaid
sequenceDiagram
    participant User as "用户"
    participant Wave as "wave.rs 波形面板"
    participant Sim as "SimHandle / Simulator"
    participant Export as "waveform_export.rs"
    participant FS as "文件系统"
    participant Py as "check_waveform.py"
    participant Icarus as "iverilog / vvp"

    User->>Wave: 点击「导出 CSV」
    Wave->>Export: export_file(path, Csv, sim, editor, graph)
    Export->>Sim: collect_signals()
    Sim-->>Export: changes[(tick, LogicVec), ...]
    Export->>FS: write(csv_path, text)
    Note over Export,Py: VCD 与 CSV 同源数据，字段顺序固定

    User->>Py: check_waveform.py --verilite-only
    Py->>Py: parse_vcd(VERILITE_VCD)
    Py->>Py: parse_csv(VERILITE_CSV)
    Py->>Py: compare_with_golden(GOLDEN)
    Py->>Icarus: iverilog + vvp（非 --verilite-only）
    Icarus-->>Py: t405_behavior.icarus.vcd
    Py->>Py: compare_with_golden("Icarus VCD", ...)
```

**图示来源**
- [wave.rs:120-160](file://verilite-app/src/ui/wave.rs#L120-L160)
- [waveform_export.rs:96-145](file://verilite-app/src/waveform_export.rs#L96-L145)
- [check_waveform.py:470-508](file://tools/check_waveform.py#L470-L508)

## 关键组件详解

### 波形面板与绘制逻辑

`verilite-app/src/ui/wave.rs` 实现波形面板。其要点如下：

- **迹线上限**：`MAX_TRACES = 64`，防止大图导致帧预算超标（NFR-03 B1）。超出时按 net ID 升序取前若干条，聚焦的那一条始终保留。
- **聚焦语义**：「聚焦」是高亮而不是过滤。选定一根 net 后，该迹线换前景色加粗，其余照旧绘制。若聚焦 net 不在可见列表中会被追加为虚拟名称。
- **时间标记**：`Marks` 提供复位线与断点线，颜色分别为 `RESET_TINT` 与 `BREAK_TINT`。复位对应「按下时刻」，断点对应「应用修改后新的一段记录」。没有该标记就不出这条线。
- **阶梯点变换**：`staircase` 函数把 `(tick, value)` 序列转为折线点，每个变化先补一个「旧电平拖到此刻」的点，再跳到新电平。首条记录直接落在自己的电平上——历史的第一条就是该 net 的初值。
- **迹线宽度**：`LevelBounds` 遍历全部迹线的 y 值计算全图上下界，用于复位/断点竖线的长度。
- **`driven_nets`**：优先列输出端口（方向为 Out 且能查到 endpoint signal），再用 `echo::endpoint_signal` 从目的端反查源端，去重后以「节点名 端口名」作为显示名。

`wave.rs` 中的按钮直接调用 `export_file`，同时支持 `WaveformFormat::Vcd` 与 `WaveformFormat::Csv`。面板注释明确说明：横轴是 tick，一步等于一次 `step_*` 调用。

```mermaid
flowchart TD
    Enter(["Wave::show(...)"]) --> Clear["清空 traces / focus_name"]
    Clear --> Fetch["project.graphs.get(graph)"]
    Fetch --> NetList["driven_nets(handle, project, graph, g)"]
    NetList --> Sort["按 SignalId 排序"]
    Sort --> Focus{"存在 focus?"}
    Focus -->|是| Append["把未入表的 focus 追加为 'net id'"]
    Focus -->|否| Loop
    Append --> Loop["逐条构建 Trace.points"]
    Loop --> Steps{"已累积 traces >= MAX_TRACES?"}
    Steps -->|是| Skip["跳过非聚焦项"]
    Steps -->|否| Stair["staircase(changes)"]
    Stair --> Draw["egui_plot::Line + level_bounds"]
    Skip --> Draw
```

**图示来源**
- [wave.rs:120-200](file://verilite-app/src/ui/wave.rs#L120-L200)
- [wave.rs:220-260](file://verilite-app/src/ui/wave.rs#L220-L260)

**本节来源**
- [wave.rs:1-200](file://verilite-app/src/ui/wave.rs#L1-L200)
- [wave.rs:220-381](file://verilite-app/src/ui/wave.rs#L220-L381)

### VCD 与 CSV 格式约定

| 维度 | VCD | CSV |
| --- | --- | --- |
| 时间单位 | 通过 `$timescale 1ns` 声明 | 无单位，纯整数 tick |
| 头部 | `$date`、`$version`、`$timescale`、`$scope module top`、`$enddefinitions` | `tick,cycle,signal,value` |
| 变量声明 | `$var wire {width} {id} {name}`，ID 由 `vcd_identifier` 基于 94 字符集自增编码 | 无声明段 |
| 数值写法 | 单比特写电平字符 `0/1/x/z`；多比特写 `b{bits}`，bit[0] 在左侧（代码从高位到低位迭代反转拼接） | 同一规则，位顺序同 VCD |
| 变化合并 | 所有信号统一按 `(tick, index)` 排序，相同 tick 的行前写一次 `#tick` | 每行独立一行 |
| 时间对齐 | 检查器要求 timescale 必须为 `1ns`，并要求输出信号存在且非空 | 要求字段名为四列且不存在多余字段 |

`logic_char` 将 `Logic4::X/Z` 映射为 `x`/`z`，这是 VCD 四态表示的统一约定。

**本节来源**
- [waveform_export.rs:38-130](file://verilite-app/src/waveform_export.rs#L38-L130)

### `check_waveform.py`：回放与比对流程

`tools/check_waveform.py` 承担两个职责：

1. **Parse**：`parse_vcd` 严格解析 VCD，维护状态机（comment / timescale / var / enddefinitions / dump），`$var` 支持跨行展开（`var_pending` + `var_tokens`），只保留 `OUTPUTS = ("q", "result")` 两个信号对应的变量；`parse_csv` 用 `csv.DictReader` 强制读取四列。
2. **Normalize & Compare**：`normalize_value` 把小于位宽的短串右补零（首位为 x/z 则补 x/z），`sample` 在给定 tick 处查找不大于该 tick 的最近一次取值。`compare_with_golden` 逐个 golden 点比对，`compare_verilite` 做 VCD 与 CSV 的双向 diff。

非 `--verilite-only` 模式下，脚本还会调用 `run_icarus`：用 `iverilog -g2012` 编译 `T4_05_behavior.v`，用 `vvp +dump_vcd +vcd=...` 运行并拿到 Icarus 的 VCD，再次比对 golden 表，从而把 Verilite 的行为与 Icarus 的行为绑定在同一个基准下。

```mermaid
sequenceDiagram
    participant Caller as "调用方"
    participant Main as "check_waveform.main"
    participant P1 as "parse_vcd(VERILITE_VCD)"
    participant P2 as "parse_csv(VERILITE_CSV)"
    participant G as "compare_with_golden"
    participant V as "compare_verilite"
    participant IC as "run_icarus()"

    Caller->>Main: 传入 --verilite-only
    Main->>P1: 解析 VCD
    Main->>P2: 解析 CSV
    Main->>G: 比对 Verilite VCD
    Main->>G: 比对 Verilite CSV
    Main->>V: VCD vs CSV diff
    alt 非 --verilite-only
        Main->>IC: 调用 iverilog 与 vvp
        IC-->>Main: Icarus VCD
        Main->>G: 比对 Icarus VCD
    end
```

**图示来源**
- [check_waveform.py:240-508](file://tools/check_waveform.py#L240-L508)

**本节来源**
- [check_waveform.py:1-240](file://tools/check_waveform.py#L1-L240)
- [check_waveform.py:240-508](file://tools/check_waveform.py#L240-L508)

### Golden 回归：`check_golden.py` 与 fixture 关系

`tools/check_golden.py` 通过 `CASES` 清单驱动六组回归案例（`counter4`、`T4_05_behavior`、`V1_half_adder`、`V2_ripple_adder`、`V3_counter4`、`V4_shift8`、`V5_two_level`）。对每组：

- 收集输入路径：`<waveform>/tb.v`、`<waveform>/<name>.golden.txt` 以及可选的 `<verilog>/xxx.v` 被参照 RTL。
- 调用 `iverilog -g2012 -o <tmp>/<name>.vvp` 编译，再以 `vvp <executable>` 执行。
- `normalized` 去除 `#` 后的注释并归一化空白，再把 stdout 与 golden 表逐项比较，使用 unified diff 输出差异。

fixture 三件套的角色分工：

| 文件 | 作用 |
| --- | --- |
| `<name>.golden.txt` | 期望的采样快照表，格式为 `tick q=xxxx result=0100`，行内 `#` 后为注释 |
| `<name>.vvec` | 激励向量，格式 `@tick [signal] bits`，供 Rust 侧 `StimulusVector::parse` 装载 |
| `<tb>.v` / `*.v` | Icarus 测试bench 或参考 RTL，参与编译 |

`verilite-tests/tests/t4_05_golden.rs` 用 Rust 直接跑仿真，读取 `.golden.txt` 中的 snapshot 并与仿真历史的最新取值逐项断言；`t4_05_behavior.rs` 则在运行时重新构造工程、跑出 FINAL_TICK=16 的全部变化，并把生成的 VCD/CSV 与入库的 `T4_05_behavior.verilite.{vcd,csv}` 做字节级比对。

```mermaid
flowchart LR
    CASES["check_golden.CASES"] --> Paths["input_paths()"]
    Paths --> Compile["iverilog -g2012 -o *.vvp"]
    Compile --> Run["vvp *.vvp"]
    Run --> Norm["normalized(stdout)"]
    Norm --> Diff{"与 golden.txt 相等?"}
    Diff -->|否| Report["FAIL + unified_diff"]
    Diff -->|是| Pass["PASS n samples"]
```

**图示来源**
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)

**本节来源**
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)
- [t4_05_golden.rs:1-120](file://verilite-tests/tests/t4_05_golden.rs#L1-L120)
- [t4_05_behavior.rs:1-120](file://verilite-tests/tests/t4_05_behavior.rs#L1-L120)

### Verilog 导出：emit 与 naming

`verilite-emit/src/emit.rs` 的顶层 `emit(project, graph)` 流程：

1. `collect_graphs` 递归收集根图可达的全部子图；
2. `reject_enable_boundaries` 拒绝在子图中出现 Enable 类型的边界端口；
3. `validate_boundary_kinds` 推导边界端口类型（Data/Clock/Reset/Enable），冲突时报错；
4. 逐个图生成 `Emitter::new(...).render()`，并在开头插入需要的 stub（Bram/Dsp）。

其中 `validate_boundary_kinds` 对输入边界采用「usage 推断」策略：扫描所有下游 use，若均连接到 DFF 或 Submodule 且 `target.kind != Data`，则推断为控制端口；若有冲突则报告。输出边界若只有一条 incoming wire 且源为 Input、宽度一致、来源端口为 Out，则沿用源端 port kind。

`naming.rs` 中的 `module_ports` 负责生成模块端口列表，约束包括：

- 非 root 图不得出现 Clock/Reset/Enable 源节点；
- root 边界必须是 `PortKind::Data` 且使用非保留名；
- 边界名必须是合法标识符；
- 模块端口名不得重复；
- 边界节点必须有且只有一个 port；
- port 的方向、kind、width 必须与边界匹配。

`is_legal_identifier`、`is_reserved`、`boundary_port_name`、`root_source_port_name` 来自 `verilite_core`，用于确保产出可直接被 Verilog 解析。

```mermaid
classDiagram
    class ModulePort {
        +node : NodeId
        +port : PortId
        +name : String
        +direction : Direction
        +width : u32
        +kind : PortKind
    }

    class EmitError {
        +UnknownGraph(GraphId)
        +ParamInvalid(NodeId, String)
        +EnableBoundaryUnsupported(InstancePath)
        +LutXTableUnsupported(NodeId)
    }

    class Emitter {
        +render() String
    }

    ModulePort --> EmitError : "校验失败时抛出"
    Emitter --> ModulePort : "消费端口元信息"
```

**图示来源**
- [naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)
- [emit.rs:1-60](file://verilite-emit/src/emit.rs#L1-L60)

**本节来源**
- [emit.rs:1-200](file://verilite-emit/src/emit.rs#L1-L200)
- [naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)

### 回导互逆（RoundTrip）机制

`verilite-tests/src/roundtrip.rs` 提供了回导互逆的工具链：

- `load_fixture(kind, name)` 从 `fixtures/export_roundtrip/<Case>/<case>.json` 加载 Project。
- `export_and_import(project)` 调用 `emit(project, project.root)`，断言两次导出结果字节级相同（确定性），写入临时 `.v` 文件，调用 `verilite_frontend::import` 解析，删除临时文件，断言诊断中没有 error 级别的条目。
- `assert_round_trip` 包装上述过程并进一步调用 `assert_projects_equivalent`。
- `projects_equivalent` 先比较可达子图集合，再按名字匹配 Graph，最后用 `GraphComparison` 递归比对。
- `GraphComparison.compare` 要求节点数、端口数、连线数完全一致，再通过 `nodes_match` 按参数与端口形状建候选映射，用回溯法完成一一映射，最终用 `wires_match` 校验连线计数是否吻合。
- `port_shape` 提取 `(port.name, direction, width, kind)` 作为比较键。

这保证了「导出 → 导入」不是简单的字符串相同，而是**结构等价**。

```mermaid
flowchart TD
    A(["load_fixture"]) --> B(["emit(project, root)"])
    B --> C{"两次导出相同?"}
    C -->|否| Fail1["panic: repeated export"]
    C -->|是| D(["写出临时 .v 文件"])
    D --> E(["import(&path)"])
    E --> F{"诊断无 error?"}
    F -->|否| Fail2["panic: round-trip import failed"]
    F -->|是| G(["assert_projects_equivalent"])
    G --> H(["reachable_graphs / graphs_equivalent"])
    H --> I(["GraphComparison.wires_match"])
    I --> J(["PASS: projects equivalent"])
```

**图示来源**
- [roundtrip.rs:1-120](file://verilite-tests/src/roundtrip.rs#L1-L120)
- [roundtrip.rs:120-314](file://verilite-tests/src/roundtrip.rs#L120-L314)

**本节来源**
- [roundtrip.rs:1-314](file://verilite-tests/src/roundtrip.rs#L1-L314)

### 产物位置含义

`evidence/reference/<commit>/acceptance/` 是被接受的基准证据目录，其中的关键文件含义如下：

| 文件 | 含义 |
| --- | --- |
| `summary.json` | 本次基准运行的汇总指标，含 commit、dirty_worktree、reference_machine 标志、各 benchmark（b1/b2/b3/b4/b5）的中位数与是否在预算内、物理窗口测量与人工确认状态、acceptance 结论摘要 |
| `environment.json` | 基准机器环境元数据：OS、CPU 名称与核数、总物理内存、GPU 及驱动、分辨率、rustc/cargo/powershell 版本，以及与 NFR 基准配置（i5-12400、16GB、1920×1080）的匹配结果 |
| `commands.txt` | 本次基准实际执行的命令清单，用于可复现实验；从 `git rev-parse HEAD`、`cargo --version` 到各 bench、criterion copy 与启动测量 |
| `criterion/` | Criterion 微基准报告目录，按被测项组织 base/change/new 三份 JSON 与 HTML report |

这些文件共同构成「接受准则的证据包」：`summary.json` 给出结论，`environment.json` 给出上下文，`commands.txt` 给出可复现动作，`criterion/` 给出原始数据。

**本节来源**
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)
- [environment.json:1-26](file://evidence/reference/5ac3f81/environment.json#L1-L26)
- [commands.txt:1-10](file://evidence/reference/5ac3f81/commands.txt#L1-L10)

## 依赖关系分析

```mermaid
graph LR
    WF["check_waveform.py"] --> WF_P["parse_vcd / parse_csv"]
    WF --> WF_G["compare_with_golden"]
    WF --> WF_I["run_icarus"]
    GG["check_golden.py"] --> GG_C["CASES 清单"]
    GG --> GG_N["normalized"]
    APP["app / ui / bridge"] --> WF_EXPORT["waveform_export"]
    WF_EXPORT --> TIME["sim time.rs"]
    WF_EXPORT --> CORE["verilite_core"]
    EMIT["emit.rs"] --> NAMING["naming.rs"]
    EMIT --> CORE
    RT["roundtrip.rs"] --> EMIT
    RT --> FP["frontend import"]
```

**图示来源**
- [waveform_export.rs:1-20](file://verilite-app/src/waveform_export.rs#L1-L20)
- [emit.rs:1-60](file://verilite-emit/src/emit.rs#L1-L60)
- [roundtrip.rs:1-40](file://verilite-tests/src/roundtrip.rs#L1-L40)
- [check_waveform.py:1-40](file://tools/check_waveform.py#L1-L40)
- [check_golden.py:1-60](file://tools/check_golden.py#L1-L60)

**本节来源**
- [waveform_export.rs:1-200](file://verilite-app/src/waveform_export.rs#L1-L200)
- [emit.rs:1-200](file://verilite-emit/src/emit.rs#L1-L200)
- [check_waveform.py:1-508](file://tools/check_waveform.py#L1-L508)
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)

## 性能考虑

以下建议不依赖特定源码行，属于通用优化方向：

- **波形面板迹线上限**：`MAX_TRACES = 64` 已在面板层限制渲染数量，避免随网表规模线性增长导致的帧率下降。对更大场景可配合 zoom 范围裁剪，而非增加渲染预算。
- **时间复杂度**：`collect_signals` 为 O(N+M log M)，其中 N 为 net 数、M 为变更数；VCD/CSV 渲染需对所有 change 排序，复杂度为 O(M log M)。
- **峰值带宽**：VCD 与 CSV 都从零字符串开始累加（`String::new()` / `String::from(...)`），对超大波形应考虑先统计变更条数再 `with_capacity` 预分配，减少中途扩容。
- **Golden 回归耗时**：`TIMEOUT_SECONDS = 120` 对 Icarus 单次运行做了超时保护；批量案例之间共用临时目录，可减少目录创建开销。
- **回导对比开销**：`projects_equivalent` 的节点映射尝试在最坏情况下指数级回退，但通过先按节点参数与端口形状做候选剪枝把搜索空间大幅压缩。

## 疑难排解指南

### CSV / VCD 时间戳不对齐

- **现象**：`check_waveform.py` 报 VCD tick 顺序异常或 `no value at or before tick`。
- **排查**：
  - 检查 golden 表中的 tick 是否严格递增（golden rows 校验要求 `previous.tick < tick`）；
  - 确认导出时工程的时钟配置合理：`primary_cycle_ticks` 取 `clock.period_cycles * 2`，当 `checked_mul` 溢出时变为 `None`，此时 CSV 的 `cycle` 列为空，不会被 `parse_csv` 报错，但若 golden 要求 cycle 列必须为空则会因 T4_05 无主时钟而额外断言。
  - 确认 `render_vcd` 与 `render_csv` 使用的 `changes` 顺序一致（二者都对 `(tick, index)` 做 key 排序），因此不会因时序不一致产生 diff。

### VCD 缺少信号

- **现象**：解析时报 `VCD signal {name} is missing, empty, or not WIDTH bits`。
- **可能原因**：
  - `render_vcd` 仅导出 root 图上已连接的 net；若信号未被连接或未出现在 output 分支中，就不会被列出。
  - `check_waveform.py` 只接受 `OUTPUTS = ("q", "result")` 这两个信号名以外的其他声明会被忽略（`ids[id] = None; continue`），因此如果目标信号名拼写不同会被静默跳过并最终报缺失。
  - `normalize_value` 会在值超长时抛错，过短时右补 0 或 x/z——请确认 golden 中的位宽与 signal width 一致。

### 导出后无法回导

- **现象**：`export_and_import` 抛 `round-trip import failed`。
- **排查**：
  - `naming.rs` 会拒绝重复端口名、非法标识符、reserved name、width 不匹配的边界；查看 `EmitError::ParamInvalid` 的 reason。
  - `emit.rs` 中非 root 图的 Enable 边界会抛 `EnableBoundaryUnsupported`。
  - 若端口推断冲突（control 用法不一致），`validate_boundary_kinds` 会报告 `PortKind is not uniquely inferable`。
  - `import` 阶段的诊断中如果出现 `Severity::Error`，`assert_round_trip` 会中断；建议先在 IDE 打开导出的 Verilog 验证语法。

### Golden 回归失败

- **现象**：`check_golden.py` 输出 `FAIL: {name}: Icarus output differs from *.golden.txt`。
- **排查**：
  - 首先确认 golden 表与激励向量一致（`.golden.txt` 行内每个字段的位宽必须与输出端口一致）；
  - 若 `.golden.txt` 被手动编辑，注意行首注释 `#` 与末尾空白已被 `normalized` 剔除，diff 仅比较有效 token；
  - 如果是新增 RTL（`V1`–`V5` 系列），必须同时在 `<verilog>/` 目录下提供对应的 `.v`，否则会报 missing golden fixture files。

**本节来源**
- [check_waveform.py:1-240](file://tools/check_waveform.py#L1-L240)
- [check_golden.py:60-180](file://tools/check_golden.py#L60-L180)
- [naming.rs:30-120](file://verilite-emit/src/naming.rs#L30-L120)
- [waveform_export.rs:130-170](file://verilite-app/src/waveform_export.rs#L130-L170)

## 结论

- 波形面板以 `WaveSlice` 切片方式消费仿真器的信号历史，`staircase` 把变化序列转换成阶梯折线点，通过 `MAX_TRACES` 控制渲染量，「聚焦」是高亮而非过滤。
- 波形导出 `render_vcd`/`render_csv` 以固定字段与时间单位（VCD 的 `1ns`）输出四态值，便于 `check_waveform.py` 做 VCD ↔ CSV 双向一致性检验以及与 Icarus 的行为对照。
- Golden 回归由 `check_golden.py` 通过 `CASES` 清单驱动，把 `golden.txt` 与 Icarus 执行结果做归一化后的字符串比较；Rust 侧 `t4_05_behavior.rs` 还额外做 byte-identical 的 VCD/CSV 漂移检测。
- `emit.rs` 与 `naming.rs` 共同保证导出的结构可以被 `frontend::import` 原样解析，再由 `roundtrip.rs` 通过节点/端口/连线计数与形态比对完成结构等价判定。
- `evidence/reference/.../acceptance/` 下的 summary、environment、commands、criterion 共同构成可复现的基准证据，支撑 acceptance 结论。

[无需来源，因为本节总结前述已引用内容的要点]

## 附录：一次完整操作示例

以下步骤描述一次「仿真→取样→CSV 导出→Icarus 对照」的完整闭环。命令以仓库根为工作目录。

### 第一步：准备环境

- 安装 Icarus Verilog（需要 `iverilog` 与 `vvp` 可被 `shutil.which` 找到）。
- 准备好 `verilite-tests/fixtures/waveform/` 下的 fixture：`T4_05_behavior.v`（内含 `FIXTURE_MARKER` 分隔的设备代码与 testbench）、`T4_05_behavior.vvec`（激励）、`T4_05_behavior.golden.txt`（期望快照）、`T4_05_behavior.verilite.{vcd,csv}`（已入库的波形产物）。

### 第二步：运行仿真并导出波形

- 构建应用并进入波形界面，选择 root 图。
- 填写导出路径后点击「导出 VCD」或「导出 CSV」。面板会把已应用网表的信号历史经 `collect_signals` 取出，交由 `render_vcd`/`render_csv` 生成文本并写入磁盘。

### 第三步：用 check_waveform.py 做回归

- 只校验 Verilite 输出（不调用 Icarus）：

```bash
python tools/check_waveform.py --verilite-only
```

成功时输出 `PASS: Verilite VCD/CSV match the golden samples and each other`；失败时通过 stderr 打印 `FAIL:` 与具体差异。

- 同时比对 Icarus 行为：

```bash
python tools/check_waveform.py
```

脚本会先用 Icarus 编译 `T4_05_behavior.v`，运行 `vvp` 取得 `t405_behavior.icarus.vcd`，再对 `Icarus VCD` 做 golden 比对。

### 第四步：用 check_golden.py 做多案例 golden 对照

```bash
python tools/check_golden.py
```

该脚本会遍历 `CASES` 中全部案例，分别编译执行，用 `normalized` 去注释并比较 stdout 与 `.golden.txt`，输出每条案例的 `PASS: {name} ({len(actual)} samples)` 或 `FAIL:` 与 unified diff。

### 第五步：用 Rust 侧测试再做一轮结构级验证

```bash
cargo test -p verilite-tests t4_05_behavior
cargo test -p verilite-tests t4_05_golden
cargo test -p verilite-tests roundtrip
```

`t4_05_behavior` 会断言 emit 输出未漂移、测试bench 包含预期的 `$test$plusargs("dump_vcd")` 与 `$dumpvars`，并且导出的 VCD/CSV 与入库文件字节一致；`t4_05_golden` 直接跑仿真并逐项断言 snapshot；`roundtrip` 则批量驱动 export → import → 结构等价判断。

### 第六步：归档证据

把本次运行产生的产物放入 `evidence/reference/<commit>/acceptance/`：

- `summary.json`：记录 commit、基准指标与 acceptance 结论；
- `environment.json`：记录机器软硬件环境与基准配置匹配情况；
- `commands.txt`：记录实际执行的命令，保证可复现；
- `criterion/`：Criterion 报告的 base / change / new JSON 与 HTML。

**本节来源**
- [check_waveform.py:470-508](file://tools/check_waveform.py#L470-L508)
- [check_golden.py:60-180](file://tools/check_golden.py#L60-L180)
- [t4_05_behavior.rs:120-222](file://verilite-tests/tests/t4_05_behavior.rs#L120-L222)
- [t4_05_golden.rs:120-241](file://verilite-tests/tests/t4_05_golden.rs#L120-L241)
- [summary.json:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)
- [commands.txt:1-10](file://evidence/reference/5ac3f81/commands.txt#L1-L10)