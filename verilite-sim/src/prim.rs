//! P0 / P1 原语求值（需求 §4.6.3 / §4.6.4 / §4.6.6，设计 §7.2 / §7.5）。
//!
//! 本文件只放**不依赖历史状态**的求值：11 种 P0 运算、9 种 P1 运算 + LUT。DFF 的状态更新走
//! `dff_init` / `dff_next`；源节点（Input / Clock / Reset / Enable / Const）的取值走
//! `sim::eval::seed`。
//!
//! 两条内核口径：
//! - **位序**：`LogicVec.bits[0]` 是最低位，故 `Concat.in0` 与 LUT 的第 0 个输入位于**最高位**侧，
//!   与 Verilog `{a, b, c}` 的书写顺序一致（需求 §4.6.4 未定义位序，见设计 §15 D-10）。
//! - **参数形状**：`params` 与 `kind` 不匹配、操作数个数不足由 validate 在编辑期拦下（
//!   `DffParamsInvalid` / `ParamInvalid`）；内核拿到这种网表时按 X 解析，不 panic。
//!   `Outcome::Undelivered` 只表示「这一版求值还没写」。

use std::cmp::Ordering;

use verilite_core::{
    Direction, Edge, FlatNode, Logic4, LogicVec, NodeKind, PrimitiveParams, ResetKind, ResizeMode,
    SmallVec,
};

/// 一次组合求值的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// 已求出的驱动值，位宽恒为调用方给定的 `width`。
    Value(LogicVec),
    /// 不经组合求值器的节点：源节点的值来自激励或参数，`Output` 边界没有输出端口。
    NotEvaluable,
    /// 求值尚未实现的原语（`Submodule`，以及 `Resize` 的 `SignExtend` 模式）。
    Undelivered,
}

/// 首个输出端口的位宽，即求值结果应有的位宽；没有输出端口的节点取 0。
pub fn output_width(node: &FlatNode) -> u32 {
    node.ports
        .iter()
        .find(|port| port.direction == Direction::Out)
        .map_or(0, |port| port.width)
}

fn xvec(width: u32) -> LogicVec {
    LogicVec::filled(width, Logic4::X)
}

/// 对齐到目标位宽：不足补 `pad`，超长截断低位。
///
/// 补 `Zero` 即需求 §4.6.4 的 `ZeroExtend` 与 `Truncate`；要求等位宽的运算补 `X`，
/// 让位宽不一致留在结果里而不是被静默填成 0。
fn align(value: &LogicVec, width: u32, pad: Logic4) -> LogicVec {
    if value.width == width {
        return value.clone();
    }
    LogicVec::from_bits(
        (0..width)
            .map(|index| bit_at(value, index, pad))
            .collect::<SmallVec<_>>(),
    )
}

/// 取第 `index` 位；越界取 `pad`。
fn bit_at(value: &LogicVec, index: u32, pad: Logic4) -> Logic4 {
    value.bits.get(index as usize).copied().unwrap_or(pad)
}

fn has_unknown(value: &LogicVec) -> bool {
    value.bits.iter().any(|bit| !bit.is_known())
}

fn map_bits(value: &LogicVec, op: fn(Logic4) -> Logic4) -> LogicVec {
    LogicVec::from_bits(
        value
            .bits
            .iter()
            .map(|bit| op(*bit))
            .collect::<SmallVec<_>>(),
    )
}

/// 把全部数据输入对齐到 `width` 后逐位归约；`And` / `Or` / `Xor` 共用（需求 §4.6.4：等位宽）。
fn bitwise(ins: &[LogicVec], width: u32, op: fn(Logic4, Logic4) -> Logic4) -> LogicVec {
    let Some(first) = ins.first() else {
        return xvec(width);
    };
    let mut acc = align(first, width, Logic4::X);
    for next in &ins[1..] {
        let rhs = align(next, width, Logic4::X);
        acc = LogicVec::from_bits(
            acc.bits
                .iter()
                .zip(rhs.bits.iter())
                .map(|(a, b)| op(*a, *b))
                .collect::<SmallVec<_>>(),
        );
    }
    acc
}

/// 行波进位/借位：调用方保证每一位都是 0 或 1。
///
/// `subtract` 用 `a + ~b + 1` 实现，初值即借位入；最高位进位丢弃（需求 §4.6.4：结果同目标位宽）。
fn ripple(lhs: &[Logic4], rhs: &[Logic4], subtract: bool) -> LogicVec {
    let mut carry = subtract;
    let mut bits = SmallVec::with_capacity(lhs.len());
    for (a, b) in lhs.iter().zip(rhs) {
        let x = *a == Logic4::One;
        let y = (*b == Logic4::One) ^ subtract;
        bits.push(if x ^ y ^ carry {
            Logic4::One
        } else {
            Logic4::Zero
        });
        carry = (x && y) || ((x || y) && carry);
    }
    LogicVec::from_bits(bits)
}

/// `Add` / `Sub`：两输入先 Resize 到赋值目标位宽，任一操作数含 X/Z 则整结果取 X（需求 §4.6.4）。
fn arithmetic(ins: &[LogicVec], width: u32, subtract: bool) -> LogicVec {
    let (Some(a), Some(b)) = (ins.first(), ins.get(1)) else {
        return xvec(width);
    };
    let a = align(a, width, Logic4::Zero);
    let b = align(b, width, Logic4::Zero);
    if has_unknown(&a) || has_unknown(&b) {
        return xvec(width);
    }
    ripple(&a.bits, &b.bits, subtract)
}

