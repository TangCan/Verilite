//! 源节点的激励取值与「原语求值是否已交付」判据（设计 §7.2 / §12.1 `sim::eval`）。
//!
//! 本文件负责**初始化**时每个节点该不该有驱动值：源节点（Const / Input / Clock / Reset /
//! Enable）按激励取值，DFF 按 `init` 取上电初值，其余节点的初值由 `sim::prim` 求出。取不到
//! 驱动值的节点登记为 `Seed::Unevaluated`，其输出按 X 解析，并在初始化时按原语类别各发一条
//! Warning——「还没实现」必须是可见诊断，不能伪装成 X 结果。

use verilite_core::{FlatNode, Logic4, LogicVec, NodeKind, NodeStimulus, PrimitiveParams};

use crate::prim::{dff_init, output_width};

/// 节点在 `Simulator::new` 时的初始驱动状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seed {
    /// 立即出现在节点输出端口上的驱动值。
    Live(LogicVec),
    /// Input 的配置值尚未生效：当前驱动 `current`，下一主时钟上升沿写入 `value`（需求 §4.6.1）。
    AwaitRisingEdge { current: LogicVec, value: LogicVec },
    /// 求值尚未交付的原语：不登记驱动值，其输出 net 按 X 解析。
    Unevaluated,
}

/// `has_primary_clock` 决定 Input 的配置值是排队到下一上升沿还是立即生效（需求 §4.6.1）。
pub fn seed(node: &FlatNode, stimulus: Option<&NodeStimulus>, has_primary_clock: bool) -> Seed {
    match &node.kind {
        NodeKind::Const => match &node.params {
            PrimitiveParams::Const(value) => Seed::Live(value.clone()),
            // 参数类型与节点类别不符由 validate 在编辑期拦下（DffParamsInvalid / ParamInvalid），
            // 这里不静默补值：按未交付处理，net 解析为 X。
            _ => Seed::Unevaluated,
        },
        NodeKind::Input => match (stimulus, has_primary_clock) {
            (Some(NodeStimulus::Input(value)), true) => Seed::AwaitRisingEdge {
                // 排队期间该 net 没有已知驱动，按未连接取 Z（需求 §4.6.3 / FR-SIM-09）。
                current: LogicVec::filled(output_width(node), Logic4::Z),
                value: value.clone(),
            },
            (Some(NodeStimulus::Input(value)), false) => Seed::Live(value.clone()),
            _ => Seed::Live(LogicVec::filled(output_width(node), Logic4::Z)),
        },
        NodeKind::Clock => match stimulus {
            // 运行中的 Clock 从低电平起，第一个沿是 tick 0 的上升沿（需求 §4.6.7）。
            // 非 primary Clock 同样排产（002 §7.2 多时钟口径），只是不推进主周期数。
            Some(NodeStimulus::Clock { running: true, .. }) => {
                Seed::Live(LogicVec::from_slice(&[Logic4::Zero]))
            }
            // 停止的时钟没有可推进的沿：clk 恒 Z→X，该实例时序逻辑不推进（需求 §4.6.5）。
            _ => Seed::Live(LogicVec::filled(1, Logic4::Z)),
        },
        NodeKind::Reset => Seed::Live(LogicVec::from_slice(&[match stimulus {
            Some(NodeStimulus::Reset { value, .. }) => *value,
            // 缺省为非激活电平：高有效复位取 0（需求 §4.6.9）。
            _ => Logic4::Zero,
        }])),
        NodeKind::Enable => Seed::Live(LogicVec::from_slice(&[match stimulus {
            Some(NodeStimulus::Enable { value }) => *value,
            // 缺省为使能（需求 §4.6.9）。
            _ => Logic4::One,
        }])),
        // DFF 的上电状态就是 `init`（需求 §4.6.6 步骤 1）；此后只由时钟沿与异步复位改写。
        NodeKind::Dff => match dff_init(&node.params, output_width(node)) {
            Some(value) => Seed::Live(value),
            None => Seed::Unevaluated,
        },
        // 组合原语的初值由 `Simulator::converge` 求出，不在这里登记。
        _ => Seed::Unevaluated,
    }
}
