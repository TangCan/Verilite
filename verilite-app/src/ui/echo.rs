//! 仿真回显的取值与配色（需求 FR-GUI-08、设计 §7.7）。
//!
//! 画布上的连线取的是**降级后 net 的生效值**，未应用（pending）的编辑不参与着色：
//! 回显说的是「仿真跑的是什么」，不是「图上画的是什么」。
//!
//! 多比特 net 归约成四态 + 一个总线档，判据自上而下取第一个命中：全 Z → Z；含 X → X；
//! 含 Z（与 0/1 混合）→ X；全 0 → 0；全 1 → 1；0/1 混合 → 总线。混合已知既不是 0 也不是 1，
//! 借 X 的红色会读成冲突，故另立一档。

use egui::Color32;
use verilite_core::{GraphId, InstancePath, Logic4, LogicVec, NodeId, PortId, Project, SignalId};

use crate::bridge::SimHandle;

/// 连线着色档位；`Ord` 无意义，只做判别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Zero,
    One,
    Unknown,
    Floating,
    Bus,
}

impl State {
    pub fn glyph(self) -> &'static str {
        match self {
            State::Zero => "0",
            State::One => "1",
            State::Unknown => "X",
            State::Floating => "Z",
            State::Bus => "=",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            State::Zero => Color32::from_rgb(70, 110, 220),
            State::One => Color32::from_rgb(60, 180, 90),
            State::Unknown => Color32::from_rgb(200, 60, 60),
            State::Floating => Color32::from_rgb(120, 120, 120),
            State::Bus => Color32::from_rgb(220, 180, 60),
        }
    }
}

pub fn state_of(value: &LogicVec) -> State {
    let bits = known(value);
    match (bits.zero, bits.one, bits.x, bits.z, value.width) {
        (_, _, _, z, w) if z == w => State::Floating,
        (_, _, x, _, _) if x > 0 => State::Unknown,
        (_, _, _, z, _) if z > 0 => State::Unknown,
        (zero, _, _, _, w) if zero == w => State::Zero,
        (_, one, _, _, w) if one == w => State::One,
        _ => State::Bus,
    }
}

#[derive(Default, Clone, Copy)]
struct Counts {
    zero: u32,
    one: u32,
    x: u32,
    z: u32,
}

fn known(value: &LogicVec) -> Counts {
    let mut c = Counts::default();
    for bit in &value.bits {
        match bit {
            Logic4::Zero => c.zero += 1,
            Logic4::One => c.one += 1,
            Logic4::X => c.x += 1,
            Logic4::Z => c.z += 1,
        }
    }
    c
}

/// 连线上的文字：单位号与未知态写字母，已知总线写十进制值。
///
/// 位宽 > 64 时不折算十进制（`u64` 放不下），退回状态字母；P0 的 `LogicVec` 按 64 位小缓冲设计，
/// 超 64 位只在阶段 2 的 Verilog 隐式扩展里出现。
pub fn label(value: &LogicVec) -> String {
    let state = state_of(value);
    if value.width == 1 || !matches!(state, State::Zero | State::One | State::Bus) {
        return state.glyph().to_string();
    }
    match numeric(value) {
        Some(v) => v.to_string(),
        None => state.glyph().to_string(),
    }
}

/// 全为已知位时折算无符号值；`bits[0]` 是 LSB（需求 §7.2）。
pub fn numeric(value: &LogicVec) -> Option<u64> {
    if value.width == 0 || value.width > 64 {
        return None;
    }
    let mut out: u64 = 0;
    for (index, bit) in value.bits.iter().enumerate() {
        match bit {
            Logic4::Zero => {}
            Logic4::One => out |= 1u64 << index,
            _ => return None,
        }
    }
    Some(out)
}

/// 连线着色只在 root 图生效：画布显示的是**图**而不是某一次实例，同一子图被实例化多次时
/// net 不唯一，实例路径的选择排阶段 1b（需求 FR-GUI-12 层次导航）。
///
/// 实例路径按降级期的口径由节点名拼成（`lower::child`），故改名后须重新应用才取得到值。
pub fn node_path(project: &Project, graph: GraphId, node: NodeId) -> Option<InstancePath> {
    if project.root != graph {
        return None;
    }
    let name = &project.graphs.get(&graph)?.nodes.get(&node)?.name;
    Some(InstancePath::root(name.clone()))
}

/// 编辑期端点 → net：两端点在同一 net 类里，取连线任一端都得到同一个 net。
pub fn endpoint_signal(
    sim: &SimHandle,
    project: &Project,
    graph: GraphId,
    node: NodeId,
    port: PortId,
) -> Option<SignalId> {
    let path = node_path(project, graph, node)?;
    let slot = slot_of(project, graph, node, port)?;
    sim.signal_of_port(&path, slot)
}