/// 把 `value` 整体搬 `amount` 位再截断到 `width` 位，空出的位与越界的源位都补 `pad`。
///
/// `left` 为真即 Verilog 的 `<<`：输出第 `i` 位取输入第 `i - amount` 位；`>>` 对偶取
/// `i + amount`。
fn slide(value: &LogicVec, width: u32, amount: u32, left: bool, pad: Logic4) -> LogicVec {
    let mut bits = Vec::with_capacity(width as usize);
    for index in 0..width {
        let source = if left {
            index.checked_sub(amount)
        } else {
            index.checked_add(amount)
        };
        bits.push(source.map_or(pad, |source| bit_at(value, source, pad)));
    }
    LogicVec::from_slice(&bits)
}

/// `Mul`：两输入先 Resize 到目标位宽再相乘，结果取低 `width` 位（需求 §4.6.4）。
///
/// 对齐与未知处理和 `Add` / `Sub` 同一口径：操作数含 X/Z 就整结果取 X。乘法走移位相加，
/// 复用 `ripple`，不引入放得下 `width * width` 位乘积的整数类型。
fn multiply(ins: &[LogicVec], width: u32) -> LogicVec {
    let (Some(a), Some(b)) = (ins.first(), ins.get(1)) else {
        return xvec(width);
    };
    let a = align(a, width, Logic4::Zero);
    let b = align(b, width, Logic4::Zero);
    if has_unknown(&a) || has_unknown(&b) {
        return xvec(width);
    }
    let mut acc = LogicVec::filled(width, Logic4::Zero);
    for bit in 0..width {
        if bit_at(&b, bit, Logic4::Zero) == Logic4::One {
            let partial = slide(&a, width, bit, true, Logic4::Zero);
            acc = ripple(&acc.bits, &partial.bits, false);
        }
    }
    acc
}

fn dsp(ins: &[LogicVec], width: u32) -> LogicVec {
    let (Some(a), Some(b), Some(c)) = (ins.first(), ins.get(1), ins.get(2)) else {
        return xvec(width);
    };
    if has_unknown(a) || has_unknown(b) || has_unknown(c) {
        return xvec(width);
    }
    let product = multiply(ins, width);
    arithmetic(&[product, c.clone()], width, false)
}

/// 把移位量按无符号数读出；含 X/Z 返回 `None`（定不出移几位），位数多于 `u64` 时饱和。
fn magnitude(value: &LogicVec) -> Option<u64> {
    if has_unknown(value) {
        return None;
    }
    let mut amount = 0u64;
    for bit in value.bits.iter().rev() {
        amount = amount.saturating_mul(2);
        if *bit == Logic4::One {
            amount = amount.saturating_add(1);
        }
    }
    Some(amount)
}

/// `Shl` / `Shr`：数据位宽 = 输出位宽，移位量位宽任意（需求 §4.6.4）。
///
/// P0 无 signed，故 `>>` 就是逻辑右移（`>>>` 不在 §4.6.4 的子集里），空出的位补 0；
/// 移位量不小于数据位宽时数据全部移出，结果恒为全 0。数据里的 X/Z 跟着一起搬——
/// 它们只是被搬走的那些位，不像未知操作数那样让整结果定不出来。
fn shift(ins: &[LogicVec], width: u32, left: bool) -> LogicVec {
    let (Some(data), Some(count)) = (ins.first(), ins.get(1)) else {
        return xvec(width);
    };
    let value = align(data, width, Logic4::X);
    let Some(amount) = magnitude(count) else {
        return xvec(width);
    };
    // 移满位宽就是全部移出；这条判断同时保证下面 `amount as u32` 不会回绕成一个小移量。
    if amount >= u64::from(width) {
        return LogicVec::filled(width, Logic4::Zero);
    }
    slide(&value, width, amount as u32, left, Logic4::Zero)
}

/// 1 bit 结果铺成 `width` 位：宽于 1 bit 是畸形网表，高位按 X 解析。
fn flag(bit: Logic4, width: u32) -> LogicVec {
    align(&LogicVec::from_slice(&[bit]), width, Logic4::X)
}

/// `Eq` / `Neq` / `Lt` / `Le` / `Gt` / `Ge`：两输入对齐后按无符号数比，结果恒 1 bit（需求 §4.6.4）。
///
/// 比较位宽取**两输入的最大位宽**而不是输出端口宽度——输出是 1 bit，拿它当目标会把 8 位
/// 操作数截成 1 位。§4.6.4 约束「两输入相等」，位宽不一致时补齐的高位是 X，于是落进下面
/// 那条未知分支，让位宽不一致留在结果里。任一操作数含 X/Z 结果取 `1'bx`：IEEE 1364 的
/// `==` / `!=` 同样在操作数未知时给未知，六个比较符共用这一条。
fn comparison(ins: &[LogicVec], width: u32, holds: fn(Ordering) -> bool) -> LogicVec {
    let (Some(a), Some(b)) = (ins.first(), ins.get(1)) else {
        return flag(Logic4::X, width);
    };
    let operands = a.width.max(b.width);
    let a = align(a, operands, Logic4::X);
    let b = align(b, operands, Logic4::X);
    if has_unknown(&a) || has_unknown(&b) {
        return flag(Logic4::X, width);
    }
    let mut order = Ordering::Equal;
    for index in (0..operands).rev() {
        let lhs = bit_at(&a, index, Logic4::Zero) == Logic4::One;
        let rhs = bit_at(&b, index, Logic4::Zero) == Logic4::One;
        if lhs != rhs {
            order = if lhs {
                Ordering::Greater
            } else {
                Ordering::Less
            };
            break;
        }
    }
    flag(
        if holds(order) {
            Logic4::One
        } else {
            Logic4::Zero
        },
        width,
    )
}

