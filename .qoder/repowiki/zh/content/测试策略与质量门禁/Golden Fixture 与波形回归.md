# Golden Fixture 与波形回归

<cite>
**本文档引用的文件**   
- [check_golden.py](file://tools/check_golden.py)
- [test_check_golden.py](file://tools/test_check_golden.py)
- [check_waveform.py](file://tools/check_waveform.py)
- [ci.yml](file://.github/workflows/ci.yml)
- [T4_05_behavior.golden.txt](file://verilite-tests/fixtures/waveform/T4_05_behavior.golden.txt)
- [T4_05_behavior.v](file://verilite-tests/fixtures/waveform/T4_05_behavior.v)
- [V1_half_adder.golden.txt](file://verilite-tests/fixtures/waveform/V1_half_adder.golden.txt)
- [roundtrip.rs](file://verilite-tests/src/roundtrip.rs)
- [t4_05_golden.rs](file://verilite-tests/tests/t4_05_golden.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [架构总览](#架构总览)
5. [关键组件详解](#关键组件详解)
6. [依赖关系分析](#依赖关系分析)
7. [性能考量](#性能考量)
8. [故障排查指南](#故障排查指南)
9. [新增 Golden Fixture 的完整步骤](#新增-golden-fixture-的完整步骤)
10. [结论](#结论)

## 引言

本项目采用 **Golden Fixture（金样夹具）** 机制保障仿真输出确定性：把 RTL、Testbench、期望输出表以及 Verilite 导出的 VCD/CSV 一并纳入版本控制。每次提交都会由 Python 检查器重新编译运行被测设计，并与提交的 golden 文本逐行比较；同时还会校验 VCD 与 CSV 的 tick 时间线一致，并用 Icarus Verilog 独立复现实例交叉验证。

本文面向不具备深层 RTL 背景的读者，以“夹具是什么 → 工具如何工作 → 失败怎么排查 → 如何新增”为主线，给出可直接执行的命令与典型输出样例。

## 项目结构

Fixture 集中存放在 `verilite-tests/fixtures/` 下，划分为三个互补的子树：

| 子目录 | 内容 | 作用 |
| --- | --- | --- |
| `export_roundtrip/<NodeKind>/<name>.json` | 30+ 组 JSON 工程描述（如 `Add/add.json`、`Dff/dff_posedge_sync.json`） | 作为 round-trip 测试的输入与输出断言，保证导出/导入保持字节级稳定 |
| `verilog/*.v` | `V1_half_adder.v`、`V2_ripple_adder.v`、`V3_counter4.v`、`V4_shift8.v`、`V5_two_level.v` | 被 testbench 实例化的被测 RTL |
| `waveform/*` | `*.golden.txt`、`*_tb.v`、`*.vcd`、`*.csv`、`*.vvec` | 波形回归的样本：Icarus 或 Verilite 采样后的真实数据 |

其中 `export_roundtrip` 由 `tools/examples/generate_roundtrip_fixtures.rs` 生成，Rust 侧通过 `fixture_path(kind, name)` 拼接路径并做字节级相等性断言；而 `waveform` 则由 Python 检查器负责执行与比对。

```mermaid
graph TB
    subgraph "夹具根目录 verilite-tests/fixtures"
        RT["export_roundtrip<br/>30+ 组 JSON"]
        RTL["verilog<br/>V1..V5 被测设计"]
        WF["waveform<br/>golden.txt + VCD + CSV + vvec + _tb.v"]
    end

    subgraph "检查工具 tools"
        CG["check_golden.py"]
        CW["check_waveform.py"]
    end

    subgraph "CI .github/workflows"
        CI[".github/workflows/ci.yml<br/>golden job"]
    end

    CG --> RTL
    CG --> WF
    CW --> WF
    CI --> CG
    CI --> CW
```

**图表来源**
- [ci.yml:56-88](file://.github/workflows/ci.yml#L56-L88)
- [check_golden.py:1-30](file://tools/check_golden.py#L1-L30)
- [check_waveform.py:1-25](file://tools/check_waveform.py#L1-L25)

**章节来源**
- [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)
- [roundtrip.rs:1-40](file://verilite-tests/src/roundtrip.rs#L1-L40)

## 核心组件

本节覆盖三类黄金检查入口，它们是同一套“夹具即测试数据”理念的三种切面。

| 组件 | 入口 | 主要职责 | 返回码语义 |
| --- | --- | --- | --- |
| 通用 Golden 检查器 | `tools/check_golden.py` | 编译所有 case 的 testbench，用 `vvp` 运行，与 `*.golden.txt` 逐行对比 | 0 全通过、1 逻辑失败、2 缺少 iverilog/vvp |
| 波形回归检查器 | `tools/check_waveform.py` | 校验 golden table / VCD / CSV 的结构与 tick 有序性，并对齐三者，可选重跑 Icarus | 同上 |
| Golden 单元测试 | `tools/test_check_golden.py` | 对 `normalized()`、`input_paths()`、`run()`、`main()` 进行边界用例回归 | 标准 unittest 退出码 |

三者共同遵守两条约定：
1. 输入以 `CASES` 元组声明式管理，避免硬编码遍历逻辑；
2. 所有外部进程调用都统一封装为 `run(command)`，携带 `timeout=120s` 与 `errors="replace"`。

**章节来源**
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)
- [check_waveform.py:1-508](file://tools/check_waveform.py#L1-L508)
- [test_check_golden.py:1-260](file://tools/test_check_golden.py#L1-L260)

## 架构总览

下面的时序图展示了 `check_golden.py` 从启动到断言的完整流程，包括超时、权限拒绝、缺失二进制等关键分支。

```mermaid
sequenceDiagram
    participant U as "用户 / CI"
    participant M as "check_golden.main()"
    participant T as "TemporaryDirectory"
    participant I as "iverilog"
    participant V as "vvp"
    participant G as "golden.txt"

    U->>M: python tools/check_golden.py
    M->>M: input_paths() 收集全部输入
    alt 存在缺失文件
        M-->>U: FAIL: missing golden fixture files (exit 1)
    else 文件齐全
        M->>M: shutil.which("iverilog"/"vvp")
        alt 缺少任一工具
            M-->>U: FAIL: missing iverilog, vvp (exit 2)
        else 工具可用
            M->>T: TemporaryDirectory(prefix)
            alt 创建失败
                M-->>U: FAIL: cannot create golden temporary directory (exit 1)
            else 成功
                loop 遍历 CASES
                    M->>I: iverilog -g2012 -o <tmp>/name.vvp
                    alt 超时(120s)
                        M-->>U: FAIL: name: iverilog timed out after 120s
                    else 退出码非 0
                        M-->>U: FAIL: name: iverilog exited N
                    else 编译成功
                        M->>V: vvp <tmp>/name.vvp
                        alt 超时(120s)
                            M-->>U: FAIL: name: vvp timed out after 120s
                        else 运行错误
                            M-->>U: FAIL: name: vvp exited N
                        else 正常
                            M->>G: read_text(encoding="utf-8-sig")
                            M->>M: normalized(expected) vs normalized(actual)
                            alt 期望为空
                                M-->>U: FAIL: name: empty golden table
                            else 不一致
                                M-->>U: FAIL: name: Icarus output differs ...
                            else 完全一致
                                M-->>U: PASS: name (N samples)
                            end
                        end
                    end
                end
                M-->>U: PASS: all K Icarus golden cases (exit 0)
            end
        end
    end
```

**图表来源**
- [check_golden.py:60-180](file://tools/check_golden.py#L60-L180)

## 关键组件详解

### check_golden.py —— 通用 Golden 比较器

#### CASES 元组定义

脚本顶部维护一个全局 `CASES` 列表，每个元素是 `(name, testbench, golden, sources)` 四元组：

- `name`：case 名称，也用作可执行文件名前缀；
- `testbench`：位于 `waveform/` 下的 `_tb.v`；
- `golden`：对应的 `*.golden.txt`；
- `sources`：需要额外传给 `iverilog` 的被测 `.v` 路径集合。

示例中第一个 `counter4` 不需要额外源文件，其余 `V*` 系列都把 `VERILOG/` 下的对应设计加入编译清单。

#### normalized() 忽略注释与空白

`normalized(text)` 把输入按行分割后：
1. 用 `line.split("#", 1)[0]` 截掉第一个 `#` 之后的所有内容（即行内注释）；
2. 整体 `strip()` 去首尾空白；
3. 空行直接丢弃；
4. `' '.join(line.split())` 把内部任意空白归一化为单个空格。

这样 golden 表格中的注释与排版差异不会影响比对结果，这也是为什么 golden 文件允许以 `#` 开头的说明行。

#### input_paths() 完整性检查

`input_paths()` 会对每个 case 依次产出：
- `WAVEFORM/testbench`
- `WAVEFORM/golden`
- `*sources` 中的全部被测文件

随后在主函数里用 `[not path.is_file() for path in ...]` 收集缺失项并提前退出，返回码 `1`。这保证一旦漏检某个 fixture，会在任何编译器被启动之前暴露。

#### run() 的 timeout=120s 策略与错误分类

`run(command)` 用 `subprocess.run(..., timeout=TIMEOUT_SECONDS)` 统一包装外部进程：
- 正常完成时返回 `CompletedProcess`；
- 抛出 `subprocess.TimeoutExpired` 时返回 `None`，由上层打印 `timed out after 120s`；
- 抛出 `OSError`（例如权限拒绝）时返回 `returncode=127` 的哑对象，错误信息写入 stderr，上层打印 `iverilog exited 127`。

此外 `lossy_output()` 尝试对 stdout/stderr 配置 `errors="replace"`，避免系统终端不支持 UTF-8 时报错。

#### 返回码语义

| 返回码 | 触发条件 | 典型输出片段 |
| --- | --- | --- |
| `0` | 所有 case 均 PASS | `PASS: all N Icarus golden cases` |
| `1` | 缺文件/临时目录异常/编译失败/运行失败/超时/golden 为空/不匹配 | `FAIL: ... golden case(s)` |
| `2` | `shutil.which` 找不到 `iverilog` 或 `vvp` | `FAIL: missing iverilog, vvp` |

注意返回码 `2` 与 `1` 的区别非常重要：`2` 表示环境缺陷（工具未安装），不应视为代码逻辑问题。

```mermaid
flowchart TD
    Start(["main() 入口"]) --> CheckFiles["input_paths() 校验文件存在"]
    CheckFiles --> FilesOK{"全部存在?"}
    FilesOK -->|"否"| Missing["输出 'missing golden fixture files'<br/>返回 1"]
    FilesOK -->|"是"| WhichTools["shutil.which 查找 iverilog/vvp"]
    WhichTools --> ToolsOK{"两者都有?"}
    ToolsOK -->|"否"| MissingTool["输出 'missing iverilog, vvp'<br/>返回 2"]
    ToolsOK -->|"是"| MkTmp["TemporaryDirectory 创建临时目录"]
    MkTmp --> TmpOK{"创建成功?"}
    TmpOK -->|"否"| TmpFail["输出 'cannot create golden temporary directory'<br/>返回 1"]
    TmpOK -->|"是"| Loop["遍历 CASES"]
    Loop --> Compile["iverilog 编译"]
    Compile --> COK{"返回码 == 0?"}
    COK -->|"否"| CErr["记录失败：超时 / 退出码"]
    COK -->|"是"| Run["vvp 运行"]
    Run --> ROK{"返回码 == 0?"}
    ROK -->|"否"| RErr["记录失败：超时 / 退出码"]
    ROK -->|"是"| Compare["normalized(golden) == normalized(vvp.stdout)"]
    Compare --> EEmpty{"期望为空?"}
    EEmpty -->|"是"| EmptyFail["输出 'empty golden table'"]
    EEmpty -->|"否"| Diff{"是否一致?"}
    Diff -->|"否"| DiffOut["输出 unified_diff"]
    Diff -->|"是"| Pass["输出 'PASS: name (N samples)'"]
    CErr --> More{"还有 case?"}
    RErr --> More
    EmptyFail --> More
    DiffOut --> More
    Pass --> More
    More -->|"是"| Loop
    More -->|"否"| Summary{"failures > 0?"}
    Summary -->|"是"| Sum1["输出 'FAIL: N golden case(s)'<br/>返回 1"]
    Summary -->|"否"| Sum0["输出 'PASS: all N Icarus golden cases'<br/>返回 0"]
```

**图表来源**
- [check_golden.py:60-180](file://tools/check_golden.py#L60-L180)

**章节来源**
- [check_golden.py:1-180](file://tools/check_golden.py#L1-L180)

### test_check_golden.py —— 边界用例覆盖

该模块通过 `unittest` 对 `check_golden` 的内部行为做隔离测试，核心技巧是：
- 使用 `FakeTemporaryDirectory` 替换真正的临时目录，使测试可在只读或无写权限环境运行；
- 用 `patch.object(checker.tempfile, "TemporaryDirectory", ...)` 注入伪造实现；
- 通过 `patch.object(checker.subprocess, "run", side_effect=...)` 模拟不同返回码、超时与 `PermissionError`；
- 通过 `patch.object(checker.shutil, "which", ...)` 控制工具是否存在。

覆盖的边界场景如下：

| 测试方法 | 场景 | 预期 |
| --- | --- | --- |
| `test_normalized_output_ignores_comments_and_whitespace` | 行内有 `# posedge`、多余空格、前导换行 | 返回 `["3 q=0101", "10 result=0011"]` |
| `test_all_committed_cases_reference_existing_inputs` | 遍历 `input_paths()` | 每个路径都必须真实存在 |
| `test_missing_input_fails_before_tool_discovery` | 强制引用不存在的 case | 先报 `missing golden fixture files`，返回 `1` |
| `test_missing_icarus_tools_return_two` | `shutil.which` 全返回 `None` | 返回 `2`，stderr 含 `missing iverilog, vvp` |
| `test_all_committed_cases_pass_with_fake_icarus` | 伪造 `iverilog` 返回 0、`vvp` 回显 golden 内容 | 返回 `0`，且 PASS 行数 = `len(CASES) + 1` |
| `test_compile_and_run_failures_are_reported` | 编译返回 1 / 编译成功但运行返回 1 | 分别出现 `iverilog exited 1` 与 `vvp exited 1` |
| `test_compile_and_run_timeouts_are_reported` | 两次都抛 `TimeoutExpired` | 出现 `iverilog timed out` / `vvp timed out`，且超时参数等于 `checker.TIMEOUT_SECONDS` |
| `test_launch_oserror_is_reported_as_a_named_failure` | 抛 `PermissionError` | 出现 `iverilog exited 127` 与被拒绝原因，不出现在 stdout 的 PASS 行 |
| `test_temporary_directory_creation_failure_is_named` | `TemporaryDirectory` 构造抛 `PermissionError` | 输出 `cannot create golden temporary directory`，无 Traceback，stdout 为空 |
| `test_subprocess_output_uses_replacement_decoding` | 检查 `run()` 调用参数 | `errors="replace"` 存在 |
| `test_replacement_output_is_written_lossily` | 编译器 stderr 含 `\ufffd` | 写入的替代字符为 `?` |
| `test_empty_golden_is_rejected` | golden 只有注释 | 返回 `1`，提示 `empty golden table` |
| `test_utf8_bom_golden_is_accepted` | golden 带 `\xef\xbb\xbf` BOM | 正常通过 |
| `test_invalid_utf8_golden_is_reported_without_a_traceback` | golden 是非法 UTF-8 | 返回 `1`，提示 `cannot read golden table` 与被拒绝原因 |
| `test_golden_diff_is_reported` | 输出与 golden 不同 | 提示 `differs from synthetic.golden.txt` |

**章节来源**
- [test_check_golden.py:1-260](file://tools/test_check_golden.py#L1-L260)

### check_waveform.py —— golden table 严格校验

该脚本除了比较 Icarus VCD 外，还对 golden 表格本身施加严格语法约束。

#### 字段集合与宽度

- `OUTPUTS = ("q", "result")`，固定只关心这两个信号；
- `WIDTH = 4`，所有位宽必须是 4；
- `golden_samples()` 中用 `set(values) != set(OUTPUTS)` 做集合相等判断——即信号名必须**恰好**是 `{q, result}`，不能多也不能少；
- 若解析结果为空或任一位数长度不等于 4，抛出 `ValueError("golden table is empty or has an invalid width")`。

#### tick 有序性与重复信号

- 每次读一行时调用 `parse_tick(fields[0], "golden")`，要求纯 ASCII 十进制数字；
- 若当前 tick 小于上一个，抛出 `ValueError(f"golden tick {tick} precedes tick {previous_tick}")`；
- 对 `fields[1:]` 逐项 `field.partition("=")`，若没有 `=` 抛错；
- 若信号名在同一个 tick 内重复出现，抛 `ValueError(... repeats signal ...)`。

#### validate_value 仅接受 0/1/x/z

`validate_value(value)` 先将值转小写，再检查是否为空或包含不在 `"01xz"` 中的字符，否则抛 `ValueError(f"invalid VCD value {value!r}")`。配合 `normalize_value()`，会把短位串按首位扩展（0 补零、x/z 按自身填充）对齐到目标宽度。

#### VCD 解析规则

`parse_vcd(text)` 是一个状态机，处理以下关键字段：

| 规则 | 检测方式 |
| --- | --- |
| `$var` 变量声明 | 正则 `^\$var\s+(\S+)\s+(\d+)\s+(\S+)\s+(\S+)(?:\s+\[[^\]]+\])?\s+\$$`，支持多维 `[]` |
| `$timescale` 标度 | 正则 `^\$timescale\s+(\S+)\s+\$end$`，解析出单位字符串 |
| `$enddefinitions` 结束标记 | 状态位 `enddefinitions_pending`，必须紧跟 `$end` |
| `$comment` 注释 | 以 `$comment` 开头，直到行末包含 `$end` 才算结束 |
| real / string 变量 | 用 `real_ids` / `string_ids` 两集合追踪，禁止跨类型取值变化 |
| 重复 timescale | 若在已有 `timescale` 后再出现新的 `timescale`，抛 `duplicate VCD timescale declaration` |
| tick 递增 | 每次 `#N` 更新 `previous_tick`，遇到更小值抛 `VCD tick ... precedes` |
| 声明前取值 | 进入 `$dumpvars` 前的数值变化统一拒绝 |
| 值变化类型 | `b...` 二进制向量、`s...` 字符串、`r...` 浮点实数、单 bit 原语 |

最后断言：`timescale` 必须等于 `"1ns"`；`OUTPUTS` 中每个信号必须在 `declarations` 中长度为 `WIDTH` 且至少有一次变化。

```mermaid
flowchart TD
    Start(["parse_vcd(text)"]) --> Read["逐行读取"]
    Read --> Kind{"行种类"}
    Kind -->|"enddefinitions 挂起"| EDCheck["$end 检查"]
    Kind -->|"timescale 挂起"| TSCheck["$end 与值检查"]
    Kind -->|"comment 挂起"| CMEnd{"含 $end ?"}
    Kind -->|"var 挂起"| VARJoin{"收到 $end ?"}
    Kind -->|$timescale$| TSDep{已存在 timescale?}
    Kind -->|"$comment"| CommentToggle["切换 comment_pending"]
    Kind -->|其他| DumpFlag{"已进入 dump?"}
    DumpFlag -->|"否"| RejectEarly["拒绝声明前取值"]
    DumpFlag -->|"是"| TickOrVal{"以 '#' 开头?"}
    TickOrVal -->|"是"| TickInc["更新 tick 并校验递增"]
    TickOrVal -->|"否"| ValueType{"以 b/s/r 开头?"}
    ValueType -->|"b"| VecChange["校验位宽 & normalize"]
    ValueType -->|"s"| StrChange["校验字符串标识"]
    ValueType -->|"r"| RealChange["校验浮点格式"]
    ValueType -->|"bit"| BitChange["validate_value 或 normalize"]
    TickInc --> Next
    VecChange --> Next
    StrChange --> Next
    RealChange --> Next
    BitChange --> Next
    Next --> Done(["返回 declarations, changes"])
```

**图表来源**
- [check_waveform.py:130-250](file://tools/check_waveform.py#L130-L250)

**章节来源**
- [check_waveform.py:1-508](file://tools/check_waveform.py#L1-L508)

## 依赖关系分析

`check_golden.py` 与 `check_waveform.py` 都依赖外部环境：Python 运行时、`iverilog` 与 `vvp` 两个二进制。它们的相对依赖关系如下：

```mermaid
graph LR
    subgraph "Python 脚本层"
        A["tools/check_golden.py"]
        B["tools/check_waveform.py"]
        C["tools/test_check_golden.py"]
    end

    subgraph "Fixture 数据层"
        D["verilite-tests/fixtures/waveform/*.golden.txt"]
        E["verilite-tests/fixtures/waveform/_tb.v"]
        F["verilite-tests/fixtures/waveform/*.vcd"]
        G["verilite-tests/fixtures/waveform/*.csv"]
        H["verilite-tests/fixtures/verilog/*.v"]
    end

    subgraph "外部工具"
        X["iverilog"]
        Y["vvp"]
    end

    subgraph "CI"
        Z[".github/workflows/ci.yml"]
    end

    A --> H
    A --> D
    A --> E
    A --> X
    A --> Y
    B --> D
    B --> F
    B --> G
    B --> X
    B --> Y
    B --> E
    C --> A
    Z --> A
    Z --> B
```

**图表来源**
- [check_golden.py:1-30](file://tools/check_golden.py#L1-L30)
- [check_waveform.py:1-25](file://tools/check_waveform.py#L1-L25)
- [ci.yml:56-88](file://.github/workflows/ci.yml#L56-L88)

Rust 侧的 golden 回归则与 Python 检查器并行：`verilite-tests/tests/t4_05_golden.rs` 从同目录读取 `golden.txt`，把每一位转为 `LogicVec`，并把 golden 表中出现的信号名与预期的位宽列表做双向映射；`verilite-tests/src/roundtrip.rs` 则通过 `fixture_path(kind, name)` 定位 JSON 夹具，对导出/导入过程做字节级相等断言。

**章节来源**
- [t4_05_golden.rs:1-80](file://verilite-tests/tests/t4_05_golden.rs#L1-L80)
- [roundtrip.rs:1-40](file://verilite-tests/src/roundtrip.rs#L1-L40)

## 性能考量

- **固定超时上限**：两处检查器的 `TIMEOUT_SECONDS = 120` 防止长驻模拟器拖垮 CI。一旦触发，不会无限阻塞流水线。
- **损失输出解码**：`lossy_output()` 与 `errors="replace"` 让输出流在编码错误时继续工作而不是中断整个检查任务。
- **临时目录隔离**：每个 case 的可执行产物写在独立 `tempfile.TemporaryDirectory` 下，多个 case 之间互不污染，便于并发扩展。
- **golden 表格归一化**：`normalized()` 只做线性扫描，时间复杂度 O(N)，即使 golden 很稀疏也能快速比对。
- **VCD 解析一次完成**：`parse_vcd` 与 `parse_csv` 各遍历一遍输入，再用 `sample()` 按 tick 向前取最近值，避免嵌套循环。

[本小节为通用指导，不直接分析具体文件]

## 故障排查指南

下表汇总常见失败信息及其含义与处理方式。

| 错误信息 | 含义 | 处理方式 |
| --- | --- | --- |
| `FAIL: missing golden fixture files:` | `input_paths()` 发现的某个文件不存在 | 确认 `.golden.txt`、`_tb.v` 或被测 `.v` 是否遗漏提交 |
| `FAIL: missing iverilog, vvp` | `shutil.which` 未找到命令行工具 | 安装 Icarus Verilog（CI 中使用 `apt-get install -y iverilog`） |
| `FAIL: cannot create golden temporary directory` | `tempfile.TemporaryDirectory` 抛 `OSError` | 检查临时目录权限（Windows 上可能是 `C:\Users\...\AppData\Local\Temp`） |
| `FAIL: xxx: iverilog exited N` | 编译阶段返回码非 0 | 查看紧随其后的 stdout/stderr，通常是语法错误或库缺失 |
| `FAIL: xxx: vvp exited N` | 运行时返回码非 0 | 查看运行时诊断，通常是 task 报错或端口绑定问题 |
| `FAIL: xxx: iverilog timed out after 120s` | 编译耗时超过 120 秒 | 缩小 testbench 规模或检查是否有死循环 |
| `FAIL: xxx: vvp timed out after 120s` | 运行耗时超过 120 秒 | 检查 stimulus 是否过早 `$finish` 或未终止 |
| `FAIL: xxx: empty golden table` | golden 经 `normalized()` 后为空 | 至少提供一条有效样本行 |
| `FAIL: xxx: Icarus output differs from xxx.golden.txt` | 实际输出与期望不一致 | 使用 diff 定位第一处差异；若属真变更，需重新生成 golden |
| `FAIL: golden tick N precedes tick M` | golden 表 tick 非递增 | 调整顺序或修复生成脚本 |
| `golden tick N repeats signal name` | 同一 tick 出现重复信号 | 删除重复字段或拆分 tick |
| `golden tick N signal set is incomplete` | 字段集合不等于 `{q, result}` | 补全或精简到恰好这两个信号 |
| `invalid VCD value ...` | 值含非 `01xz` 字符 | 修正生成逻辑或过滤非法字符 |
| `VCD signal name is missing, empty, or not 4 bits` | 最终断言失败 | 检查 DUT 端口位宽与采样逻辑 |
| `unexpected CSV header ['tick','cycle','signal','value',...]` | CSV 列不匹配 | 核对 `signal`/`value` 命名规范 |

### 本地执行命令

```powershell
# 安装 Icarus Verilog 后，在仓库根目录执行：
python tools/check_golden.py

# 波形回归（无需额外工具即可验证实例的 VCD/CSV 一致性）：
python tools/check_waveform.py

# 仅检查 Verilite 自身产物，跳过 Icarus：
python tools/check_waveform.py --verilite-only

# 运行 Python 侧的所有单元测试（含 check_golden 的边界用例）：
python -m unittest discover -s tools -p "test_*.py"
```

### 典型成功输出

```text
PASS: counter4 (16 samples)
PASS: T4_05_behavior (16 samples)
PASS: V1_half_adder (4 samples)
PASS: V2_ripple_adder (4 samples)
PASS: V3_counter4 (4 samples)
PASS: V4_shift8 (4 samples)
PASS: V5_two_level (4 samples)
PASS: all 7 Icarus golden cases
```

```text
PASS: Verilite VCD/CSV match the golden samples and each other
PASS: Icarus VCD matches the golden samples
```

### 典型失败输出

```text
FAIL: counter4: iverilog exited 1
ERROR: syntax error near token ";"
FAIL: counter4: vvp exited 1
FAIL: 1 golden case(s)
```

```text
FAIL: missing golden fixture files:
D:\working\2027\MEP3.0\Verilite\verilite-tests\fixtures\waveform\V5_two_level_tb.v
```

```text
FAIL: T4_05_behavior: iverilog timed out after 120s
```

```text
FAIL: golden tick 3 precedes tick 4
```

```text
FAIL: V1_half_adder: Icarus output differs from V1_half_adder.golden.txt
--- V1_half_adder.golden.txt
+++ vvp
@@ -2,3 +2,3 @@
 2 co=0 so=1
 3 co=0 so=1
-4 co=1 so=0
+4 co=0 so=1
```

## 新增 Golden Fixture 的完整步骤

### 步骤 1：准备被测设计与 Testbench

- 在 `verilite-tests/fixtures/verilog/` 下新增 `.v`（如 `V6_new.v`），或在 `waveform/` 下直接使用自包含的 `_tb.v`；
- 编写 `waveform/V6_new_tb.v`，在其中用 `$display("%0d q=%b result=%b", sample, q, result)` 这样的格式打印每拍输出（参考 `T4_05_behavior.v` 中的 `drive` task）。

### 步骤 2：准备 golden 表格

- 在同目录下创建 `V6_new.golden.txt`，每行格式为 `<tick> q=<4bit> result=<4bit>`；
- 首行可以是 `#` 开头的说明注释，会被 `normalized()` 自动忽略；
- tick 必须严格单调递增，且 `q`、`result` 各恰好出现一次。

### 步骤 3：更新 CASES 元组

在 `tools/check_golden.py` 的 `CASES` 列表中追加一条：

- 若需要额外被测源文件，第四列为 `[VERILOG / Path("V6_new.v")]`；
- 否则传空列表 `[]`；
- 注意末尾逗号，避免后续合并冲突。

### 步骤 4：生成 Verilite 产物

用 `tools/check_waveform.py` 驱动生成 `V6_new.verilite.vcd` 与 `V6_new.verilite.csv`，确保这两份文件的 tick 序列与 golden 对齐。

### 步骤 5：在 CI 中确认通过

- 本地先执行 `python -m unittest discover -s tools -p "test_*.py"`，确保 `test_all_committed_cases_reference_existing_inputs` 之类的完整性断言通过；
- 然后执行 `python tools/check_golden.py` 和 `python tools/check_waveform.py`，观察所有 case 均为 `PASS`；
- 提交后，GitHub Actions 的 `golden` job 会自动运行相同三步，并在 `Check Icarus output against golden tables`、`Check Icarus VCD against Verilite VCD and CSV` 阶段给出结果。

### 步骤 6：同步更新 CSV / VCD 以供波形回归

若 golden 表发生变动，必须同步刷新 `*.verilite.vcd` 与 `*.verilite.csv`，否则 `check_waveform.py` 会因 tick 不匹配或信号集不完整而失败。推荐做法是先改 golden，再生成 VCD/CSV，再运行 `check_waveform.py --verilite-only` 做二次校验。

### 流程图

```mermaid
flowchart TD
    A["在 verilog/ 新增 *_tb.v"] --> B["新增 *_golden.txt<br/>tick 递增 + 信号集 {q,result}"]
    B --> C["tools/check_golden.py<br/>CASES 追加条目"]
    C --> D["tools/check_waveform.py<br/>生成 *.verilite.vcd / *.verilite.csv"]
    D --> E["python -m unittest discover -s tools -p test_*.py"]
    E --> F["python tools/check_golden.py"]
    F --> G["python tools/check_waveform.py"]
    G --> H{"全部 PASS ?"}
    H -->|"否"| A
    H -->|"是"| I["提交到 Git"]
    I --> J["CI golden job 复跑"]
    J --> K["Merge"]
```

[本流程图展示概念性工作流，不对应单一源码文件，故不附图表来源]

## 结论

Golden Fixture 体系的核心价值在于“**把仿真结果当作可审阅的代码**”。`check_golden.py` 用极简的 `CASES` 元组组织 7 个 Icarus case，`check_waveform.py` 用强约束解析 golden / VCD / CSV，`test_check_golden.py` 用单元测试兜住边界行为。三者共享 `timeout=120s`、`errors="replace"` 与 `normalized()` 三条一致约定，使得：

- 新增一个 fixture 只需编辑一处 `CASES`；
- 任何一步文件缺失、工具缺失、编码异常、tick 乱序都能尽早暴露；
- CI 上的 `golden` job 成为不可绕过的门禁。

理解上述三件套的职责边界，就能在不改动源码的情况下，快速定位“是环境问题、夹具问题还是逻辑回归”这三类失败，并以最小的修改范围恢复绿色流水线。