/// 端口槽位 = 该端口在 `Node.ports` 里的下标，与降级期 `endpoint_of` 同一口径（设计 §4.6）。
fn slot_of(project: &Project, graph: GraphId, node: NodeId, port: PortId) -> Option<u8> {
    let ports = &project.graphs.get(&graph)?.nodes.get(&node)?.ports;
    u8::try_from(ports.iter().position(|p| *p == port)?).ok()
}

/// 连线当前生效值；取不到 net（未应用、改名、非 root）即 `None`，不着色。
pub fn endpoint_value(
    sim: &SimHandle,
    project: &Project,
    graph: GraphId,
    node: NodeId,
    port: PortId,
) -> Option<LogicVec> {
    let signal = endpoint_signal(sim, project, graph, node, port)?;
    Some(sim.query_signal(signal).clone())
}

/// 波形纵轴：单位号用四态电平（自下而上 Z/0/X/1，四档都可辨），总线用十进制值。
///
/// 两套刻度共用一根纵轴是阶段 1a 的口径：单位号 net 的取值只会落在 0—3，
/// 总线 trace 落在 0 以上，读波形时以 trace 名字里的位宽为准。
pub fn wave_level(value: &LogicVec) -> f64 {
    if value.width == 1 {
        return match value.bits.first() {
            Some(Logic4::Zero) => 1.0,
            Some(Logic4::One) => 3.0,
            Some(Logic4::X) => 2.0,
            _ => 0.0,
        };
    }
    match numeric(value) {
        Some(v) => v as f64,
        None => 2.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::LogicVec;

    fn vec(bits: &[Logic4]) -> LogicVec {
        LogicVec::from_slice(bits)
    }

    #[test]
    fn the_five_tints_are_pairwise_distinct() {
        let states = [
            State::Zero,
            State::One,
            State::Unknown,
            State::Floating,
            State::Bus,
        ];
        for (i, a) in states.iter().enumerate() {
            for (j, b) in states.iter().enumerate() {
                if i != j {
                    assert_ne!(a.color(), b.color(), "档 {i} 与档 {j} 同色");
                    assert_ne!(a.glyph(), b.glyph(), "档 {i} 与档 {j} 同字");
                }
            }
        }
    }

    #[test]
    fn a_vector_reduces_to_one_state_from_the_top_of_the_rule() {
        use Logic4::*;
        assert_eq!(state_of(&vec(&[Zero])), State::Zero);
        assert_eq!(state_of(&vec(&[One])), State::One);
        assert_eq!(state_of(&vec(&[X])), State::Unknown);
        assert_eq!(state_of(&vec(&[Z])), State::Floating);
        assert_eq!(state_of(&vec(&[Zero, Zero])), State::Zero);
        assert_eq!(state_of(&vec(&[One, One])), State::One);
        assert_eq!(state_of(&vec(&[Zero, One])), State::Bus);
        // X 优先于 Z 混合，Z 优先于总线：浮空与冲突都不许被读成「有值」。
        assert_eq!(state_of(&vec(&[One, X])), State::Unknown);
        assert_eq!(state_of(&vec(&[Zero, Z])), State::Unknown);
        assert_eq!(state_of(&vec(&[X, Z])), State::Unknown);
        assert_eq!(state_of(&vec(&[Z, Z])), State::Floating);
    }

    #[test]
    fn the_label_is_a_letter_for_one_bit_and_a_number_for_a_known_bus() {
        use Logic4::*;
        assert_eq!(label(&vec(&[Zero])), "0");
        assert_eq!(label(&vec(&[One])), "1");
        assert_eq!(label(&vec(&[X])), "X");
        assert_eq!(label(&vec(&[Z])), "Z");
        assert_eq!(label(&vec(&[One, Zero, One])), "5", "LSB 在前（需求 §7.2）");
        assert_eq!(label(&vec(&[One, One])), "3");
        assert_eq!(label(&vec(&[One, X])), "X", "含未知位不编造数值");
    }

    #[test]
    fn one_bit_levels_carry_the_four_states_upward_and_buses_use_the_value() {
        use Logic4::*;
        assert_eq!(wave_level(&vec(&[Z])), 0.0);
        assert_eq!(wave_level(&vec(&[Zero])), 1.0);
        assert_eq!(wave_level(&vec(&[X])), 2.0);
        assert_eq!(wave_level(&vec(&[One])), 3.0);
        assert_eq!(wave_level(&vec(&[One, Zero, One])), 5.0);
        assert_eq!(
            wave_level(&vec(&[One, X])),
            2.0,
            "未知总线落在 X 档而不是 0"
        );
    }

    #[test]
    fn numeric_conversion_gives_up_above_the_representable_width() {
        assert_eq!(numeric(&LogicVec::filled(65, Logic4::One)), None);
        assert_eq!(numeric(&LogicVec::filled(0, Logic4::Zero)), None);
        assert_eq!(numeric(&LogicVec::filled(64, Logic4::One)), Some(u64::MAX));
    }
}
