# 原语求值与四态语义（P0/P1/DFF）

<cite>
**本文档引用的文件**
- [prim.rs](file://verilite-sim/src/prim.rs)
- [eval.rs](file://verilite-sim/src/eval.rs)
- [simulator.rs](file://verilite-sim/src/simulator.rs)
- [scheduler.rs](file://verilite-sim/src/scheduler.rs)
- [config.rs](file://verilite-sim/src/config.rs)
- [logic.rs](file://verilite-core/src/logic.rs)
- [stimulus.rs](file://verilite-core/src/stimulus.rs)
- [lib.rs](file://verilite-sim/src/lib.rs)
</cite>

## 目录
1. [引言](#引言)
2. [项目结构](#项目结构)
3. [核心组件](#核心组件)
4. [体系结构总览](#体系结构总览)
5. [关键组件详解](#关键组件详解)
6. [依赖分析](#依赖分析)
7. [性能考量](#性能考量)
8. [常见问题排查](#常见问题排查)
9. [结论](#结论)
10. [附录：最小调用示例](#附录最小调用示例)

## 引言

本文聚焦 `verilite-sim` 内核中“不带历史状态”的原语求值与触发器更新，对应需求章节为 §4.6.3 / §4.6.4 / §4.6.6 以及设计文档的 §7.2 / §7.5。该模块由两条相互独立但共享 `Logic4` 四态语义的路径组成：

1. **组合原语路径**：通过 `evaluate(node_kind, params, inputs, width)` 把一组输入位向量逐位运算成输出结果，涉及 P0 运算族、P1 运算族与 LUT。
2. **时序节点路径**：通过 `dff_init` 与 `dff_next` 完成 DFF 的上电初值对齐、复位打拍与时钟沿采样。

两者共同遵循的四态规则是理解本模块的关键：**Z 在位级与逻辑运算里被当作 X 处理**，而 `is_known()` 仅把 `Zero` 和 `One` 视为确定值；`X` 会向上传播给整条算术或比较链，但会被 `slide` 等搬移操作“像普通数据一样”携带。

## 项目结构

`verilite-sim` 是事件驱动仿真内核，其对外导出类型集中在 `lib.rs`：`Simulator`、`Scheduler`、`SimConfig`、`seed`、`Seed`、`StepOutcome` 以及 `BucketEvent`。本主题直接相关的源文件组织如下：

```mermaid
graph TB
    A["verilite-sim/src/lib.rs<br/>公开 API"] --> B["verilite-sim/src/prim.rs<br/>P0 / P1 / DFF 求值"]
    A --> C["verilite-sim/src/eval.rs<br/>源节点 Seed 取值"]
    A --> D["verilite-sim/src/simulator.rs<br/>节点求值调度"]
    A --> E["verilite-sim/src/scheduler.rs<br/>事件桶与优先级"]
    A --> F["verilite-sim/src/config.rs<br/>delta 上限与波形历史"]
    G["verilite-core/src/logic.rs<br/>Logic4 与 LogicVec"] --> B
    G --> D
    H["verilite-core/src/stimulus.rs<br/>StimulusConfig"] --> D
```

**图示来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [prim.rs:1-60](file://verilite-sim/src/prim.rs#L1-L60)
- [eval.rs:1-20](file://verilite-sim/src/eval.rs#L1-L20)
- [simulator.rs:1-30](file://verilite-sim/src/simulator.rs#L1-L30)
- [scheduler.rs:1-10](file://verilite-sim/src/scheduler.rs#L1-L10)
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)

**本节引用来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [prim.rs:1-60](file://verilite-sim/src/prim.rs#L1-L60)
- [eval.rs:1-20](file://verilite-sim/src/eval.rs#L1-L20)
- [simulator.rs:1-30](file://verilite-sim/src/simulator.rs#L1-L30)

## 核心组件

### 四态基础类型

`Logic4` 定义于 `verilite-core`，包含 `Zero`、`One`、`X`、`Z` 四个变体，并提供逐位查表实现 `and`、`or`、`xor`、`not`。真值表的行/列按 `[Zero, One, X, Z]` 顺序排列，因此 `X` 与 `Z` 在各表中占据相同的两个低位行列；这正是“Z 按 X 处理”在查表层得以无分支实现的依据。

| 操作 | Zero × 任意 | One × 零 | One × One | 含 X / Z 的一般项 |
|---|---|---|---|---|
| AND | 恒为 Zero | 见右操作数 | One | 其余为 X |
| OR | 见左操作数 | One | One | 其余为 One（除 X×X、X×Z、Z×Z 仍为 X） |
| XOR | 见非零操作数 | 翻转 | 反相 | 含 X / Z 则全为 X |
| NOT | → One | → Zero | → X | Z → X |

`Logic4::is_known()` 的判定语义很严格：只有 `Zero` 和 `One` 返回 true。因此 `has_unknown(&vec)` 等价于“向量内存在未被确认的位”，这成为 `arithmetic`、`multiply`、`shift` 以及多个比较分支决定“整结果取 X”的统一判据。

**本节引用来源**
- [logic.rs:1-70](file://verilite-core/src/logic.rs#L1-L70)
- [logic.rs:70-120](file://verilite-core/src/logic.rs#L70-L120)

### `LogicVec` 的位序约定与对齐

`LogicVec` 维护 `width` 字段和按位的 `bits`。其核心约定是 **`bits[0]` 为最低有效位（LSB）**，`bits[width - 1]` 为最高位。

围绕这一约定的三个工具函数构成后续所有原语的公共基础设施：

| 函数 | 职责 | 截断与补齐策略 |
|---|---|---|
| `xvec(width)` | 填充宽度的全 X 向量 | 统一使用 |
| `align(value, width, pad)` | 把 `value` 对齐到目标宽度 | 不足位补 `pad`；超长丢弃高于 `width` 的位 |
| `bit_at(value, index, pad)` | 读取第 `index` 位 | 越界返回 `pad` |
| `map_bits(value, op)` | 对每一位应用一元函数 | 保持原宽度 |
| `bitwise(ins, width, op)` | 多输入对齐后逐位归并 | 空输入返回全 X，其余对齐时以 X 补齐 |

`align` 的补齐语义直接对应 `ResizeMode::Truncate` 与 `ZeroExtend`：目标方向是“保留低 `width` 位”，因此超长即截断高位，不足位用传入的 `pad` 填充。算术中传 `Zero`，比较与未知传播场景传 `X`。

**本节引用来源**
- [logic.rs:70-120](file://verilite-core/src/logic.rs#L70-L120)
- [prim.rs:17-60](file://verilite-sim/src/prim.rs#L17-L60)

### `Outcome` 的职责划分

`Outcome` 有三种变体，分别承担互不重叠的职责：

| 变体 | 含义 | 典型出现位置 |
|---|---|---|
| `Value(LogicVec)` | 已求出驱动值，位宽由调用方给定的 `width` 决定 | 全部成功完成的组合原语 |
| `NotEvaluable` | 节点不是组合原语：源节点的值来自激励/参数，或 DFF 应由状态机管理 | `Input` / `Const` / `Clock` / `Reset` / `Enable` / `Output` / `Dff` |
| `Undelivered` | 该分支尚未实现，应向上层传递而不是退化为 X | `Submodule` / `Bram` / `Resize.SignExtend` |

`output_width(node)` 返回首个输出端口的位宽，没有输出端口时为 0。这是所有组合原语统一的“结果宽度来源”。当某一输出端口本身不存在时，结果取 0 bit——这意味着 `Value([])` 是合法返回值，上层不应把它误认为错误。

**本节引用来源**
- [prim.rs:14-40](file://verilite-sim/src/prim.rs#L14-L40)

### 工具函数的复用矩阵

| 工具函数 | 主要用途 | 在哪些原语中被复用 |
|---|---|---|
| `xvec` | 构造全 X 结果 | `bitwise`、`mismatched`、`shift`、`mux`、`slice`、`concat`、`lut`、`arithmetic`、`multiply` |
| `map_bits` | 一元逐位映射 | `Not`、`LogicVec::not` 相关逻辑 |
| `bitwise` | 等宽逐位规约 | `And`、`Or`、`Xor` |
| `ripple` | 行波进位/借位 | `Add`、`Sub`、`Mul`、`dsp` |
| `slide` | 位移与空位填充 | `Shl`、`Shr`、`Mul` 的部分积移位 |
| `flag` | 把 1-bit 布尔铺回 `width` | `comparison`、`lut` |
| `magnitude` | 把移位量读成无符号整数 | `shift` |
| `arithmatic` / `multiply` / `dsp` | 算术管线 | `Add`、`Sub`、`Mul`、`Dsp` |

其中 `ripple` 同时被加法、减法、乘法与 DSP 复用：减法通过 `a + ~b + 1` 表达（初值置为借位），乘法则循环用 `slide` 产生部分积再叠加，这样无需引入能容纳 `width * width` 位乘积的大整数。

**本节引用来源**
- [prim.rs:38-60](file://verilite-sim/src/prim.rs#L38-L60)
- [prim.rs:120-180](file://verilite-sim/src/prim.rs#L120-L180)
- [prim.rs:200-280](file://verilite-sim/src/prim.rs#L200-L280)

## 体系结构总览

`evaluate` 是唯一对外暴露的组合求值分派入口；`simulator` 中的节点求值循环调用它，并把 `NotEvaluable` 和 `Undelivered` 短路掉。`seed` 负责网表构建初期的 `Seed` 取值；`dff_init` / `dff_next` 则是 DFF 的状态入口。

```mermaid
flowchart TD
    Start["收到 NodeKind 与 PrimitiveParams"] --> Dispatch["match kind"]
    Dispatch --> Source{"是否源节点或 DFF"}
    Source -->|"是"| NotEval["返回 NotEvaluable"]
    Source -->|"否"| OpDispatch{"具体原语类别"}
    OpDispatch --> BitwiseOp["And / Or / Xor"]
    OpDispatch --> UnaryOp["Not / LogicNot / Slice / Mux / Concat"]
    OpDispatch --> ArithOp["Add / Sub / Mul / Dsp"]
    OpDispatch --> ShiftOp["Shl / Shr"]
    OpDispatch --> CmpOp["Eq / Neq / Lt / Le / Gt / Ge"]
    OpDispatch --> ResizeOp["Resize"]
    OpDispatch --> LutOp["Lut"]
    OpDispatch --> UnknownOp["Bram / Submodule"]
    BitwiseOp --> OutV["Outcome::Value"]
    UnaryOp --> OutV
    ArithOp --> OutV
    ShiftOp --> OutV
    CmpOp --> OutV
    ResizeOp --> ResCheck{"是否 SignExtend"}
    ResCheck -->|"是"| Undel["Outcome::Undelivered"]
    ResCheck -->|"否"| OutV
    LutOp --> OutV
    UnknownOp --> Undel
    NotEval --> End["调用方根据 Outcome 短路或继续"]
    OutV --> End
    Undel --> End
```

**图示来源**
- [prim.rs:345-460](file://verilite-sim/src/prim.rs#L345-L460)

### 顶层求值流程图

```mermaid
flowchart TD
    Entry["evaluate(kind, params, ins, width)"] --> KindMatch{"kind 匹配哪一类"}
    KindMatch -->|"Input / Output / Const / Clock / Reset / Enable / Dff"| No["return Outcome::NotEvaluable"]
    KindMatch -->|"Bram / Submodule"| Un["return Outcome::Undelivered"]
    KindMatch -->|"逻辑类"| Logic["bitwise 或 map_bits"]
    KindMatch -->|"算术类"| Arith["arithmetic 或 multiply 或 dsp"]
    KindMatch -->|"比较类"| Compare["comparison"]
    KindMatch -->|"Mux / Slice / Concat"| Misc["slice / concat / mux"]
    KindMatch -->|"Resize"| Resize["ZeroExtend 或 Truncate，否则 Undelivered"]
    KindMatch -->|"Lut"| LUT["lut 查表"]
    Logic --> Value["Outcome::Value(result)"]
    Arith --> Value
    Compare --> Value
    Misc --> Value
    Resize --> Value
    LUT --> Value
```

**图示来源**
- [prim.rs:345-460](file://verilite-sim/src/prim.rs#L345-L460)

## 关键组件详解

### P0 运算族

P0 运算族包括 `And`、`Or`、`Xor`、`Not`、`Add`、`Sub`、`Mul`、`Shl`、`Shr`、`Concat`、`Mux` 与 `LUT`。它们共享同一份输入对齐与未知传播策略，区别只在于最终按位组合方式。

| 原语 | 输入个数 | 对齐方式 | 结果位宽 | X/Z 传播规则 |
|---|---|---|---|---|
| And | ≥ 1 | 每个对齐到 `width`，以 X 补齐 | `width` | 同 `Logic4::and`，Z 行=列与 X 一致 |
| Or | ≥ 1 | 同上 | `width` | 同 `Logic4::or` |
| Xor | ≥ 1 | 同上 | `width` | 任一输入未知则全 X |
| Not | 1 | 按 `width` 对齐后逐位取反 | `width` | 含 Z 的位变为 X |
| Add | 2 | 两操作数均对齐到 `width`，以 Zero 补齐 | `width` | 任操作数含 X/Z 则整结果 X |
| Sub | 2 | 同上 | `width` | 同上；用 `a + ~b + 1` |
| Mul | 2 | 同上 | `width` | 同上；结果取低 `width` 位 |
| Shl / Shr | 2 | 数据对齐到 `width`，以 X 补齐；移位量无固定宽度 | `width` | 移位量含 X/Z 则全 X；空出位补 0 |
| Concat | 任意 | 按 `widths` 中登记的端口位宽拼串 | `width` | 比端口窄的高位补 X |
| Mux | 3 | in0 / in1 对齐到 `width`，以 X 补齐 | `width` | sel 为 X/Z 且两端不同 → 全 X |
| LUT | n_inputs | 输入不含 X/Z 才定下标 | `width` | 任一输入未知 → 全 X |

#### `And` / `Or` / `Xor` 的逐位归约

三者共用 `bitwise`：先对齐第一个输入，再逐个把后续输入对齐到相同宽度并逐位归并。如果 `ins` 为空则返回全 X。这个“至少一个输入”的前提使得空 `&=` 归约不会退化成单位元以外的非法状态。

`Logic4` 的 `XOR` 表中，X 与 Z 所在的子矩阵全部是 X，因此 `One xor X`、`One xor Z` 以及 `X xor Z` 都得到 X；这与需求中“未知参与异或一定未知”一致。

#### `Not` 与 `LogicNot` 的差异

`Not` 按位反转，输出位宽等于对齐后的 `width`，任何含 `Z` 的输入位都会变成 `X`。`LogicNot` 是逻辑意义上的整体非：只要有一位确定为非零（`One`）就返回 `0`，只有全为 `Zero` 时才返回 `1`；若出现 `X` 或 `Z`，由于无法确定是否“确定为零”，结果改为 `X`。因此 `LogicNot` 的结果宽度固定为 1。

#### `Add` / `Sub` / `Mul` 的行波实现

`arithmetic` 先对齐两个操作数以 `Zero` 补齐，然后检查 `has_unknown`：任一边有未知位就把整结果置为全 X。校验通过后交由 `ripple`。`ripple` 保证每一位都是 `Zero` 或 `One`，用单次扫描推进进位/借位；`subtract = false` 走加，`true` 走减。

减法的关键点是**初值就是进位变量**：对于 `a - b`，等价于 `a + (~b) + 1`，因此初始进位为 1；循环结束后溢出位直接丢弃，从而自然符合“结果与目标位宽一致”的需求。

`multiply` 与 `arithmetic` 保持完全一致的未知传播口径：任一操作数含 X/Z，整结果就是全 X。内部对低 `width` 位累加部分积，每次按 `slide` 左移相应位数，并用 `ripple` 合并。这避免了分配 `(width × width)` 位宽的中间乘积数组。

```mermaid
flowchart TD
    A["multiply(ins, width)"] --> B{"是否有两个输入"}
    B -->|"否"| XW["返回 xvec(width)"]
    B -->|"是"| C["对齐 a/b 到 width，缺位补 Zero"]
    C --> D{"a 或 b 含 X/Z？"}
    D -->|"是"| XW
    D -->|"否"| E["acc 初始化全 0"]
    E --> F["遍历 b 的每一位"]
    F --> G{"该位是否为 1？"}
    G -->|"否"| H["下一位"]
    G -->|"是"| I["partial = slide(a, width, bit, true, Zero)"]
    I --> J["acc = ripple(acc, partial, false)"]
    J --> K["下一位"]
    H --> L{"还有更多位吗"}
    K --> L
    L -->|"是"| F
    L -->|"否"| M["返回 acc"]
    XW --> M
```

**图示来源**
- [prim.rs:155-180](file://verilite-sim/src/prim.rs#L155-L180)

#### `Shl` / `Shr`

`shift` 先把数据按 `width`、以 X 补齐，再把移位量交给 `magnitude` 解析成 `Option<u64>`；一旦移位量含 X 或 Z，就返回 None，整个结果取全 X。随后做“移动量不小于数据位宽”的饱和判断：此时数据已全部移出，结果是全 0 而不是全 X。

需要注意的一个语义细节是：**数据位里的 X 与 Z 只是普通比特**，它们随 `slide` 被搬移；只有“移位量不确定”才会让整结果变 X。因此 `shl([X, One], 1)` 会得到 `[Zero, X]`：移出的低位消失，空出的高位补 0。

#### `Concat`

`Concat` 按 `PrimitiveParams::Concat { widths }` 里登记的端口位宽计算每个 lane 的位置，从高地址到低地址写入源数据的各位。如果一个输入比登记宽度更窄，它占用位置的**高侧**会剩下 `X`；若超出 `width`，高位自然被丢弃。`in0` 落在最高位侧，与 Verilog `{a, b, c}` 的字面书写顺序一致，也与 `bits[0] = LSB` 约定并存——这一点在测试中直接验证。

#### `Mux`

`Mux` 的数据输入取 `ins[0]` 与 `ins[1]`，选择信号取 `ins[2][0]`。对齐时用 `X` 作为补齐值：当选择位是 `Zero` 输出 `low`，是 `One` 输出 `high`，是 `X/Z` 且 `low == high` 就直接返回该值，否则返回全 X。

#### `LUT`

LUT 把各输入的第 0 位依次左移构成下标，因此**第 0 个输入位于索引的最高位**，这与最小项 `{a, b, c}` 的书写顺序保持一致。只要任一输入含 X/Z，就无法定位唯一最小项，立刻返回全 X。表长不足 `2^n` 时越界项也按 X 解析。

**本节引用来源**
- [prim.rs:38-60](file://verilite-sim/src/prim.rs#L38-L60)
- [prim.rs:120-180](file://verilite-sim/src/prim.rs#L120-L180)
- [prim.rs:200-245](file://verilite-sim/src/prim.rs#L200-L245)
- [prim.rs:245-320](file://verilite-sim/src/prim.rs#L245-L320)
- [prim.rs:320-345](file://verilite-sim/src/prim.rs#L320-L345)
- [prim.rs:345-460](file://verilite-sim/src/prim.rs#L345-L460)

### P1 运算族

P1 运算族目前包含 `LogicNot`、`Resize` 以及六个比较符。

| 原语 | 语义要点 |
|---|---|
| LogicNot | 输出恒为 1 bit；全零 → 1，含非零 → 0，含 X/Z → X |
| Resize | `ZeroExtend` / `Truncate` 保留低 `width` 位并以 `Zero` 补齐；`SignExtend` 尚未交付 |
| Eq / Neq | 对齐后比较数值大小，`Neq` 否定等号结果 |
| Lt / Le / Gt / Ge | 按无符号大小编码比较，结果恒 1 bit，宽于 1 bit 的高位补 X |

`comparison` 的位宽取法是本次实现的一个重要决策点：**比较操作的位宽取两输入的最大位宽，而不是输出端口宽度**。原因有两个：其一，输出端口固定为 1 bit，如果把 8 位操作数当成 1 位来截断会破坏语义；其二，当两输入不等宽时，补齐的高位是 `X`，于是会落入“任一操作数含 X/Z 则结果取 X”的分支，把“位宽不一致”显式留成结果里的 X，而不是静默得到一个错误的比较结论。这也解释了为什么即使数值上相等，`1'bx == 4'd1` 也不成立——IEEE 1364 的比较行为正是如此。

比较从高位向低位扫描，首次发现某一位不同时即可确定 `Greater` / `Less`，全部相同则为 `Equal`。比较结果经 `flag(bit, width)` 铺展：低位是真实结论，多余高位按 X 解析。

```mermaid
flowchart TD
    A["comparison(ins, width, holds)"] --> B{"是否有两个输入"}
    B -->|"否"| FX["flag(X, width)"]
    B -->|"是"| C["operands = max(a.width, b.width)"]
    C --> D["对齐 a/b 到 operands，缺位补 X"]
    D --> E{"a 或 b 含 X/Z？"}
    E -->|"是"| FX
    E -->|"否"| F["order = Equal，从高位向下扫描"]
    F --> G{"出现不同位？"}
    G -->|"是"| H["设为 Greater 或 Less 并结束扫描"]
    G -->|"否"| I["保持 Equal"]
    H --> J["flag(holds(order), width)"]
    I --> J
    FX --> K["返回结果"]
    J --> K
```

**图示来源**
- [prim.rs:212-245](file://verilite-sim/src/prim.rs#L212-L245)

**本节引用来源**
- [prim.rs:212-245](file://verilite-sim/src/prim.rs#L212-L245)
- [prim.rs:415-460](file://verilite-sim/src/prim.rs#L415-L460)

### DFF 状态机

DFF 的语义由 `dff_init` 与 `dff_next` 两个函数拆分：前者只在仿真初始化阶段使用，后者在每次发生端口事件时被调用。

```mermaid
stateDiagram-v2
    [*] --> 初始化 : dff_init(init, width)
    初始化 --> 保持 : 无敏感时钟沿 / 未使能
    初始化 --> 采样数据 : posedge/negedge 到达且非使能关闭
    初始化 --> 复位 : 异步复位生效
    保持 --> 保持 : 电平变化但不改变控制状态
    采样数据 --> 保持 : 下一个时钟沿到来前
    复位 --> 保持 : 释放异步复位
    保持 --> 采样数据 : 下次敏感沿
    复位 --> 复位 : 异步复位持续有效期间
```

`dff_init` 只做一步对齐：`init` 被对齐到数据位宽，不足位补 X；非 `Dff` 参数或不存在 init 时返回 `None`，上层据此把种子标记为 `Unevaluated`。

`dff_next` 的参数包括 `edge`（`Posedge` / `Negedge`）、`reset`（`None` / `Sync` / `Async`）、`enable`、`init`、`reset_value`，以及外部传入的 `rst_active` / `en_active` 与当前事件。事件只有两种：`DffEvent::Clock { old, new }` 与 `DffEvent::Reset`。

| 事件 | 条件 | 新状态 |
|---|---|---|
| Reset | `reset == Async` 且 `rst_active` | 立即回到复位值 |
| Reset | 其它情况 | 保持 `q` |
| Clock | 未按 IEEE 1364 边沿判据 | 保持 `q` |
| Clock | 同步复位且 `rst_active` | 写复位值，不采样 `d` |
| Clock | `enable` 为真且 `!en_active` | 保持 `q` |
| Clock | 其他可采样分支 | 把 `d` 对齐到 `width` 后写回 |

边沿判据 `is_sensitive` 要求新值为目标边沿值，且旧值不是该目标值：例如 `posedge` 要求 `new == One && old != One`，所以 `X→One` 与 `Z→One` 都算上升沿，而 `X→Z` 不是。若时钟始终处于 `Z`，不会产生任何沿，该时序实例不会推进——这是对未连接时钟的自然防御。

复位极性由调用方决定：`rst_active` 来自 `scheduler` 中 `active_level(active_low)` 对 `NodeStimulus::Reset::value` 的转换，因此“低有效 + value=0”与“高有效 + value=1”都会算有效。`held()` 闭包统一从 `reset_value.as_ref().unwrap_or(init)` 取初值，也就是说**当没有提供复位值时会回落到 `init`**；`dff_init` 也做了同样的默认回退。

```mermaid
sequenceDiagram
    participant S as "Simulator"
    participant SCH as "Scheduler"
    participant PRIM as "prim::dff_next"
    participant STORE as "src IdStore"

    SCH->>S: BucketEvent::ClockEdge(generation, phase, primary)
    S->>S: 查找 ClockPlan.node 并读到 clk_net 新旧值
    S->>PRIM: dff_next(params, Clock{old,new}, d, rst_active, en_active, width)
    PRIM->>PRIM: is_sensitive(edge, old, new)
    alt 非敏感沿
        PRIM-->>S: None
    else 敏感沿
        alt reset == Async 且 rst_active
            PRIM-->>S: Some(reset_value 或 init)
        else 同步复位且 rst_active
            PRIM-->>S: Some(reset_value 或 init)
        else enable 关闭
            PRIM-->>S: None
        else 正常采样
            PRIM-->>S: Some(align(d, width, X))
        end
    end
    Note over PRIM: None 表示 q 保持不变
```

**图示来源**
- [prim.rs:460-520](file://verilite-sim/src/prim.rs#L460-L520)

### `ClockPlan` 与 DFF 的协作方式

`ClockPlan` 保存在仿真器的 `clocks` 表中，每个运行中的时钟源一条计划，包含实例路径、对应的节点 ID、半周期长度、运行状态、是否是主时钟、下一条待排产的沿（含 tick 与相位）以及代际号。

协作的要点有三处：

1. **仅在时钟沿处打拍**：`Scheduler` 把 `BucketEvent::ClockEdge` 插入当前 tick 的锚点堆，`priority()` 让它排在所有 `delta` 层信号变化之前。`primary` 标志让主时钟上升沿在同 tick 内最先执行，从而保证它先提交排队 Input。
2. **代际作废**：运行时激励可以改写某个 Clock 源的 `running` 或周期，此时 `generation` 递增，已经入桶的旧沿因携带老代的 `generation` 而被丢弃，避免 stale 时钟继续驱动。
3. **未匹配的沿仍可推进**：如果激励里声明了某路径的 Clock，但网表中找不到对应节点，`node` 为 `None`。此时沿照常推进，只是不驱动任何 net——这使得激励配置变更不会导致报错，而是静默失去效应。

DFF 本身并不持有 `ClockPlan`：`ClockPlan` 负责把“哪个节点需要观察哪个端口”翻译成时间轴上的沿事件；DFF 只需接收带 `old`/`new` 的 `DffEvent`，因此两类数据结构耦合极低。

**本节引用来源**
- [simulator.rs:30-80](file://verilite-sim/src/simulator.rs#L30-L80)
- [scheduler.rs:1-60](file://verilite-sim/src/scheduler.rs#L1-L60)
- [prim.rs:460-520](file://verilite-sim/src/prim.rs#L460-L520)

### `Seed` 的作用

`Seed` 是 `sim::eval` 模块给出的**网表构建期初始驱动状态**枚举，它不是运行时事件，而是在 `Simulator::new` 阶段确定“此刻哪些节点已经有驱动值、哪些还需要等待”。

| 变体 | 含义 | 典型节点 |
|---|---|---|
| `Live(LogicVec)` | 当前已有驱动值，可直接进入 `src` | `Const`、`Input`(无主时钟)、`Reset`、`Enable`、运行中 `Clock` |
| `AwaitRisingEdge { current, value }` | `Input` 的新值要等到下一主时钟上升沿才落地 | 有主时钟时的 `Input` |
| `Unevaluated` | 求值尚未交付，net 解析为 X | 未交付原语、`Const` 参数错配、无 init 的 `Dff` |

`Seed` 的设计直接服务于两条要求：一是输入必须在主时钟上升沿之后才生效（需求 §4.6.1），二是“还没实现”的诊断必须可见——`Unevaluated` 会在初始化阶段按原语类别发 Warning，而不是悄悄给出假正确。`AwaitRisingEdge` 中的 `current` 是等待期间的过渡值；对于 `Input`，这个值是 `Logic4::Z` 填充的 `output_width` 向量，对应“激励尚未生效时按未连接看待”的规则。

**本节引用来源**
- [eval.rs:1-68](file://verilite-sim/src/eval.rs#L1-L68)
- [stimulus.rs:1-165](file://verilite-core/src/stimulus.rs#L1-L165)

### `evaluate(node)` 的分派入口与短路求值

虽然 `prim::evaluate` 的签名接受 `NodeKind`，但模拟器侧的实际入口位于 `simulator::evaluate_node`。其行为可以概括为：

1. 收集该节点各端口当前值，形成 `ins` 数组。
2. 调用 `prim::evaluate(flat.kind, &flat.params, &ins, width)`。
3. 只有 `Outcome::Value(value)` 才会被写回 `src`；`NotEvaluable` 与 `Undelivered` 都被忽略。

这种短路设计的价值很明确：

- 源节点返回 `NotEvaluable`，就不会覆盖 `src` 中已经由 `eval::seed` 写入的驱动值，也不会重复广播事件。
- `Undelivered` 向上层传递“尚未实现”的信号，使调试诊断能被捕获，而不是退化为全 X 掩盖问题。
- 组合原语之间依赖关系由“负载 net 变化时重算”驱动，不需要手工拓扑排序；只有在确实产出新值时才会记事件。

```mermaid
flowchart TD
    A["evaluate_node(node_id)"] --> B["收集 input ports 值 → ins"]
    B --> C["prim::evaluate(kind, params, ins, width)"]
    C --> D{"Outcome 类型"}
    D -->|"Value(v)"| E["写回 src[node_id]"]
    D -->|"NotEvaluable"| F["跳过，不覆盖已有驱动"]
    D -->|"Undelivered"| F
    E --> G{"是否产生变化"}
    G -->|"是"| H["按 delta+1 排入同 tick 的 net 桶"]
    G -->|"否"| I["无副作用"]
```

**图示来源**
- [simulator.rs:450-500](file://verilite-sim/src/simulator.rs#L450-L500)
- [prim.rs:345-460](file://verilite-sim/src/prim.rs#L345-L460)

## 依赖分析

```mermaid
graph LR
    Core["verilite-core<br/>Logic4 / LogicVec / NodeKind / PrimitiveParams"] --> Prim["prim.rs"]
    Core --> Eval["eval.rs"]
    Core --> Sim["simulator.rs"]
    Core --> Stim["stimulus.rs"]
    Prim --> Sim
    Prim --> Sched["scheduler.rs"]
    Eval --> Prim
    Sim --> Prim
    Sim --> Eval
    Sim --> Sched
    Sim --> Config["config.rs"]
    Lib["sim lib.rs"] --> Sim
    Lib --> Prim
    Lib --> Eval
    Lib --> Sched
    Lib --> Config
```

**图示来源**
- [lib.rs:1-21](file://verilite-sim/src/lib.rs#L1-L21)
- [prim.rs:1-30](file://verilite-sim/src/prim.rs#L1-L30)
- [simulator.rs:1-40](file://verilite-sim/src/simulator.rs#L1-L40)

### 耦合关系说明

- `prim.rs` 只依赖 `verilite-core` 的数据类型与 `crate::config`，不持有仿真器状态，因此可被单元测试隔离调用。
- `simulator.rs` 是唯一的强状态消费者，负责把 `Seed` 转为初始 `src`、把 `ClockPlan` 翻译为 `BucketEvent`，并在 `delta` 收敛后触发 `prim::evaluate` 重算。
- `eval.rs` 与 `prim.rs` 之间存在**单向**依赖：`seed` 调用 `prim::output_width` 与 `prim::dff_init`。这是为了复用对齐逻辑，代价是 `eval` 知道了一部分 `prim` 的内部命名。

### 已知约束与非循环性

`prim.rs` 中对“形状不正确”的处理策略是**兜底而非 panic**：`mismatched(width)` 返回 `Outcome::Value(xvec(width))`，让畸形网表在编辑期之外仍然可被安全探测。真正的形参合法性校验放在编辑期的 `validate`，由 `DffParamsInvalid` / `ParamInvalid` 上报；内核拿到此类网表时按 X 解析。

## 性能考量

从实现模式看，本模块刻意避免在高阶求值路径中进行内存扩张：

| 优化点 | 具体做法 | 影响 |
|---|---|---|
| 行波复用 | `Add` / `Sub` / `Mul` 共用 `ripple`，无需中间乘积数组 | 乘法空间复杂度降至 O(width) |
| 小向量局部缓存 | `LogicVec.bits` 是 `SmallVec<[Logic4; 64]>` | 常见总线宽在栈内分配，减少堆分配 |
| 无饱和扩展 | `magnitude` 对超 `u64` 的移位量做饱和取最大，而不抛出异常 | 避免因超大常数触发异常路径 |
| 事件稀疏化 | 只有 `src` 真正变化时才记录网变化事件 | 降低 delta 收敛阶段的重复求值 |
| 增量对齐 | `align` 先判断 `value.width == width` 直接克隆引用 | 避免同等宽度的无谓分配 |

需要注意的性能风险点包括：`bitwise` 在每个原语求值时都要重新 `align` 所有输入，因此对 N 输入原语的时间复杂度约为 O(N × width)；`multiply` 是 O(width²)；`comparison` 是从高位向低位的线性扫描。对于规模较大的组合网络，这些都在每次负载变化时复现，因此减少不必要的重载评估、把热点放在 `Simulator` 的事件筛选层比在原语内部做优化更有效。

## 常见问题排查

| 现象 | 可能原因 | 处理方式 |
|---|---|---|
| 算数运算结果全部是 X | 任一侧输入含 `X` 或 `Z` | 检查上游赋值或 `StimulusConfig::inputs` 是否正确填满位宽 |
| 比较结果为 X 而非预期 0/1 | 输入位宽不一致或某输入含 `X`/`Z` | 核对两端位宽；注意 `Eq` 下两个 `X` 也返回 X |
| 移位结果全 0 | 移位量 ≥ 数据位宽 | 这是期望行为；查看实际移位量向量 |
| 移位结果为全 X | 移位量含 `X` 或 `Z` | 确认移位量在稳定时刻可确定 |
| `Resize.SignExtend` 得到 X | 该模式尚未交付 | 返回 `Undelivered`，应在编译期改为 `ZeroExtend` / `Truncate` |
| 某节点始终不更新 | 请求的是 `NotEvaluable` 原语，求值被短路 | 确认该节点确是输入/常量/DFF；DFF 必须由时钟沿触发 |
| 网表报 shape mismatch 但未 panic | 内核兜底返回 X，形参检查发生在 `validate` | 查看编辑期诊断；若未拦截需修复校验逻辑 |
| 仿真报 delta 超限 | `config.delta_limit` 达到上限 | 通常是锁定稳态失败或多驱动冲突，需要缩小输入变化范围 |

关于“多驱动信号的 Z 传播”：仿真器按 net 维护生效值 `values`，只有在**解析结果真的变化**时才写入并发事件；未驱动的信号初始为 Z。因此多驱动导致的 Z 不会凭空消除，但如果两侧同为 Z 或两侧值相同，就不会触发新的 net 广播。Z 向传播的完整语义落在 `Logic4` 真值表中，而 `is_known()` 决定了哪些位会参与 `has_unknown` 分支——这正是“Z 被当作 X 进入传播分支，但不会被当作已知的 One”的原因。

`Resize.SignExtend` 与 `Submodule`、`Bram` 一起被归类为“未交付”路径，因此不能依靠运行时 panic 来暴露建模错误。正确的做法是在 `validate` 阶段阻止生成这类网表，或让前端替换为已由后端支持的等价展开形式。

**本节引用来源**
- [simulator.rs:450-500](file://verilite-sim/src/simulator.rs#L450-L500)
- [prim.rs:320-460](file://verilite-sim/src/prim.rs#L320-L460)
- [config.rs:1-18](file://verilite-sim/src/config.rs#L1-L18)

## 结论

`verilite-sim` 的原语求值层采用“极薄分派 + 公共对齐原语 + 状态外置”的结构：`evaluate` 只做一次 `match`，把 `And`/`Or`/`Xor` 收归 `bitwise`，把 `Add`/`Sub`/`Mul` 收归 `arithmetic` / `multiply` / `ripple`，把比较、Mux、Slice、Concat、LUT 各自收归一个小函数。四态语义被下沉到 `Logic4` 的 4×4 查表，而“Z 按 X 处理”通过 Z/X 占据相同行列这一事实自然达成，无须运行时转换。

对使用者的直接收益是：

1. 所有 P0 原语在输入缺失、参数缺失、未知输入、位宽不一致的情况下都有明确的降级行为，不会 panic。
2. `Outcome` 的三个变体覆盖了“已求值 / 非组合 / 未实现”三种正交状态，使模拟器可以精确短路，也让调试诊断能够区分“假结果”和“真错误”。
3. `ClockPlan` 与 `DffEvent` 分离后，DFF 状态机不再依赖仿真器的调度结构，便于单独验证复位与使能语义。
4. `Seed` 明确了初始化期与运行时的两条边界：初始化期只回答“此刻该节点有没有驱动值”，运行期则由时钟沿与异步复位改写。

未来若有新增算术、比较或访存原语，应尽量复用现有的对齐、位扫、行波与 flag 铺展工具，而不是引入独立的实现路径，以保证上述兼容性契约不变。

## 附录：最小调用示例

以下示例演示“构造一个 `FlatNode` 类型为 `And` 的节点，调用 `output_width` 与 `prim::evaluate` 拿到 `Outcome::Value`”的完整流程。为方便阅读，这里只列出步骤与关键调用关系，不提供具体代码内容。

```mermaid
sequenceDiagram
    participant Test as "用户测试代码"
    participant Node as "FlatNode<br/>kind = And"
    participant Width as "output_width"
    participant Prim as "prim::evaluate"
    participant Vec as "LogicVec"

    Test->>Test: 准备两个 4bit 的输入 LogicVec
    Test->>Width: output_width(&node)
    Width-->>Test: 输出端口位宽
    Test->>Prim: evaluate(NodeKind::And, &PrimitiveParams::None, &[a, b], width)
    Prim->>Prim: bitwise(ins, width, Logic4::and)
    Prim->>Prim: align(a/b 到 width)
    Prim-->>Test: Outcome::Value(结果)
    Test->>Test: match Outcome::Value(v) 取 v
```

**图示来源**
- [prim.rs:17-40](file://verilite-sim/src/prim.rs#L17-L40)
- [prim.rs:38-60](file://verilite-sim/src/prim.rs#L38-L60)
- [prim.rs:345-360](file://verilite-sim/src/prim.rs#L345-L360)

**操作步骤**

1. 构造一个 `FlatNode`，使其 `kind` 为 `NodeKind::And`，`params` 为 `PrimitiveParams::None`，`ports` 中包含一个 `Direction::Out`、位宽为 `w` 的输出端口。
2. 调用 `output_width(&node)`，得到结果位宽 `w`。若没有输出端口，将得到 `0`。
3. 准备 `&[LogicVec, LogicVec]` 形式的输入：两个宽度均为 `w` 的 `LogicVec`。
4. 调用 `prim::evaluate(NodeKind::And, &PrimitiveParams::None, &inputs, w)`。
5. 对返回值做 `match`：
   - `Outcome::Value(v)` → 得到逐位 `AND` 结果，`v.width == w`；
   - `Outcome::NotEvaluable` → 不会出现，因为 `And` 被显式分派到组合分支；
   - `Outcome::Undelivered` → 不会出现。

如果输入宽度与 `width` 不一致，`bitwise` 会用 `Logic4::X` 补齐较短的一方、丢弃较长一方的多余高位，因此**不 panic，而是静默对齐**。这也是为什么“形参形状不匹配”的正确防护点在 `validate`，而不是在这个求值函数里。

如果需要测试“未实现原语”，可以把 `kind` 换成 `Submodule` 或 `Resize` 并设置 `mode = SignExtend`，此时应得到 `Outcome::Undelivered`；若换成 `Output` 或 `Dff`，应得到 `Outcome::NotEvaluable`。

**本节引用来源**
- [prim.rs:14-40](file://verilite-sim/src/prim.rs#L14-L40)
- [prim.rs:345-360](file://verilite-sim/src/prim.rs#L345-L360)
- [prim.rs:520-560](file://verilite-sim/src/prim.rs#L520-L560)