/// `Mux`：`assign w = s ? in1 : in0`（需求 §4.6.10）。
///
/// 端口顺序由 naming 规则固定为 `in0` / `in1` / `sel`（`Mux.sel` 占槽位 2，是 Data-kind），
/// 故数据输入取前两个、选择取第三个。选择为 X/Z 时两路数据相同则输出该值，否则 X。
fn mux(ins: &[LogicVec], width: u32) -> LogicVec {
    let (Some(a), Some(b), Some(sel)) = (ins.first(), ins.get(1), ins.get(2)) else {
        return xvec(width);
    };
    let low = align(a, width, Logic4::X);
    let high = align(b, width, Logic4::X);
    match bit_at(sel, 0, Logic4::X) {
        Logic4::Zero => low,
        Logic4::One => high,
        _ if low == high => low,
        _ => xvec(width),
    }
}

/// `Slice`：`assign w = a[msb:lsb]`，输出第 `i` 位取输入第 `lsb + i` 位。
///
/// `msb < lsb` 与越界位都由 validate 拦下，这里统一按 X 兜住。
fn slice(ins: &[LogicVec], width: u32, lsb: u32, msb: u32) -> LogicVec {
    let Some(input) = ins.first() else {
        return xvec(width);
    };
    if msb < lsb {
        return xvec(width);
    }
    let mut bits = Vec::with_capacity(width as usize);
    for i in 0..width {
        bits.push(bit_at(input, lsb.saturating_add(i), Logic4::X));
    }
    LogicVec::from_slice(&bits)
}

/// `Concat`：`assign w = {in0, in1, ...}`，`in0` 在最高位侧。
///
/// 每个输入按 `widths` 里登记的端口位宽占位，比端口窄的高位补 X、更宽的截断。
fn concat(ins: &[LogicVec], widths: &[u32], width: u32) -> LogicVec {
    let lane = |index: usize| {
        widths
            .get(index)
            .copied()
            .unwrap_or_else(|| ins[index].width)
    };
    let mut bits = vec![Logic4::X; width as usize];
    let mut offset: u32 = ins.iter().enumerate().map(|(i, _)| lane(i)).sum();
    for (i, value) in ins.iter().enumerate() {
        let w = lane(i);
        offset = offset.saturating_sub(w);
        for b in 0..w {
            let dst = offset + b;
            if let Some(slot) = bits.get_mut(dst as usize) {
                *slot = bit_at(value, b, Logic4::X);
            }
        }
    }
    LogicVec::from_slice(&bits)
}

/// LUT 真值表查表：第 0 个输入在索引的最高位，与最小项 `{a, b, c}` 的书写顺序一致。
///
/// 任一输入含 X/Z 即输出 X（无法定位最小项）；表长不足 2^n 时越界项按 X。
fn lut(ins: &[LogicVec], n_inputs: u8, table: &[Logic4], width: u32) -> LogicVec {
    let n = n_inputs as usize;
    let unknown = xvec(width);
    if ins.len() < n {
        return unknown;
    }
    let mut index = 0usize;
    for input in ins.iter().take(n) {
        if has_unknown(input) {
            return unknown;
        }
        index = index * 2 + usize::from(input.bits.first() == Some(&Logic4::One));
    }
    let bit = table.get(index).copied().unwrap_or(Logic4::X);
    flag(bit, width)
}

/// `params` 与 `kind` 不匹配时的兜底：按 X 解析，不 panic。
fn mismatched(width: u32) -> Outcome {
    Outcome::Value(xvec(width))
}

/// 组合原语的一次求值。`ins` 是数据输入端口按端口顺序的当前值，`width` 是输出端口位宽。
pub fn evaluate(kind: NodeKind, params: &PrimitiveParams, ins: &[LogicVec], width: u32) -> Outcome {
    use NodeKind::*;
    let value = match kind {
        // 源节点的值来自激励或参数，`Output` 边界只是负载；DFF 是状态更新，走 `dff_next`。
        Input | Output | Const | Clock | Reset | Enable | Dff => return Outcome::NotEvaluable,
        // Bram 是有状态节点，由 Simulator 处理沿与内存；Submodule 尚未展开求值。
        Bram | Submodule(_) => return Outcome::Undelivered,
        // 需求 §4.6.3：Z 在 `&` / `|` / `^` / `~` 里按 X 处理。`Logic4` 的真值表中 Z 的行列与 X
        // 完全相同，所以直接用表即可，不需要先把 Z 映射成 X。
        And => bitwise(ins, width, Logic4::and),
        Or => bitwise(ins, width, Logic4::or),
        Xor => bitwise(ins, width, Logic4::xor),
        Not => match ins.first() {
            Some(input) => map_bits(&align(input, width, Logic4::X), Logic4::not),
            None => xvec(width),
        },
        LogicNot => match ins.first() {
            Some(input) => align(&input.logic_not(), width, Logic4::X),
            None => xvec(width),
        },
        Add => arithmetic(ins, width, false),
        Sub => arithmetic(ins, width, true),
        Mul => multiply(ins, width),
        Dsp => match params {
            PrimitiveParams::Dsp { .. } => dsp(ins, width),
            _ => return mismatched(width),
        },
        Shl => shift(ins, width, true),
        Shr => shift(ins, width, false),
        Eq => comparison(ins, width, Ordering::is_eq),
        Neq => comparison(ins, width, |order| !order.is_eq()),
        Lt => comparison(ins, width, Ordering::is_lt),
        Le => comparison(ins, width, |order| !order.is_gt()),
        Gt => comparison(ins, width, Ordering::is_gt),
        Ge => comparison(ins, width, |order| !order.is_lt()),
        Mux => mux(ins, width),
        Slice => match params {
            PrimitiveParams::Slice { msb, lsb } => slice(ins, width, *lsb, *msb),
            _ => return mismatched(width),
        },
        Concat => match params {
            PrimitiveParams::Concat { widths } => concat(ins, widths, width),
            _ => return mismatched(width),
        },
        Resize => match params {
            // P0 只有 ZeroExtend 与 Truncate，两者都是「低位保留、高位补 0」（需求 §4.6.4）。
            PrimitiveParams::Resize {
                target_width,
                mode: ResizeMode::ZeroExtend | ResizeMode::Truncate,
            } => align(
                ins.first().unwrap_or(&xvec(*target_width)),
                width,
                Logic4::Zero,
            ),
            PrimitiveParams::Resize {
                mode: ResizeMode::SignExtend,
                ..
            } => return Outcome::Undelivered,
            _ => return mismatched(width),
        },
        Lut => match params {
            PrimitiveParams::Lut { n_inputs, table } => lut(ins, *n_inputs, table, width),
            _ => return mismatched(width),
        },
    };
    Outcome::Value(value)
}

