# Golden 与回归验证

<cite>
**本文引用的文件**
- [check_golden.py](file://tools/check_golden.py)
- [check_waveform.py](file://tools/check_waveform.py)
- [test_check_golden.py](file://tools/test_check_golden.py)
- [test_check_waveform.py](file://tools/test_check_waveform.py)
- [emit.rs](file://verilite-emit/src/emit.rs)
- [naming.rs](file://verilite-emit/src/naming.rs)
- [lib.rs（emit）](file://verilite-emit/src/lib.rs)
- [roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [t4_05_golden.rs](file://verilite-tests/tests/t4_05_golden.rs)
- [summary.json（commit 5ac3f81）](file://evidence/reference/5ac3f81/summary.json)
- [environment.json（commit 5ac3f81）](file://evidence/reference/5ac3f81/environment.json)
- [commands.txt（commit 5ac3f81）](file://evidence/reference/5ac3f81/commands.txt)
- [b4-windows-startup.json（commit 7f9a0a3）](file://evidence/reference/7f9a0a3/b4-windows/b4-windows-startup.json)
- [summary.json（commit cc273b7）](file://evidence/reference/cc273b7/acceptance/summary.json)
- [manifest.json](file://evidence/ci/manifest.json)
- [check_reference_evidence.py](file://tools/check_reference_evidence.py)
- [V1_half_adder.golden.txt](file://verilite-tests/fixtures/waveform/V1_half_adder.golden.txt)
- [V1_half_adder.vvec](file://verilite-tests/fixtures/waveform/V1_half_adder.vvec)
- [V1_half_adder_tb.v](file://verilite-tests/fixtures/waveform/V1_half_adder_tb.v)
- [T4_05_behavior.golden.txt](file://verilite-tests/fixtures/waveform/T4_05_behavior.golden.txt)
- [T4_05_behavior.verilite.csv](file://verilite-tests/fixtures/waveform/T4_05_behavior.verilite.csv)
</cite>

## 目录

1. [简介](#简介)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [详细组件分析](#详细组件分析)
6. [依赖关系分析](#依赖关系分析)
7. [性能考虑](#性能考虑)
8. [故障排查指南](#故障排查指南)
9. [结论](#结论)
10. [附录：一次完整示例](#附录一次完整示例)

## 简介

本仓库的“Golden 与回归验证”体系分为两条主线：

- **外部参考机黄金表路线**：使用 Icarus Verilog 对 `fixtures/waveform`、`fixtures/verilog` 下的被测工程和测试台执行仿真，把 `*_tb.v` 的标准输出与提交的 `*.golden.txt` 做归一化 diff。  
- **内部工具与结构回归路线**：Verilite 自身导出 Verilog，再重新导入为 `CircuitGraph`，断言节点、端口和连线的一致性；同时检查 VCD 与 CSV 输出在指定时间刻度上的值是否一致。

这两个方向共同构成可复现的验收证据链：从 `.v` 设计 → `.vvec` 激励 → golden 文本 → Icarus 或 Verilite 波形，再到提交产物、环境描述和执行命令清单。

## 项目结构

```mermaid
graph TB
    subgraph "黄金向量与期望"
        GF["waveform/*.v"]
        GTB["waveform/*_tb.v"]
        GVVEC["waveform/*.vvec"]
        GTXT["waveform/*.golden.txt"]
        GVERILOG["verilog/V*_*.v"]
    end

    subgraph "工具脚本"
        CGP["tools/check_golden.py"]
        CWP["tools/check_waveform.py"]
        CRE["tools/check_reference_evidence.py"]
    end

    subgraph "Verilite 实现"
        ERT["verilite-emit::emit()"]
        NRN["verilite-emit::naming"]
        RTS["verilite-tests::roundtrip"]
        T4G["tests/t4_05_golden.rs"]
    end

    subgraph "验收证据"
        SUMM["evidence/reference/*/summary.json"]
        ENV["evidence/reference/*/environment.json"]
        CMDS["evidence/reference/*/commands.txt"]
        WINJSON["b4-windows-startup.json"]
        MANIFEST["evidence/ci/manifest.json"]
    end

    CGP --> GF
    CGP --> GTB
    CGP --> GVERILOG
    CGP --> GTXT
    CGP --> GVVEC

    CWP --> GTXT
    CWP --> GVERILOG
    CWP --> GTB

    RTS --> ERT
    RTS --> NRN

    T4G --> GF
    T4G --> GVVEC
    T4G --> GTXT

    CRE --> SUMM
    CRE --> WINJSON
    MANIFEST --> SUMM
```

**图表来源**
- [check_golden.py:12-56](file://tools/check_golden.py#L12-L56)
- [check_waveform.py:11-22](file://tools/check_waveform.py#L11-L22)
- [emit.rs:22-38](file://verilite-emit/src/emit.rs#L22-L38)
- [roundtrip.rs:38-77](file://verilite-tests/src/roundtrip.rs#L38-L77)
- [t4_05_golden.rs:220-241](file://verilite-tests/tests/t4_05_golden.rs#L220-L241)
- [check_reference_evidence.py:84-112](file://tools/check_reference_evidence.py#L84-L112)

### 关键路径常量与用例配置

`tools/check_golden.py` 通过模块级常量定位根目录、波形夹具和补充 verilog 目录，并把每个 golden 用例登记为元组：

| 字段 | 含义 | 示例值 |
|---|---|---|
| `name` | 测试用例名 | `V1_half_adder` |
| `testbench` | Icarus 测试台文件 | `V1_half_adder_tb.v` |
| `golden` | 期望文本 | `V1_half_adder.golden.txt` |
| `sources` | 被测顶层之外还需编译的 `.v` 文件 | [`verilite-tests/fixtures/verilog/V1_half_adder.v`](file://verilite-tests/fixtures/verilog/V1_half_adder.v) |

该列表还包含不依赖 `verilog/` 目录的用例，例如 `counter4`、`T4_05_behavior`，它们直接以 `waveform/` 中的 `.v` 作为被测源。

**章节来源**
- [check_golden.py:12-56](file://tools/check_golden.py#L12-L56)
- [check_golden.py:58-68](file://tools/check_golden.py#L58-L68)

## 核心组件

### Icarus Golden 校验器

`tools/check_golden.py` 是整个 golden 流程的主入口。它的行为可以概括为五个阶段：

1. **输入完整性检查**：遍历所有用例的测试台、golden 文件和附加 `.v` 源文件，缺失任一文件就打印失败清单并返回退出码 `1`。
2. **工具发现**：查找系统 PATH 中的 `iverilog` 和 `vvp`。两者均缺失时返回退出码 `2`，这使 CI 能够区分“fixture 不全”与“环境未安装工具”。
3. **编译**：对每个用例执行 `iverilog -g2012`，输出临时目录下的 `*.vvp` 可执行目标。源码顺序为“附加 `.v` 源 + 测试台”。
4. **仿真**：运行 `vvp` 并捕获标准输出。超时或返回非零状态都会记录失败；OSError 会被包装为带退出码 `127` 的结果。
5. **归一化比较**：按行切分仿真输出，先移除首个 `#` 及之后的注释内容，再统一空白符。随后读取 UTF-8 BOM 兼容的 golden 文件并逐行比较。

Golden 校验失败的判定规则如下：

| 情形 | 错误信息特征 | 退出码 |
|---|---|---|
| 缺少 fixture 文件 | `missing golden fixture files` | `1` |
| `iverilog` 不可用或 `vvp` 不可用 | `missing iverilog, vvp` | `2` |
| 临时目录创建失败 | `cannot create golden temporary directory` | `1` |
| `iverilog` 超时 | `iverilog timed out after 120s` | `1` |
| `iverilog` 返回非零 | `iverilog exited <code>` | `1` |
| `vvp` 超时 | `vvp timed out after 120s` | `1` |
| `vvp` 返回非零 | `vvp exited <code>` | `1` |
| golden 文件无法读取 | `cannot read golden table ...` | `1` |
| golden 文件被解析为空表格 | `empty golden table` | `1` |
| 实际输出与 golden 不一致 | `Icarus output differs from *.golden.txt`，并输出 unified diff | `1` |

全部用例通过后打印 `PASS: all N Icarus golden cases`，主进程以 `sys.exit(main())` 返回 `0`。

归一化函数是 diff 稳定性的关键：它忽略 `#` 开头的行内注释、合并连续空白，因此测试台中额外的调试输出不会影响结果，只要时序列、信号名和位串顺序一致即可。

**章节来源**
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)
- [test_check_golden.py:39-260](file://tools/test_check_golden.py#L39-L260)

### 波形一致性校验器

`tools/check_waveform.py` 负责把 Icarus 和 Verilite 产生的波形统一到同一个 golden 样本上进行比较。它默认处理以下输入：

| 输入 | 路径常量 | 用途 |
|---|---|---|
| Golden 期望 | `T4_05_behavior.golden.txt` | 定义 tick、`q=`、`result=` 的期望组合态 |
| Icarus 测试台 | `T4_05_behavior.v` | 可选，用于再生成 Icarus VCD |
| Verilite VCD | `T4_05_behavior.verilite.vcd` | 待测 Verilite 波形 |
| Verilite CSV | `T4_05_behavior.verilite.csv` | 待测 Verilite 波形表格 |

其核心比较逻辑分为三部分：

1. **解析 golden 表**：要求每行首列为严格递增的十进制 tick，剩余字段必须为 `名称=位串`。当前只接受 `q` 和 `result` 两个信号，且位宽必须等于固定宽度 `WIDTH = 4`。空表格或重复信号会抛出明确的 `ValueError`。
2. **解析 Verilite VCD**：匹配 `$timescale`、`$var`、`$enddefinitions $end`、`$dumpvars`、`$end` 等声明。变量声明支持 Icarus 风格的多行拆分；只保留 `q` 和 `result` 的输出信号，其他测试台内部信号被丢弃。数值前导补零后进入 `(tick, value)` 变更历史。
3. **解析 Verilite CSV**：要求列名为 `tick,cycle,signal,value`，且由于 `T4_05_behavior` 没有主时钟，`cycle` 必须为空。每一行同样被转换为信号变更历史。

比较过程使用 `sample(changes, tick)` 取 tick 之前最近的赋值；若 golden 中某个 tick 对应的信号尚未变化，则报错。`compare_with_golden()` 分别报告 Verilite VCD 和 CSV 的偏差，`compare_verilite()` 则断言二者在同一信号的变更序列上完全一致。

默认主流程为：

```mermaid
flowchart TD
    Start(["check_waveform.py main"]) --> ParseArgs["解析 --verilite-only"]
    ParseArgs --> CheckFiles["检查 golden / Verilite VCD / Verilite CSV"]
    CheckFiles -->|缺失| FailMissing["输出 FAIL 并返回 1"]
    CheckFiles --> ParseBoth["解析 Verilite VCD 与 CSV"]
    ParseBoth --> ToGolden["与 golden_samples 对齐采样"]
    ToGolden --> SameCheck["VCD 与 CSV 交叉比对"]
    SameCheck --> AnyError{"存在差异？"}
    AnyError -->|是| PrintErrors["输出 unified_diff 或具体行号"]
    PrintErrors --> ReturnOne["返回 1"]
    AnyError -->|否| VeriliteOnly{"是否只检查 Verilite？"}
    VeriliteOnly -->|是| PassVerilite["PASS: Verilite VCD/CSV match the golden samples and each other"]
    PassVerilite --> ReturnZero["返回 0"]
    VeriliteOnly -->|否| RunIcarus["调用 iverilog/vvp 生成 Icarus VCD"]
    RunIcarus --> CompareIcarus["与同一份 golden 样本比较"]
    CompareIcarus --> Result["PASS: Icarus VCD matches the golden samples"]
```

**图表来源**
- [check_waveform.py:11-22](file://tools/check_waveform.py#L11-L22)
- [check_waveform.py:35-69](file://tools/check_waveform.py#L35-L69)
- [check_waveform.py:398-508](file://tools/check_waveform.py#L398-L508)

**章节来源**
- [check_waveform.py:1-508](file://tools/check_waveform.py#L1-L508)
- [test_check_waveform.py:1-200](file://tools/test_check_waveform.py#L1-L200)

### 导出、命名与往返对比

`verilite-emit` 将 `CircuitGraph` 结构化为 Verilog。公共 API 是 `verilite-emit/src/lib.rs` 暴露的 `emit(project, graph)`，它负责收集子图、拒绝不支持的使能边界、按子图渲染模块，并在非根图中加入必要的 stub 模块。

`emit.rs` 对外部的主要错误类型包括：

| 错误 | 触发场景 |
|---|---|
| `UnknownGraph` | 引用不存在的图编号 |
| `ParamInvalid { node, reason }` | 端口形状、边界 port kind 或参数非法 |
| `EnableBoundaryUnsupported` | 非根模块的 Enable 边界 |
| `LutXTableUnsupported` | LUT 表中含 X |

命名由 `naming.rs` 保证。`module_ports(project, graph)` 按 `emission_order` 决定端口顺序，并为 Clock、Reset、Enable 分配根信号端口名称，同时：

- 阻止非根图中出现 Clock/Reset/Enable 源节点；
- 要求根图边界为 `PortKind::Data` 且端口名不使用保留字；
- 验证端口名符合 Verilog 标识符规则；
- 检查名称去重、单端口约束、方向、kind 和位宽一致。

`roundtrip.rs` 把这些能力串联起来：

1. `export_and_import(project)` 调用 `emit()` 生成临时 `.v`，写入环境变量临时目录，再用 `verilite_frontend::import` 重新加载。
2. 断言两次导出字节相同，证明 emit 是无副作用的确定性操作。
3. 断言诊断中没有 `Severity::Error`。
4. `assert_round_trip` 与 `projects_equivalent` 完成结构化等价检查。

等价判断首先比较可达子图数量与名称；随后逐图比较节点数、端口数、线网数；再通过 `nodes_match` 匹配节点 kind、params 和各端口形状；最后用 `wires_match` 校验左右两侧的端点映射与线网宽度计数一致。循环引用通过 `(GraphId, GraphId)` 栈避免重复比较。

```mermaid
sequenceDiagram
    participant Test as "roundtrip 测试"
    participant Emit as "verilite-emit::emit"
    participant FS as "临时文件系统"
    participant Import as "verilite_frontend::import"
    participant Assert as "结构断言"

    Test->>Emit: emit(project, project.root)
    Emit-->>Test: Verilog 文本
    Test->>FS: 写入临时 .v
    Test->>Import: import(&path)
    Import-->>Test: LoadedProject
    Test->>FS: 删除临时 .v
    Test->>Assert: projects_equivalent(left, right)
    Assert-->>Test: nodes / ports / wires 一致性断言
```

**图表来源**
- [emit.rs:22-38](file://verilite-emit/src/emit.rs#L22-L38)
- [naming.rs:24-151](file://verilite-emit/src/naming.rs#L24-L151)
- [roundtrip.rs:38-130](file://verilite-tests/src/roundtrip.rs#L38-L130)
- [roundtrip.rs:200-314](file://verilite-tests/src/roundtrip.rs#L200-L314)

**章节来源**
- [lib.rs（emit）:1-6](file://verilite-emit/src/lib.rs#L1-L6)
- [emit.rs:1-200](file://verilite-emit/src/emit.rs#L1-L200)
- [naming.rs:1-151](file://verilite-emit/src/naming.rs#L1-L151)
- [roundtrip.rs:1-314](file://verilite-tests/src/roundtrip.rs#L1-L314)

### Rust 端 Golden 测试

`t4_05_golden.rs` 提供的是基于 Verilite 仿真器的 golden 测试，用于说明 `V1_half_adder.v` 等设计与 golden 表的对应关系。它以 `Case` 结构描述用例名、`.v`、`.vvec`、输出信号名与位宽、是否带时钟以及最终 tick。

解析 golden 表时要求：

- 每行首列是 `u64` tick；
- 其余字段必须为 `name=bits`；
- 出现未知信号或重复信号时报错；
- 每行信号集合必须覆盖 `outputs` 的全部项；
- tick 必须严格递增。

仿真分支对组合设计采用 `step_event()` + `step_delta()`，并断言每次 tick 推进；对时序设计采用 `step_cycle()`。采样时使用 `query_waveform(signal).changes`，通过 `partition_point(|(tick, _)| *tick <= row.tick)` 取得 tick 前最近的值，然后与 golden 行逐项比较。

这个测试与 Python golden 工具形成互补：Python 版本验证 Icarus 输出，Rust 版本验证 Verilite 内部仿真器的行为。

**章节来源**
- [t4_05_golden.rs:1-241](file://verilite-tests/tests/t4_05_golden.rs#L1-L241)

## 架构总览

```mermaid
graph LR
    A[".v 被测设计"] --> B["fixtures/waveform/*_tb.v"]
    C["fixtures/verilog/V*_*.v"] --> B
    D["fixtures/waveform/*.vvec"] --> B
    B --> E["iverilog -g2012"]
    E --> F["vvp"]
    F --> G["标准化文本"]
    H["*.golden.txt"] --> I["normalize + compare"]
    G --> I
    I --> J{"一致？"}
    J -->|是| K["PASS"]
    J -->|否| L["FAIL：unified diff"]

    M["CircuitGraph"] --> N["emit.project / root"]
    N --> O["临时 Verilog"]
    O --> P["frontend::import"]
    P --> Q["LoadedProject"]
    Q --> R["reachable_graphs"]
    R --> S["graphs_equivalent"]
    S --> T["nodes / ports / wires / wires_match"]
```

**图表来源**
- [check_golden.py:78-170](file://tools/check_golden.py#L78-L170)
- [check_waveform.py:420-508](file://tools/check_waveform.py#L420-L508)
- [roundtrip.rs:98-130](file://verilite-tests/src/roundtrip.rs#L98-L130)
- [roundtrip.rs:132-200](file://verilite-tests/src/roundtrip.rs#L132-L200)

## 详细组件分析

### Golden 流程：case 生命周期

```mermaid
flowchart TD
    Start(["main()"]) --> CheckFixture["input_paths(): 检查测试台 / golden / 附加源"]
    CheckFixture --> FixtureOK{"全部存在？"}
    FixtureOK -->|否| Exit1A["输出 missing golden fixture files<br/>返回 1"]
    FixtureOK -->|是| WhichTool["shutil.which('iverilog' / 'vvp')"]
    WhichTool --> ToolOK{"都可用？"}
    ToolOK -->|否| Exit2["输出 missing tool names<br/>返回 2"]
    ToolOK -->|是| MakeTemp["tempfile.TemporaryDirectory"]
    MakeTemp --> TempOK{"成功？"}
    TempOK -->|否| Exit1B["输出 cannot create golden temporary directory<br/>返回 1"]
    TempOK -->|是| Compile["iverilog -g2012 -o tmp/name.vvp sources testbench"]
    Compile --> CompileOK{"超时或返回码非零？"}
    CompileOK -->|是| FailCompile["记录失败并继续下一个用例"]
    CompileOK -->|否| RunVVP["vvp tmp/name.vvp"]
    RunVVP --> RunOK{"超时或返回码非零？"}
    RunVVP -->|否| Normalize["normalized(executed.stdout)"]
    RunOK -->|否| FailRun["记录失败"]
    Normalize --> ReadGolden["读 utf-8-sig golden"]
    ReadGolden --> GoldenOK{"非空且一致？"}
    GoldenOK -->|否| FailDiff["记录 failure 并打印 unified_diff"]
    GoldenOK -->|是| ReportPass["PASS: name (samples)"]
    ReportPass --> Next{"还有用例？"}
    FailCompile --> Next
    FailRun --> Next
    FailDiff --> Next
    Next -->|是| Compile
    Next -->|否| Final{"failures > 0？"}
    Final -->|是| FinalFail["FAIL: N golden case(s)<br/>返回 1"]
    Final -->|否| FinalPass["PASS: all N cases<br/>返回 0"]
```

**图表来源**
- [check_golden.py:78-180](file://tools/check_golden.py#L78-L180)

### 夹具结构与关系

`verilite-tests/fixtures/waveform/` 下至少包含三类对象：

| 后缀 | 文件类型 | 作用 |
|---|---|---|
| `.v` | 被测设计或独立综合源 | 如 `counter4.v`、`T4_05_behavior.v` |
| `_tb.v` | Icarus 测试台 | 驱动被测设计、打印波形、加载 `.vvec` |
| `.vvec` | 激励向量 | 描述时钟、复位、输入、toggle 等激励 |
| `.golden.txt` | 期望文本 | 每行以 tick 开头，附带 `信号=位串` |
| `.verilite.csv` | Verilite 导出表格 | 供 `check_waveform.py` 与 VCD、golden 对齐 |
| `.verilite.vcd` | Verilite VCD | 供 `check_waveform.py` 解析 |

其中 `counter4.v`、`counter4.golden.txt` 和 `V3_counter4_tb.v` 是一个简单计数器用例的三方；而 `V1_half_adder_tb.v`、`V2_ripple_adder_tb.v`、`V4_shift8_tb.v`、`V5_two_level_tb.v` 则复用 `fixtures/verilog/` 中的 `.v`，并通过 `check_golden.py` 中的 `CASES` 列表显式传入。

`T4_05_behavior.*` 系列既是 Icarus golden 的用例，也是波形一致性检查的基准：`T4_05_behavior.golden.txt` 同时被 `check_waveform.py` 的 golden 样本解析器和 `t4_05_golden.rs` 的 golden 表解析器消费。

**章节来源**
- [check_golden.py:20-56](file://tools/check_golden.py#L20-L56)
- [check_waveform.py:11-22](file://tools/check_waveform.py#L11-L22)
- [t4_05_golden.rs:100-158](file://verilite-tests/tests/t4_05_golden.rs#L100-L158)

### 互逆回归的断言边界

`roundtrip.rs` 的等价检查并不比较原始 JSON，也不比较生成的 Verilog 字符串；它只断言“语义结构的稳定性”，从而降低无关格式噪声导致的回归噪声：

| 断言层次 | 检查内容 | 失败语义 |
|---|---|---|
| 导出幂等 | `emit(project, root)` 两次返回相同字符串 | 命名或遍历顺序不稳定 |
| 保存/加载 | `project.to_json()` → `from_json()` → `to_json()` | JSON 序列化不稳定 |
| 子图等价 | 名称集合相等、各图结构递归比较 | 新增或重排子图未被捕获 |
| 节点等价 | kind、params、ports 数量和端口形状 | 节点重构异常 |
| 子模块递归 | `NodeKind::Submodule` 的目标图编号 | 实例连接丢失 |
| 线网等价 | 左端映射到右端、端口序号对应、宽度一致、计数耗尽 | 连接拓扑改变 |
| 循环保护 | `(left_id, right_id)` 栈 | 防止重复比较导致栈溢出 |

`node_port_kind` 把 Clock、Reset、Enable 明确映射为对应 port kind，`module_ports` 进一步限制非根图中的 source 节点，这两条共同保证了导出的 Verilog 具有稳定的端口布局，而不是依赖 hash map 插入顺序。

**章节来源**
- [roundtrip.rs:38-130](file://verilite-tests/src/roundtrip.rs#L38-L130)
- [roundtrip.rs:190-314](file://verilite-tests/src/roundtrip.rs#L190-L314)
- [naming.rs:24-151](file://verilite-emit/src/naming.rs#L24-L151)

### 参考机验收产物的字段含义

#### summary.json

`evidence/reference/{commit}/summary.json` 是一层面向验收决策的摘要。以 commit `5ac3f81` 为例：

| 字段 | 含义 |
|---|---|
| `commit` | 采集时的代码提交 |
| `dirty_worktree` | 工作树是否存在未提交改动 |
| `reference_machine` | 是否视为参考机器 |
| `b1_proxy_mean_ms` | B1 代理均值耗时 |
| `b1_proxy_peak_ms` | B1 代理峰值耗时 |
| `b1_proxy_within_budget` | B1 是否在预算内 |
| `b2_median_ms` | B2 模拟指标中位数 |
| `b2_within_budget` | B2 是否在预算内 |
| `b3_core_median_ms` | B3 core 指标中位数 |
| `b3_gui_first_frame_ms` | B3 GUI 首帧时间 |
| `b3_proxy_within_budget` | B3 是否在预算内 |
| `b4_proxy_ms` | B4 代理时间 |
| `b4_proxy_within_budget` | B4 是否在预算内 |
| `b5_rss_bytes` | B5 内存峰值 |
| `b5_within_budget` | B5 是否在预算内 |
| `physical_window_measured` | 是否物理窗口测量 |
| `human_signoff_complete` | 是否完成人工签署 |
| `acceptance` | 验收结论文本 |

另一个版本 `cc273b7/acceptance/summary.json` 增加了 `human_signoff_required`、`acceptance_basis`，用以记录从“需要人工签署”变更为“自动化参考机测量即满足验收条件”的规则调整。

#### environment.json

`evidence/reference/{commit}/environment.json` 固化硬件、系统和工具链环境，避免日后把硬件差异误判为产品缺陷。关键字段包括：

| 字段 | 含义 |
|---|---|
| `commit`、`dirty_worktree` | 代码基线 |
| `os` | Windows 版本 |
| `cpu.Name`、`NumberOfCores`、`NumberOfLogicalProcessors` | CPU 物理核与逻辑线程 |
| `total_physical_memory_gb` | 物理内存 |
| `gpu.Name`、`gpu.DriverVersion` | GPU 型号与驱动 |
| `resolution` | 显示分辨率 |
| `rustc`、`cargo`、`powershell` | 工具链版本 |
| `matches_i5_12400`、`matches_16gb_class`、`matches_1920x1080` | 参考设备匹配结果 |
| `matches_nfr_03`、`po_approved_reference_deviation` | PO 批准的偏离 |
| `is_reference_machine`、`reference_basis` | 参考机器结论与依据 |

#### commands.txt

`evidence/reference/{commit}/commands.txt` 是线性重建证据的命令清单。commit `5ac3f81` 记录的顺序为：

1. `git rev-parse HEAD`
2. `git status --porcelain`
3. `rustc --version`
4. `cargo --version`
5. `runtime_bench.exe b1 b1-proxy.json`
6. `runtime_bench.exe b3 b3-proxy.json`
7. `cargo bench -p verilite-tests --bench b2_b3`
8. 复制 criterion report
9. `runtime_bench.exe b5 b5.json`
10. 以 `VERILITE_STARTUP_OUTPUT` 启动 `verilite.exe` 生成 b4-proxy

CI 可据此精确回放，而不再依赖不稳定的 shell 会话。

#### b4-windows-startup.json

该文件不是 `5ac3f81` 的顶层产物，而是 `evidence/reference/{commit}/b4-windows/b4-windows-startup.json`。以 `7f9a0a3` 为例，其顶层字段包括：

| 字段 | 含义 |
|---|---|
| `schema_version` | 数据结构版本 |
| `benchmark` | `B4` |
| `mode` | `windows_shell_execute_to_visible_main_window` |
| `launch_method` | ShellExecute via `os.startfile` |
| `measurement` | 首次有正窗体区域的 Win32 可见主窗口 |
| `limit_ms` | 2000.0 毫秒上限 |
| `summary.sample_count` | 采样次数 |
| `summary.min_ms` / `summary.max_ms` / `summary.mean_ms` | 统计结果 |
| `summary.within_budget`、`summary.all_within_budget` | 单次及整体是否在预算内 |
| `samples[*].elapsed_ms` | 单次耗时 |
| `samples[*].pid`、`window_handle`、`window_handle_hex` | 进程与窗口句柄 |
| `samples[*].window_title` | 预期为 `"Verilite"` |
| `samples[*].width`、`samples[*].height` | 窗口尺寸 |
| `samples[*].closed_cleanly`、`forced_terminated` | 清理结果 |
| `automated_window_visibility_measured` | 是否为自动化可见性证据 |
| `limitations` | 不能代替物理双击手势等限制 |
| `provenance.collector_sha256`、`binary_sha256` | 收集脚本与二进制校验值 |

#### CI manifest 的消费方式

`evidence/ci/manifest.json` 列出预期 job、归档策略、累计 `run_count`，以及每个 GitHub Actions run 的 `run_id`、`commit`、`directory` 与 `sha256`。它让 CI 产物可审计并可按需关联到具体提交；而 `tools/check_reference_evidence.py` 则确保 `evidence/reference` 目录下每个文件都在某份 `SHA256SUMS.txt` 中恰好出现过一次，不允许绝对路径、回溯路径或重复条目。

```mermaid
classDiagram
    class SummaryJson {
        +string commit
        +bool dirty_worktree
        +bool reference_machine
        +number b1_proxy_mean_ms
        +number b1_proxy_peak_ms
        +bool b1_proxy_within_budget
        +number b2_median_ms
        +bool b2_within_budget
        +number b3_core_median_ms
        +number b3_gui_first_frame_ms
        +bool b3_proxy_within_budget
        +number b4_proxy_ms
        +bool b4_proxy_within_budget
        +number b5_rss_bytes
        +bool b5_within_budget
        +bool physical_window_measured
        +bool human_signoff_complete
        +string acceptance
    }

    class EnvironmentJson {
        +string commit
        +bool dirty_worktree
        +string os
        +object cpu
        +number total_physical_memory_gb
        +object gpu
        +string resolution
        +string rustc
        +string cargo
        +string powershell
        +bool matches_nfr_03
        +bool po_approved_reference_deviation
        +bool is_reference_machine
        +string reference_basis
    }

    class B4WindowsStartupJson {
        +number schema_version
        +string benchmark
        +string mode
        +string launch_method
        +string measurement
        +float limit_ms
        +object summary
        +array samples
        +bool automated_window_visibility_measured
        +string acceptance
        +array limitations
        +object provenance
    }

    class SummaryCc273b7 {
        +string commit
        +bool dirty_worktree
        +bool reference_machine
        +string acceptance_basis
        +bool human_signoff_complete
        +bool human_signoff_required
    }

    SummaryJson <.. B4WindowsStartupJson : "同属 reference evidence"
    EnvironmentJson <.. B4WindowsStartupJson : "同属 reference evidence"
    SummaryCc273b7 <.. SummaryJson : "验收结论演进"
```

**图表来源**
- [summary.json（commit 5ac3f81）:1-20](file://evidence/reference/5ac3f81/summary.json#L1-L20)
- [environment.json（commit 5ac3f81）:1-26](file://evidence/reference/5ac3f81/environment.json#L1-L26)
- [b4-windows-startup.json（commit 7f9a0a3）:1-153](file://evidence/reference/7f9a0a3/b4-windows/b4-windows-startup.json#L1-L153)
- [summary.json（commit cc273b7）:1-22](file://evidence/reference/cc273b7/acceptance/summary.json#L1-L22)

**章节来源**
- [check_reference_evidence.py:1-112](file://tools/check_reference_evidence.py#L1-L112)
- [commands.txt（commit 5ac3f81）:1-10](file://evidence/reference/5ac3f81/commands.txt#L1-L10)
- [manifest.json:1-200](file://evidence/ci/manifest.json#L1-L200)

## 依赖关系分析

```mermaid
graph LR
    CheckGolden["tools/check_golden.py"] --> Icarus["iverilog / vvp"]
    CheckWave["tools/check_waveform.py"] --> Icarus
    CheckWave --> GoldenTxt["T4_05_behavior.golden.txt"]
    CheckWave --> VeriliteVCD["T4_05_behavior.verilite.vcd"]
    CheckWave --> VeriliteCSV["T4_05_behavior.verilite.csv"]

    Roundtrip["verilite-tests/src/roundtrip.rs"] --> EmitLib["verilite-emit/lib.rs"]
    EmitLib --> EmitMod["verilite-emit/src/emit.rs"]
    EmitLib --> NamingMod["verilite-emit/src/naming.rs"]
    Roundtrip --> Frontend["verilite_frontend::import"]

    GoldenRs["tests/t4_05_golden.rs"] --> Sim["verilite_sim::Simulator"]
    GoldenRs --> GoldenTxt
    GoldenRs --> VerilogFix["fixtures/verilog/*.v"]

    RefEvidence["tools/check_reference_evidence.py"] --> Reference["evidence/reference/**/*"]
```

**图表来源**
- [check_golden.py:78-170](file://tools/check_golden.py#L78-L170)
- [check_waveform.py:420-508](file://tools/check_waveform.py#L420-L508)
- [roundtrip.rs:1-20](file://verilite-tests/src/roundtrip.rs#L1-L20)
- [emit.rs:1-8](file://verilite-emit/src/emit.rs#L1-L8)
- [check_reference_evidence.py:8-16](file://tools/check_reference_evidence.py#L8-L16)

### 耦合与风险点

- `check_golden.py` 与 Icarus 版本之间存在隐式契约：`-g2012`、`vvp` 标准输出格式和 `*.golden.txt` 的归一化结果。
- `check_waveform.py` 强绑定 `T4_05_behavior.golden.txt` 中恰好两个 4 位宽信号，新增输出需要在多个常量处同步更新。
- `roundtrip.rs` 的等价算法复杂度随节点数和候选匹配增加；大型工程中建议优先缩小受影响的子图。
- `check_reference_evidence.py` 禁止 SHA-256SUMS 中出现重复条目和任意相对路径攻击形式，因此提交证据时必须注意清理。

## 性能考虑

Golden 和波形回归都是 I/O 与字符串处理密集型任务，真正影响时间的主要是 Icarus 编译与仿真。

| 关注点 | 现状 | 建议 |
|---|---|---|
| 工具超时 | 120 秒 | 复杂 `.vvec` 或大工程应提前确认 Icarus 资源占用 |
| 输出解码 | `errors="replace"` | 已有替换容错；不应把非法字节改造成合法 golden |
| golden 表规模 | 按 tick 扫描 + 最近值二分 | 保持 golden tick 单调递增，否则解析器直接拒绝 |
| VCD 解析 | 单遍流式匹配 | 允许 `$comment`、多行 `$var`，但不接受 `$enddefinitions` 之后新增的 var |
| roundtrip | 节点候选匹配加哈希计数 | 避免无界 DFS；已用 `(GraphId, GraphId)` 栈保护 |
| 参考证据 | SHA-256 一次性扫描 | 不要手工编辑 `SHA256SUMS.txt` 中的路径顺序 |

## 故障排查指南

### golden 输出不收敛

若 Icarus 始终打印相同 tick 而不前进，最常见原因是：

1. 组合反馈回路导致 `*_tb.v` 中的增量步进没有推进；
2. `.vvec` 中时钟边沿没有被正确激励；
3. `t4_05_golden.rs` 在组合模式下重复调用 `step_event()` 而未推进 delta。

可先用 Python 脚本单独运行 `vvp` 查看原始输出，再与 golden 表对照。`check_golden.py` 会把 stderr 一起打印出来，便于观察 Icarus 警告。

**章节来源**
- [check_golden.py:118-170](file://tools/check_golden.py#L118-L170)
- [t4_05_golden.rs:160-218](file://verilite-tests/tests/t4_05_golden.rs#L160-L218)

### Icarus 版本差异导致的 diff

Icarus 不同版本的 header、注释位置或未使用信号打印可能变化。本项目已通过以下方式缓冲这一风险：

- `normalized()` 仅保留 tick 和 `name=value` 字段；
- 注释前的 `#` 及其后内容被丢弃；
- 额外空白被折叠；
- 若 golden 文件确实需要注释，也应放在 diff 之外或改用 golden 文本约定。

如果仍出现 diff，应先确认真实功能波形是否变化；只有确认是 Icarus 格式化差异时才更新 golden。

**章节来源**
- [check_golden.py:58-68](file://tools/check_golden.py#L58-L68)

### roundtrip 命名不一致

断言失败时应按以下顺序排查：

1. 先看 `emit()` 错误信息，确认是否为 `EnableBoundaryUnsupported` 或 `ParamInvalid`；
2. 再检查端口名是否违反 `is_reserved` 或 `is_legal_identifier`；
3. 再检查非根图中是否新增了 Clock/Reset/Enable 源节点；
4. 最后看 `match_nodes` 是否因端口 direction/kind/width 不匹配而无法建立候选映射。

命名函数还会拒绝重复模块端口名，因此修改端口时也要留意旧名字冲突。

**章节来源**
- [naming.rs:24-151](file://verilite-emit/src/naming.rs#L24-L151)
- [emit.rs:22-38](file://verilite-emit/src/emit.rs#L22-L38)

### VCD 时间偏移

VCD tick 必须非递减，golden tick 必须严格递增。常见错误包括：

- CSV 的 `cycle` 不为空；
- golden 文件中出现小于上一行的 tick；
- `$enddefinitions $end` 之前出现值变化；
- 值出现在 `sample()` 搜索区间之前；
- 时间单位与 golden 样本不一致。

`check_waveform.py` 会在这些情况下输出带来源标签的 `ValueError`，例如 `golden tick precedes`、`VCD signal q is missing`、`expected 1ns timescale`、`no value at or before tick`。

**章节来源**
- [check_waveform.py:35-69](file://tools/check_waveform.py#L35-L69)
- [check_waveform.py:320-419](file://tools/check_waveform.py#L320-L419)

## 结论

这个项目的回归验证由三条独立但互补的链路组成：

- `check_golden.py` 锁定 Icarus 的行为输出；
- `check_waveform.py` 锁定 Verilite 与 Icarus 在选定 tick 上的信号值；
- `roundtrip.rs` 锁定电路结构设计在 export → import 后的拓扑稳定性。

`evidence/reference/{commit}` 中的 `summary.json`、`environment.json`、`commands.txt`、`b4-windows-startup.json`、criterion report 和 `SHA256SUMS.txt` 构成了可审计、可回放、可校验的最终证据。任何涉及波形行为、接口命名或参考机性能变动的提交都应同时考虑这三条链路的副作用。

## 附录：一次完整示例

下面以 `V1_half_adder` 为例，给出 Icarus golden 对照与 Verilite 导出 + roundtrip 的路径。

### 所需 fixture

| 文件 | 角色 |
|---|---|
| [`verilite-tests/fixtures/verilog/V1_half_adder.v`](file://verilite-tests/fixtures/verilog/V1_half_adder.v) | 半加器被测设计 |
| [`verilite-tests/fixtures/waveform/V1_half_adder_tb.v`](file://verilite-tests/fixtures/waveform/V1_half_adder_tb.v) | Icarus 测试台 |
| [`verilite-tests/fixtures/waveform/V1_half_adder.vvec`](file://verilite-tests/fixtures/waveform/V1_half_adder.vvec) | 输入激励 |
| [`verilite-tests/fixtures/waveform/V1_half_adder.golden.txt`](file://verilite-tests/fixtures/waveform/V1_half_adder.golden.txt) | `co`、`so` 的期望值 |

### Icarus golden 步骤

1. 保证系统 PATH 中有 `iverilog` 和 `vvp`。
2. 运行 `tools/check_golden.py`。
3. 脚本会从 `CASES` 找到 `("V1_half_adder", "V1_half_adder_tb.v", "V1_half_adder.golden.txt", [VERILOG/V1_half_adder.v])`。
4. 先编译 `iverilog -g2012 -o <tmp>/V1_half_adder.vvp verilite-tests/fixtures/verilog/V1_half_adder.v verilite-tests/fixtures/waveform/V1_half_adder_tb.v`。
5. 再运行 `vvp <tmp>/V1_half_adder.vvp`。
6. 将 `*_tb.v` 的标准输出去除 `#` 注释并压缩空白，得到实际行。
7. 将 golden 表按同样规则归一化。
8. 若两行序列相等，输出 `PASS: V1_half_adder (N samples)`；否则输出 unified diff 并将 failures 计数增一。
9. 全部通过后返回 `0`；任一失败返回 `1`。

如果 `iverilog` 或 `vvp` 找不到，脚本直接返回 `2`，无需生成任何 golden diff。

### Verilite golden 步骤

`t4_05_golden.rs` 中的 `v1_half_adder_matches_golden_table` 使用相同的 fixture 名称：

- `name` 为 `V1_half_adder`；
- `verilog` 为 `V1_half_adder.v`；
- `stimulus` 为 `V1_half_adder.vvec`；
- `outputs` 为 `[("co", 1), ("so", 1)]`；
- `clocked` 为 `false`；
- `final_tick` 为 `4`。

它解析 golden 表，构造 `Simulator`，加载激励，循环推进至 final tick，然后断言 golden 最后一行 tick 等于 final tick，并对 golden 中每一行的 `co`、`so` 取值进行最近 tick 值比对。

### Verilite 导出与 roundtrip 步骤

1. 调用 `verilite_emit::emit(&project, project.root)`，得到 Verilog 文本。
2. 第二次调用 `emit()`，断言两次文本字节一致。
3. 将文本写入临时 `verilite-roundtrip-{pid}-{id}.v`。
4. 调用 `verilite_frontend::import(&path)` 获取 `LoadedProject`。
5. 删除临时文件。
6. 断言没有 `Severity::Error` 诊断。
7. 调用 `projects_equivalent(&original_project, &loaded.project)`。
8. 计算双方 `reachable_graphs`，逐图比较节点数、端口数、线网数、节点 kind、params 和端口形状。
9. 对 `NodeKind::Submodule` 递归比较。
10. 建立 NodeMap，并用 `wires_match` 校验端点映射、端口序号与宽度计数一致。

### 期望结果

| 阶段 | 成功输出 | 失败表现 |
|---|---|---|
| Icarus golden | `PASS: V1_half_adder (N samples)` | `FAIL: V1_half_adder: Icarus output differs from V1_half_adder.golden.txt` 或 `iverilog/vvp exited <code>` |
| Rust golden | 测试通过 | `golden 行缺少 tick`、`golden 出现未知信号`、`golden 在 tick 与 golden 不一致` |
| Roundtrip | 结构断言通过 | `projects are not structurally equivalent`、`repeated export must be byte-identical` |
| Waveform | `PASS: Verilite VCD/CSV match the golden samples and each other` | 具体列出 `Verilite VCD q tick N: expected ..., got ...` |

**章节来源**
- [check_golden.py:20-56](file://tools/check_golden.py#L20-L56)
- [check_golden.py:78-180](file://tools/check_golden.py#L78-L180)
- [t4_05_golden.rs:100-241](file://verilite-tests/tests/t4_05_golden.rs#L100-L241)
- [roundtrip.rs:38-130](file://verilite-tests/src/roundtrip.rs#L38-L130)
- [check_waveform.py:420-508](file://tools/check_waveform.py#L420-L508)