/// 触发 DFF 状态更新的端口事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DffEvent {
    /// `clk` 端口所在 net 的一次变化（最低位 `old` → `new`）。
    Clock { old: Logic4, new: Logic4 },
    /// `rst` 端口所在 net 的一次变化；只有 `Async` 复位据此立即改状态。
    Reset,
}

/// 上电初值：`init` 对齐到数据位宽（需求 §4.6.6 步骤 1）。
pub fn dff_init(params: &PrimitiveParams, width: u32) -> Option<LogicVec> {
    match params {
        PrimitiveParams::Dff { init, .. } => Some(align(init, width, Logic4::X)),
        _ => None,
    }
}

/// IEEE 1364 的沿判据：`posedge` 是新值为 1 且旧值不为 1（含 X/Z→1），`negedge` 对偶。
///
/// 时钟恒 Z 或未连接的 clk 网络因此不产生沿，该实例时序逻辑不推进（需求 §4.6.5）。
fn is_sensitive(edge: Edge, old: Logic4, new: Logic4) -> bool {
    match edge {
        Edge::Posedge => new == Logic4::One && old != Logic4::One,
        Edge::Negedge => new == Logic4::Zero && old != Logic4::Zero,
    }
}

/// 一次端口事件后的 DFF 新状态；`None` = 保持当前 `q`。
///
/// `rst_active` / `en_active` 是控制端口当前是否处于有效电平。复位极性不在 DFF 参数里
/// （需求 §4.6.9 把 `active_low` 挂在 Reset 源的实例激励上），故由调用方判定后传进来。
pub fn dff_next(
    params: &PrimitiveParams,
    event: DffEvent,
    d: &LogicVec,
    rst_active: bool,
    en_active: bool,
    width: u32,
) -> Option<LogicVec> {
    let PrimitiveParams::Dff {
        edge,
        reset,
        enable,
        init,
        reset_value,
    } = params
    else {
        return None;
    };
    let held = || align(reset_value.as_ref().unwrap_or(init), width, Logic4::X);
    match event {
        // 异步复位：有效电平一到就写；释放复位不改状态，`q` 保持复位值到下一个时钟沿（§4.6.6 步骤 4）。
        DffEvent::Reset if *reset == ResetKind::Async && rst_active => Some(held()),
        DffEvent::Reset => None,
        DffEvent::Clock { old, new } => {
            if !is_sensitive(*edge, old, new) {
                return None;
            }
            // 复位有效时沿不采样 `d`：同步复位在沿上生效，异步复位此刻也应压过数据。
            if *reset != ResetKind::None && rst_active {
                return Some(held());
            }
            if *enable && !en_active {
                return None;
            }
            Some(align(d, width, Logic4::X))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::SmallVec;
    use Logic4::{One, Zero, X, Z};

    fn v(bits: &[Logic4]) -> LogicVec {
        LogicVec::from_slice(bits)
    }

    fn value(kind: NodeKind, params: PrimitiveParams, ins: &[LogicVec], width: u32) -> LogicVec {
        match evaluate(kind, &params, ins, width) {
            Outcome::Value(value) => value,
            other => panic!("expected a value, got {other:?}"),
        }
    }

    fn dff(
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: LogicVec,
        reset_value: Option<LogicVec>,
    ) -> PrimitiveParams {
        PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        }
    }

    #[test]
    fn source_and_sequential_kinds_are_not_combinational() {
        for kind in [
            NodeKind::Input,
            NodeKind::Output,
            NodeKind::Const,
            NodeKind::Clock,
            NodeKind::Reset,
            NodeKind::Enable,
            NodeKind::Dff,
        ] {
            assert_eq!(
                evaluate(kind, &PrimitiveParams::None, &[], 1),
                Outcome::NotEvaluable
            );
        }
    }

    #[test]
    fn undelivered_kinds_are_reported_as_such() {
        let kind = NodeKind::Submodule(verilite_core::SubmoduleRef { graph: 0 });
        assert_eq!(
            evaluate(kind, &PrimitiveParams::None, &[v(&[One])], 1),
            Outcome::Undelivered
        );
        // SignExtend 排 P1（需求 §4.6.4）。
        let resize = PrimitiveParams::Resize {
            target_width: 4,
            mode: ResizeMode::SignExtend,
        };
        assert_eq!(
            evaluate(NodeKind::Resize, &resize, &[v(&[One])], 4),
            Outcome::Undelivered
        );
    }

    #[test]
    fn and_or_xor_use_the_four_state_tables() {
        let four = PrimitiveParams::None;
        // 需求 §4.6.3 的四态要点。
        assert_eq!(
            value(NodeKind::And, four.clone(), &[v(&[Zero]), v(&[X])], 1),
            v(&[Zero])
        );
        assert_eq!(
            value(NodeKind::Or, four.clone(), &[v(&[One]), v(&[X])], 1),
            v(&[One])
        );
        assert_eq!(
            value(NodeKind::And, four.clone(), &[v(&[Zero]), v(&[Z])], 1),
            v(&[Zero])
        );
        assert_eq!(
            value(NodeKind::Or, four.clone(), &[v(&[One]), v(&[Z])], 1),
            v(&[One])
        );
        assert_eq!(
            value(NodeKind::Xor, four.clone(), &[v(&[One]), v(&[Z])], 1),
            v(&[X])
        );
        assert_eq!(
            value(
                NodeKind::And,
                four,
                &[v(&[One, Zero, X, Z]), v(&[One, One, One, Zero])],
                4
            ),
            v(&[One, Zero, X, Zero])
        );
    }

    #[test]
    fn not_is_per_bit_and_logic_not_is_one_bit() {
        assert_eq!(
            value(
                NodeKind::Not,
                PrimitiveParams::None,
                &[v(&[One, Zero, Z])],
                3
            ),
            v(&[Zero, One, X])
        );
        assert_eq!(
            value(
                NodeKind::LogicNot,
                PrimitiveParams::None,
                &[v(&[Zero, Zero])],
                1
            ),
            v(&[One])
        );
        assert_eq!(
            value(
                NodeKind::LogicNot,
                PrimitiveParams::None,
                &[v(&[Zero, One])],
                1
            ),
            v(&[Zero])
        );
        assert_eq!(
            value(
                NodeKind::LogicNot,
                PrimitiveParams::None,
                &[v(&[Zero, X])],
                1
            ),
            v(&[X])
        );
    }

    #[test]
    fn add_and_sub_resize_operands_to_the_target_width() {
        // 3 + 1 = 4，两操作数先扩展到目标 4 位。
        assert_eq!(
            value(
                NodeKind::Add,
                PrimitiveParams::None,
                &[v(&[One, One]), v(&[One])],
                4
            ),
            v(&[Zero, Zero, One, Zero])
        );
        // 1 + 1 在 1 位目标下溢出丢弃进位。
        assert_eq!(
            value(
                NodeKind::Add,
                PrimitiveParams::None,
                &[v(&[One]), v(&[One])],
                1
            ),
            v(&[Zero])
        );
        // 3 - 1 = 2。
        assert_eq!(
            value(
                NodeKind::Sub,
                PrimitiveParams::None,
                &[v(&[One, One]), v(&[One])],
                3
            ),
            v(&[Zero, One, Zero])
        );
        // 0 - 1 借位溢出成全 1（截断到目标位宽的补码）。
        assert_eq!(
            value(
                NodeKind::Sub,
                PrimitiveParams::None,
                &[v(&[Zero]), v(&[One])],
                3
            ),
            v(&[One, One, One])
        );
    }

    #[test]
    fn arithmetic_with_an_unknown_operand_is_all_x() {
        assert_eq!(
            value(
                NodeKind::Add,
                PrimitiveParams::None,
                &[v(&[One, X]), v(&[One, Zero])],
                2
            ),
            v(&[X, X])
        );
        assert_eq!(
            value(
                NodeKind::Sub,
                PrimitiveParams::None,
                &[v(&[One, Zero]), v(&[Z])],
                2
            ),
            v(&[X, X])
        );
    }

    #[test]
    fn mul_resizes_operands_to_the_target_width() {
        // 6 × 7 = 42，4 位目标下取低 4 位 = 10。
        assert_eq!(
            value(
                NodeKind::Mul,
                PrimitiveParams::None,
                &[v(&[Zero, One, One]), v(&[One, One, One])],
                4
            ),
            v(&[Zero, One, Zero, One])
        );
        // 3 × 3 = 9：3 位目标截掉最高位，剩 1。
        assert_eq!(
            value(
                NodeKind::Mul,
                PrimitiveParams::None,
                &[v(&[One, One]), v(&[One, One])],
                3
            ),
            v(&[One, Zero, Zero])
        );
        // 窄于目标的操作数按 ZeroExtend 补齐：4 × 1 = 4。
        assert_eq!(
            value(
                NodeKind::Mul,
                PrimitiveParams::None,
                &[v(&[Zero, Zero, One, Zero]), v(&[One])],
                4
            ),
            v(&[Zero, Zero, One, Zero])
        );
        // 任一操作数含未知即整结果取 X，与 `Add` / `Sub` 同一口径。
        assert_eq!(
            value(
                NodeKind::Mul,
                PrimitiveParams::None,
                &[v(&[One, X]), v(&[One, One])],
                2
            ),
            v(&[X, X])
        );
        assert_eq!(
            value(
                NodeKind::Mul,
                PrimitiveParams::None,
                &[v(&[One, Zero]), v(&[One, Z])],
                2
            ),
            v(&[X, X])
        );
    }

    #[test]
    fn dsp_multiplies_and_adds_modulo_width_with_all_x_unknown_propagation() {
        let params = PrimitiveParams::Dsp { width: 4 };
        assert_eq!(
            value(
                NodeKind::Dsp,
                params.clone(),
                &[v(&[One, One]), v(&[Zero, One]), v(&[One])],
                4
            ),
            v(&[One, One, One, Zero])
        );
        assert_eq!(
            value(
                NodeKind::Dsp,
                params.clone(),
                &[v(&[One, One]), v(&[One, One]), v(&[One, One])],
                4
            ),
            v(&[Zero, Zero, One, One])
        );
        for index in 0..3 {
            let mut inputs = vec![v(&[One, One]), v(&[One, Zero]), v(&[One])];
            inputs[index] = v(&[One, X]);
            assert_eq!(value(NodeKind::Dsp, params.clone(), &inputs, 4), v(&[X; 4]));
        }
    }

    #[test]
    fn shift_fills_with_zero_and_reads_an_arbitrary_width_amount() {
        // 4'b1011 = 11：左移一位 = 22 截成 6，右移一位 = 5。
        let data = || v(&[One, One, Zero, One]);
        let by_one = || v(&[One]);
        assert_eq!(
            value(NodeKind::Shl, PrimitiveParams::None, &[data(), by_one()], 4),
            v(&[Zero, One, One, Zero])
        );
        assert_eq!(
            value(NodeKind::Shr, PrimitiveParams::None, &[data(), by_one()], 4),
            v(&[One, Zero, One, Zero])
        );
        // 移位量位宽任意：8 位的 2 与 2 位的 2 是同一个移量。
        let wide = v(&[Zero, One, Zero, Zero, Zero, Zero, Zero, Zero]);
        let narrow = v(&[Zero, One]);
        assert_eq!(
            value(NodeKind::Shl, PrimitiveParams::None, &[data(), wide], 4),
            value(NodeKind::Shl, PrimitiveParams::None, &[data(), narrow], 4)
        );
        // 移位量 0 是原值。
        assert_eq!(
            value(
                NodeKind::Shl,
                PrimitiveParams::None,
                &[v(&[Zero, One]), v(&[Zero])],
                2
            ),
            v(&[Zero, One])
        );
        // 移满位宽把数据全清掉，不留 X。
        let by_four = v(&[Zero, Zero, One]);
        assert_eq!(
            value(
                NodeKind::Shl,
                PrimitiveParams::None,
                &[data(), by_four.clone()],
                4
            ),
            v(&[Zero, Zero, Zero, Zero])
        );
        assert_eq!(
            value(NodeKind::Shr, PrimitiveParams::None, &[data(), by_four], 4),
            v(&[Zero, Zero, Zero, Zero])
        );
        // 数据里的 X 跟着搬，空出来的位仍是 0。
        assert_eq!(
            value(
                NodeKind::Shl,
                PrimitiveParams::None,
                &[v(&[X, One]), v(&[One])],
                2
            ),
            v(&[Zero, X])
        );
        // 移位量含 X/Z 就定不出移几位：整结果取 X。
        assert_eq!(
            value(
                NodeKind::Shl,
                PrimitiveParams::None,
                &[v(&[One, One]), v(&[X])],
                2
            ),
            v(&[X, X])
        );
        assert_eq!(
            value(
                NodeKind::Shr,
                PrimitiveParams::None,
                &[v(&[One, One]), v(&[Z])],
                2
            ),
            v(&[X, X])
        );
    }

    #[test]
    fn comparisons_follow_the_unsigned_magnitude_order() {
        let against = |kind: NodeKind, lhs: LogicVec, rhs: LogicVec| {
            value(kind, PrimitiveParams::None, &[lhs, rhs], 1)
        };
        let two = || v(&[Zero, One]);
        let three = || v(&[One, One]);
        // 2 < 3。
        for (kind, expected) in [
            (NodeKind::Eq, Zero),
            (NodeKind::Neq, One),
            (NodeKind::Lt, One),
            (NodeKind::Le, One),
            (NodeKind::Gt, Zero),
            (NodeKind::Ge, Zero),
        ] {
            assert_eq!(
                against(kind, two(), three()),
                v(&[expected]),
                "{kind:?} 判错了 2 < 3"
            );
        }
        // 3 > 2 镜像。
        for (kind, expected) in [
            (NodeKind::Eq, Zero),
            (NodeKind::Neq, One),
            (NodeKind::Lt, Zero),
            (NodeKind::Le, Zero),
            (NodeKind::Gt, One),
            (NodeKind::Ge, One),
        ] {
            assert_eq!(
                against(kind, three(), two()),
                v(&[expected]),
                "{kind:?} 判错了 3 > 2"
            );
        }
        // 2 == 2：等号与两侧的非严格比较都成立。
        for (kind, expected) in [
            (NodeKind::Eq, One),
            (NodeKind::Neq, Zero),
            (NodeKind::Lt, Zero),
            (NodeKind::Le, One),
            (NodeKind::Gt, Zero),
            (NodeKind::Ge, One),
        ] {
            assert_eq!(
                against(kind, two(), two()),
                v(&[expected]),
                "{kind:?} 判错了 2 == 2"
            );
        }
        // 最低位大不代表数值大：大小由最高位往下定，1 < 6。
        assert_eq!(
            against(NodeKind::Lt, v(&[One, Zero, Zero]), v(&[Zero, One, One])),
            v(&[One]),
            "比较按位序从低位比就错了"
        );
    }

    /// 验收判据「比较类输出位宽恒 1 bit」：结果宽度只由输出端口决定，与操作数位宽无关。
    #[test]
    fn every_comparison_is_exactly_one_bit_wide() {
        let kinds = [
            NodeKind::Eq,
            NodeKind::Neq,
            NodeKind::Lt,
            NodeKind::Le,
            NodeKind::Gt,
            NodeKind::Ge,
        ];
        let all_one = v(&[One; 16]);
        let all_zero = v(&[Zero; 16]);
        for kind in kinds {
            assert_eq!(
                value(
                    kind,
                    PrimitiveParams::None,
                    &[all_one.clone(), all_zero.clone()],
                    1
                )
                .width,
                1,
                "{kind:?} 的 16 位操作数不该把输出撑宽"
            );
            // 输出端口宽于 1 bit 是畸形网表：最低位是比较结果，高位按 X 解析。
            let padded = value(
                kind,
                PrimitiveParams::None,
                &[all_one.clone(), all_zero.clone()],
                3,
            );
            assert!(
                padded.bits.first().is_some_and(|bit| bit.is_known()),
                "{kind:?} 的最低位是比较结果，不该是 X"
            );
            assert_eq!(
                padded.bits[1..].to_vec(),
                vec![X, X],
                "{kind:?} 的畸形高位按 X 解析"
            );
        }
    }

    #[test]
    fn comparisons_leave_unknown_and_mismatched_widths_visible() {
        // 任一操作数含 X/Z 即定不出大小，六个比较符统一给 `1'bx`——两个同样的 X 也不判相等
        // （IEEE 1364 的 `==` 就是这个口径，需求 §4.6.3 把 Z 并入未知）。
        for kind in [
            NodeKind::Eq,
            NodeKind::Neq,
            NodeKind::Lt,
            NodeKind::Le,
            NodeKind::Gt,
            NodeKind::Ge,
        ] {
            assert_eq!(
                value(
                    kind,
                    PrimitiveParams::None,
                    &[v(&[One, X]), v(&[One, X])],
                    1
                ),
                v(&[X]),
                "{kind:?} 不该把两个 X 操作数判出大小"
            );
            assert_eq!(
                value(
                    kind,
                    PrimitiveParams::None,
                    &[v(&[One, Zero]), v(&[Zero, Z])],
                    1
                ),
                v(&[X]),
                "{kind:?} 的 Z 操作数同样定不出大小"
            );
        }
        // §4.6.4 约束「两输入相等」：位宽不等的畸形网表补齐的是 X，于是结果取 X 而不是静默比大小。
        // 数值上 1'bx 与 4'd1 相等，但位宽不一致必须留在结果里。
        assert_eq!(
            value(
                NodeKind::Eq,
                PrimitiveParams::None,
                &[v(&[One]), v(&[One, Zero, Zero, Zero])],
                1
            ),
            v(&[X])
        );
        // 等位宽下同一个数值仍判相等。
        assert_eq!(
            value(
                NodeKind::Eq,
                PrimitiveParams::None,
                &[v(&[One]), v(&[One])],
                1
            ),
            v(&[One])
        );
    }

    #[test]
    fn mux_selects_on_a_one_bit_selector() {
        let ins = || vec![v(&[Zero, One]), v(&[One, One]), v(&[Zero])];
        assert_eq!(
            value(NodeKind::Mux, PrimitiveParams::None, &ins(), 2),
            v(&[Zero, One])
        );
        let high = vec![v(&[Zero, One]), v(&[One, One]), v(&[One])];
        assert_eq!(
            value(NodeKind::Mux, PrimitiveParams::None, &high, 2),
            v(&[One, One])
        );
        let both_two = vec![v(&[One, One]), v(&[One, One]), v(&[X])];
        assert_eq!(
            value(NodeKind::Mux, PrimitiveParams::None, &both_two, 2),
            v(&[One, One])
        );
        let differ = vec![v(&[Zero, One]), v(&[One, One]), v(&[X])];
        assert_eq!(
            value(NodeKind::Mux, PrimitiveParams::None, &differ, 2),
            v(&[X, X])
        );
    }

    #[test]
    fn slice_reads_a_bit_range_with_lsb_first() {
        let params = PrimitiveParams::Slice { msb: 5, lsb: 2 };
        // in = 0b101010（bit1=1，bit3=1，bit5=1）→ a[5:2] = 0b0101。
        assert_eq!(
            value(
                NodeKind::Slice,
                params.clone(),
                &[v(&[Zero, One, Zero, One, Zero, One, Zero])],
                4
            ),
            v(&[Zero, One, Zero, One])
        );
        // 越界位取 X。
        assert_eq!(
            value(NodeKind::Slice, params, &[v(&[One])], 4),
            v(&[X, X, X, X])
        );
        let reversed = PrimitiveParams::Slice { msb: 1, lsb: 3 };
        assert_eq!(
            value(NodeKind::Slice, reversed, &[v(&[One, One, One])], 2),
            v(&[X, X])
        );
    }

    #[test]
    fn concat_puts_in0_at_the_msb_side() {
        let params = PrimitiveParams::Concat {
            widths: SmallVec::from_slice(&[2, 1]),
        };
        // {2'b01, 1'b1} = 3'b011：in0 在高位侧，bits[0] 是 in1。
        assert_eq!(
            value(
                NodeKind::Concat,
                params.clone(),
                &[v(&[One, Zero]), v(&[One])],
                3
            ),
            v(&[One, One, Zero])
        );
        // 比端口窄的输入高位补 X。
        assert_eq!(
            value(NodeKind::Concat, params, &[v(&[One]), v(&[One])], 3),
            v(&[One, One, X])
        );
    }

    #[test]
    fn resize_zero_extends_and_truncates() {
        let widen = PrimitiveParams::Resize {
            target_width: 4,
            mode: ResizeMode::ZeroExtend,
        };
        assert_eq!(
            value(NodeKind::Resize, widen, &[v(&[One, X])], 4),
            v(&[One, X, Zero, Zero])
        );
        let narrow = PrimitiveParams::Resize {
            target_width: 2,
            mode: ResizeMode::Truncate,
        };
        assert_eq!(
            value(NodeKind::Resize, narrow, &[v(&[One, Zero, One, One])], 2),
            v(&[One, Zero])
        );
    }

    #[test]
    fn lut_indexes_with_in0_at_the_top() {
        // 2 输入与门：表下标 = {in0, in1}。
        let and = PrimitiveParams::Lut {
            n_inputs: 2,
            table: vec![Zero, Zero, Zero, One],
        };
        assert_eq!(
            value(NodeKind::Lut, and.clone(), &[v(&[One]), v(&[One])], 1),
            v(&[One])
        );
        assert_eq!(
            value(NodeKind::Lut, and.clone(), &[v(&[One]), v(&[Zero])], 1),
            v(&[Zero])
        );
        assert_eq!(
            value(NodeKind::Lut, and.clone(), &[v(&[Zero]), v(&[One])], 1),
            v(&[Zero])
        );
        // 任一输入未知即无法定位最小项。
        assert_eq!(
            value(NodeKind::Lut, and.clone(), &[v(&[X]), v(&[One])], 1),
            v(&[X])
        );
        assert_eq!(value(NodeKind::Lut, and, &[v(&[One]), v(&[Z])], 1), v(&[X]));
        // 6 输入查最高项，表越界取 X。
        let six = PrimitiveParams::Lut {
            n_inputs: 6,
            table: vec![Zero; 63],
        };
        let all_one = vec![v(&[One]); 6];
        assert_eq!(value(NodeKind::Lut, six.clone(), &all_one, 1), v(&[X]));
        let wide = PrimitiveParams::Lut {
            n_inputs: 2,
            table: vec![Zero, Zero, Zero, One],
        };
        // 输出端口宽于 1 位是畸形网表：最低位是查表结果，高位按 X 解析。
        assert_eq!(
            value(NodeKind::Lut, wide, &[v(&[One]), v(&[One])], 3),
            v(&[One, X, X])
        );
        // 操作数少于 n_inputs 是 validate 拦下的畸形网表。
        assert_eq!(value(NodeKind::Lut, six, &all_one[..5], 1), v(&[X]));
    }

    #[test]
    fn wrong_params_evaluate_to_x() {
        assert_eq!(
            value(NodeKind::Slice, PrimitiveParams::None, &[v(&[One])], 2),
            v(&[X, X])
        );
        assert_eq!(
            evaluate(NodeKind::Lut, &PrimitiveParams::None, &[], 1),
            Outcome::Value(v(&[X]))
        );
    }

    #[test]
    fn dff_init_aligns_to_the_data_width() {
        let params = dff(Edge::Posedge, ResetKind::None, false, v(&[One, Zero]), None);
        assert_eq!(dff_init(&params, 2), Some(v(&[One, Zero])));
        assert_eq!(dff_init(&PrimitiveParams::None, 2), None);
    }

    #[test]
    fn dff_samples_d_on_the_sensitive_edge_only() {
        let params = dff(Edge::Posedge, ResetKind::None, false, v(&[Zero]), None);
        let d = v(&[One]);
        let edge = |old: Logic4, new: Logic4| DffEvent::Clock { old, new };
        assert_eq!(
            dff_next(&params, edge(Zero, One), &d, false, true, 1),
            Some(v(&[One]))
        );
        // X→1 同样是 posedge（IEEE 1364），Z→1 也是。
        assert_eq!(
            dff_next(&params, edge(X, One), &d, false, true, 1),
            Some(v(&[One]))
        );
        assert_eq!(
            dff_next(&params, edge(Z, One), &d, false, true, 1),
            Some(v(&[One]))
        );
        // 非敏感沿与未知电平的旧→新都不动。
        assert_eq!(dff_next(&params, edge(One, Zero), &d, false, true, 1), None);
        assert_eq!(dff_next(&params, edge(One, One), &d, false, true, 1), None);
        assert_eq!(dff_next(&params, edge(Z, X), &d, false, true, 1), None);
        // negedge 镜像。
        let neg = dff(Edge::Negedge, ResetKind::None, false, v(&[Zero]), None);
        assert_eq!(
            dff_next(&neg, edge(One, Zero), &d, false, true, 1),
            Some(v(&[One]))
        );
        assert_eq!(dff_next(&neg, edge(Zero, One), &d, false, true, 1), None);
    }

    #[test]
    fn dff_enable_gates_the_sampled_value() {
        let params = dff(Edge::Posedge, ResetKind::None, true, v(&[Zero]), None);
        let d = v(&[One]);
        let rising = DffEvent::Clock {
            old: Zero,
            new: One,
        };
        assert_eq!(dff_next(&params, rising, &d, false, false, 1), None);
        // 使能端口取 X 视为不使能（Verilog `if (ce)` 的假分支）。
        assert_eq!(
            dff_next(&params, rising, &d, false, true, 1),
            Some(d.clone())
        );
    }

    #[test]
    fn sync_reset_wins_at_the_edge_and_holds_otherwise() {
        let params = dff(
            Edge::Posedge,
            ResetKind::Sync,
            false,
            v(&[One, One]),
            Some(v(&[Zero, Zero])),
        );
        let d = v(&[One, Zero]);
        let rising = DffEvent::Clock {
            old: Zero,
            new: One,
        };
        // 复位有效时沿上写 reset_value，不采样 d。
        assert_eq!(
            dff_next(&params, rising, &d, true, true, 2),
            Some(v(&[Zero, Zero]))
        );
        assert_eq!(
            dff_next(&params, rising, &d, false, true, 2),
            Some(d.clone())
        );
        // 同步复位只由沿采样：电平变化不当场生效（需求 §4.6.9）。
        assert_eq!(dff_next(&params, DffEvent::Reset, &d, true, true, 2), None);
    }

    #[test]
    fn async_reset_holds_without_a_clock_edge() {
        let params = dff(Edge::Posedge, ResetKind::Async, false, v(&[One]), None);
        let d = v(&[Zero]);
        // 无 reset_value 时回落到 init（需求 §4.6.6 步骤 3）。
        assert_eq!(
            dff_next(&params, DffEvent::Reset, &d, true, true, 1),
            Some(v(&[One]))
        );
        // 释放复位不改状态：`q` 保持复位值到下一个沿。
        assert_eq!(dff_next(&params, DffEvent::Reset, &d, false, true, 1), None);
        // 复位有效期间的沿仍写复位值，不采样 d。
        assert_eq!(
            dff_next(
                &params,
                DffEvent::Clock {
                    old: Zero,
                    new: One
                },
                &d,
                true,
                true,
                1
            ),
            Some(v(&[One]))
        );
    }
}
