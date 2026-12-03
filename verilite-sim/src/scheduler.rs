//! 事件调度器（设计 §7.2）。桶按 tick 分片，同 tick 内按 delta 升序弹出。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};

use verilite_core::netlist::NodeStimulus;
use verilite_core::{InstancePath, Logic4, LogicVec, Phase, SignalId};

/// Reset 激励的有效电平：低有效取 0，高有效取 1（需求 §4.6.9）。
fn active_level(active_low: bool) -> Logic4 {
    if active_low {
        Logic4::Zero
    } else {
        Logic4::One
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BucketEvent {
    SignalChange {
        delta: u32,
        signal: SignalId,
        new: LogicVec,
    },
    StimulusApply {
        path: InstancePath,
        value: NodeStimulus,
        sequence_id: Option<u64>,
        before_anchors: bool,
    },
    ClockEdge {
        /// 时钟计划在 `Simulator::clocks` 里的下标。
        clock: usize,
        /// 计划代际：运行时激励更新后，桶里的旧沿据此作废。
        generation: u64,
        phase: Phase,
        /// 主时钟上升沿先于同 tick 的其它锚点执行，先提交排队 Input。
        primary: bool,
    },
    ResetAssert,
    ResetRelease,
}

impl BucketEvent {
    /// 非组合事件是 tick 级锚点（时钟沿、激励写入、复位翻转），排在同 tick 的所有 delta 之前。
    pub(crate) fn delta(&self) -> u32 {
        match self {
            BucketEvent::SignalChange { delta, .. } => *delta,
            _ => 0,
        }
    }

    pub(crate) fn priority(&self) -> u8 {
        match self {
            BucketEvent::StimulusApply {
                before_anchors: true,
                sequence_id: Some(_),
                ..
            } => 0,
            _ => 1,
        }
    }

    /// 同优先级锚点的次序：主时钟上升沿先于其它事件，保证它先提交排队 Input；
    /// 复位释放排在同 tick 的所有时钟沿之后，保证释放当 tick 的沿仍按复位有效处理；
    /// 组合变化排在同 delta 的所有锚点之后。
    pub(crate) fn rank(&self) -> u8 {
        match self {
            BucketEvent::StimulusApply {
                value: NodeStimulus::Reset { active_low, value },
                ..
            } if *value != active_level(*active_low) => 4,
            BucketEvent::ClockEdge {
                primary: true,
                phase: Phase::Rising,
                ..
            } => 1,
            BucketEvent::ClockEdge { .. } => 2,
            BucketEvent::SignalChange { .. } => 3,
            BucketEvent::ResetRelease => 4,
            _ => 0,
        }
    }
}

#[derive(Debug)]
struct QueuedEvent {
    order: (u32, u8, u8, u64),
    event: BucketEvent,
}

impl PartialEq for QueuedEvent {
    fn eq(&self, other: &Self) -> bool {
        self.order == other.order
    }
}

impl Eq for QueuedEvent {}

impl PartialOrd for QueuedEvent {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueuedEvent {
    fn cmp(&self, other: &Self) -> Ordering {
        other.order.cmp(&self.order)
    }
}

#[derive(Debug, Default)]
struct Bucket {
    signals: BinaryHeap<QueuedEvent>,
    anchors: BinaryHeap<QueuedEvent>,
    next_sequence: u64,
}

impl Bucket {
    fn push(&mut self, event: BucketEvent) {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        let queued = QueuedEvent {
            order: (event.delta(), event.priority(), event.rank(), sequence),
            event,
        };
        if matches!(queued.event, BucketEvent::SignalChange { .. }) {
            self.signals.push(queued);
        } else {
            self.anchors.push(queued);
        }
    }

    fn peek(&self, signals_only: bool) -> Option<&QueuedEvent> {
        match (self.signals.peek(), self.anchors.peek(), signals_only) {
            (Some(signal), Some(anchor), false) => {
                Some(if anchor <= signal { signal } else { anchor })
            }
            (Some(signal), _, _) | (_, Some(signal), true) => Some(signal),
            (_, Some(anchor), false) => Some(anchor),
            _ => None,
        }
    }

    fn pop(&mut self, signals_only: bool) -> Option<BucketEvent> {
        let take_signal = match (self.signals.peek(), self.anchors.peek(), signals_only) {
            (Some(signal), Some(anchor), false) => anchor <= signal,
            (Some(_), _, _) => true,
            (_, Some(_), false) => false,
            _ => return None,
        };
        if take_signal {
            self.signals.pop().map(|queued| queued.event)
        } else {
            self.anchors.pop().map(|queued| queued.event)
        }
    }

    fn is_empty(&self) -> bool {
        self.signals.is_empty() && self.anchors.is_empty()
    }

    fn remove_sequence(&mut self, sequence_id: u64) {
        let matches = |queued: &QueuedEvent| {
            !matches!(
                queued.event,
                BucketEvent::StimulusApply {
                    sequence_id: Some(id),
                    ..
                } if id == sequence_id
            )
        };
        self.signals.retain(matches);
        self.anchors.retain(matches);
    }

    fn sequence_remaining(&self, sequence_id: u64) -> usize {
        self.signals
            .iter()
            .chain(self.anchors.iter())
            .filter(|queued| {
                matches!(
                    queued.event,
                    BucketEvent::StimulusApply {
                        sequence_id: Some(id),
                        ..
                    } if id == sequence_id
                )
            })
            .count()
    }
}

#[derive(Debug, Default)]
pub struct Scheduler {
    buckets: BTreeMap<u64, Bucket>,
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, tick: u64, event: BucketEvent) {
        self.buckets.entry(tick).or_default().push(event);
    }

    pub fn remove_sequence(&mut self, sequence_id: u64) {
        for bucket in self.buckets.values_mut() {
            bucket.remove_sequence(sequence_id);
        }
        self.buckets.retain(|_, bucket| !bucket.is_empty());
    }

    pub fn sequence_remaining(&self, sequence_id: u64) -> usize {
        self.buckets
            .values()
            .map(|bucket| bucket.sequence_remaining(sequence_id))
            .sum()
    }

    /// 桶内最早的 tick；没有待办事件时为 `None`。
    pub fn peek_tick(&self) -> Option<u64> {
        self.buckets.keys().next().copied()
    }

    /// 弹出全局最早事件；空队列返回 `None`，即需求 §4.6.4 的正常静止态。
    pub fn pop_earliest(&mut self) -> Option<(u64, BucketEvent)> {
        self.pop_until(u64::MAX)
    }

    /// 弹出 tick 不晚于 `limit` 的最早事件；更晚的事件留在桶里，由调用方下个周期再取。
    pub fn pop_until(&mut self, limit: u64) -> Option<(u64, BucketEvent)> {
        self.pop_where(limit, false)
    }

    /// 只弹出当前窗口内的组合变化；时钟沿与其它 tick 级锚点留在原桶中。
    pub(crate) fn pop_signal_until(&mut self, limit: u64) -> Option<(u64, BucketEvent)> {
        self.pop_where(limit, true)
    }

    fn pop_where(&mut self, limit: u64, signals_only: bool) -> Option<(u64, BucketEvent)> {
        let tick = self.peek_tick()?;
        if tick > limit {
            return None;
        }
        let bucket = self.buckets.get_mut(&tick)?;
        bucket.peek(signals_only)?;
        let event = bucket.pop(signals_only)?;
        if bucket.is_empty() {
            self.buckets.remove(&tick);
        }
        Some((tick, event))
    }

    pub fn is_empty(&self) -> bool {
        self.buckets.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::Logic4;

    fn clock_edge(primary: bool) -> BucketEvent {
        BucketEvent::ClockEdge {
            clock: usize::from(!primary),
            generation: 0,
            phase: Phase::Rising,
            primary,
        }
    }

    fn change(delta: u32, signal: SignalId) -> BucketEvent {
        BucketEvent::SignalChange {
            delta,
            signal,
            new: LogicVec::from_slice(&[Logic4::One]),
        }
    }

    #[test]
    fn an_empty_scheduler_has_nothing_to_pop() {
        let mut s = Scheduler::new();
        assert!(s.is_empty());
        assert_eq!(s.pop_earliest(), None);
    }

    #[test]
    fn earlier_ticks_pop_first() {
        let mut s = Scheduler::new();
        s.push(7, change(0, 1));
        s.push(3, change(0, 2));
        let (tick, _) = s.pop_earliest().expect("两个桶都该有事件");
        assert_eq!(tick, 3);
    }

    #[test]
    fn same_tick_pops_clock_anchor_then_ascending_delta() {
        let mut s = Scheduler::new();
        s.push(5, change(2, 1));
        s.push(5, change(0, 2));
        s.push(5, clock_edge(false));
        s.push(5, change(1, 3));
        let order: Vec<u32> = (0..4)
            .map(|_| s.pop_earliest().unwrap().1.delta())
            .collect();
        assert_eq!(
            order,
            vec![0, 0, 1, 2],
            "时钟沿与 delta 0 先出，其后按 delta 升序"
        );
        assert!(s.is_empty(), "桶取空后应整块移除");
    }

    #[test]
    fn vector_writes_precede_clock_anchors_and_keep_insertion_order() {
        let mut s = Scheduler::new();
        for value in [
            LogicVec::from_slice(&[Logic4::One]),
            LogicVec::from_slice(&[Logic4::Zero]),
        ] {
            s.push(
                5,
                BucketEvent::StimulusApply {
                    path: InstancePath::root("d"),
                    value: NodeStimulus::Input(value),
                    sequence_id: Some(1),
                    before_anchors: true,
                },
            );
        }
        s.push(5, clock_edge(false));
        s.push(5, change(0, 2));
        let mut order = Vec::new();
        while let Some((_, event)) = s.pop_earliest() {
            match event {
                BucketEvent::StimulusApply {
                    value: NodeStimulus::Input(value),
                    ..
                } => order.push(value.bits[0]),
                BucketEvent::ClockEdge { .. } => order.push(Logic4::X),
                BucketEvent::SignalChange { .. } => order.push(Logic4::Z),
                _ => unreachable!(),
            }
        }
        assert_eq!(order, [Logic4::One, Logic4::Zero, Logic4::X, Logic4::Z]);
    }

    #[test]
    fn reset_assert_precedes_and_release_follows_same_tick_clock_edges() {
        let mut s = Scheduler::new();
        s.push(
            5,
            BucketEvent::StimulusApply {
                path: InstancePath::root("rst_n"),
                value: NodeStimulus::Reset {
                    active_low: true,
                    value: Logic4::One,
                },
                sequence_id: None,
                before_anchors: false,
            },
        );
        s.push(5, clock_edge(true));
        s.push(
            5,
            BucketEvent::StimulusApply {
                path: InstancePath::root("rst_n"),
                value: NodeStimulus::Reset {
                    active_low: true,
                    value: Logic4::Zero,
                },
                sequence_id: None,
                before_anchors: false,
            },
        );
        s.push(5, BucketEvent::ResetRelease);
        let mut order = Vec::new();
        while let Some((_, event)) = s.pop_earliest() {
            order.push(match event {
                BucketEvent::StimulusApply {
                    value: NodeStimulus::Reset { value, .. },
                    ..
                } => {
                    if value == Logic4::Zero {
                        "assert"
                    } else {
                        "release"
                    }
                }
                BucketEvent::ClockEdge { .. } => "clock",
                BucketEvent::ResetRelease => "bare-release",
                _ => unreachable!(),
            });
        }
        assert_eq!(
            order,
            ["assert", "clock", "release", "bare-release"],
            "复位置位先于时钟沿，复位释放排在同 tick 的时钟沿之后"
        );
    }

    #[test]
    fn scheduler_keys_pin_the_documented_priority_and_rank_table() {
        let reset_stimulus = |active_low: bool, value: Logic4| BucketEvent::StimulusApply {
            path: InstancePath::root("rst"),
            value: NodeStimulus::Reset { active_low, value },
            sequence_id: None,
            before_anchors: false,
        };
        let vector_write = BucketEvent::StimulusApply {
            path: InstancePath::root("d"),
            value: NodeStimulus::Input(LogicVec::from_slice(&[Logic4::One])),
            sequence_id: Some(1),
            before_anchors: true,
        };
        let plain_write = BucketEvent::StimulusApply {
            path: InstancePath::root("d"),
            value: NodeStimulus::Input(LogicVec::from_slice(&[Logic4::One])),
            sequence_id: None,
            before_anchors: false,
        };

        assert_eq!(vector_write.priority(), 0, "向量写入先于锚点");
        assert_eq!(plain_write.priority(), 1);
        assert_eq!(reset_stimulus(true, Logic4::Zero).priority(), 1);

        assert_eq!(
            reset_stimulus(true, Logic4::Zero).rank(),
            0,
            "低有效置位先于时钟沿"
        );
        assert_eq!(
            reset_stimulus(false, Logic4::One).rank(),
            0,
            "高有效置位同口径"
        );
        assert_eq!(BucketEvent::ResetAssert.rank(), 0);
        assert_eq!(plain_write.rank(), 0);
        assert_eq!(clock_edge(true).rank(), 1, "主时钟上升沿最先");
        assert_eq!(clock_edge(false).rank(), 2, "其它时钟沿其次");
        let primary_falling = BucketEvent::ClockEdge {
            clock: 0,
            generation: 0,
            phase: Phase::Falling,
            primary: true,
        };
        assert_eq!(primary_falling.rank(), 2, "主时钟的下降沿等同其它沿");
        assert_eq!(change(0, 1).rank(), 3, "组合变化在锚点之后");
        assert_eq!(BucketEvent::ResetRelease.rank(), 4, "释放晚于所有时钟沿");
        assert_eq!(
            reset_stimulus(true, Logic4::One).rank(),
            4,
            "释放方向的激励写入同口径"
        );
    }

    #[test]
    fn a_before_anchors_write_without_a_sequence_keeps_priority_one() {
        let write = BucketEvent::StimulusApply {
            path: InstancePath::root("d"),
            value: NodeStimulus::Input(LogicVec::from_slice(&[Logic4::One])),
            sequence_id: None,
            before_anchors: true,
        };
        assert_eq!(
            write.priority(),
            1,
            "向量写入须同时带顺序号，单独 before_anchors 不构成向量写"
        );
        assert_eq!(write.rank(), 0, "仍按锚点自身的 rank 排队");
    }

    #[test]
    fn signal_only_pop_leaves_anchors_and_later_ticks_in_place() {
        let mut s = Scheduler::new();
        s.push(5, change(2, 1));
        s.push(5, clock_edge(false));
        s.push(6, change(0, 2));
        assert_eq!(s.pop_signal_until(5), Some((5, change(2, 1))));
        assert_eq!(s.pop_signal_until(5), None);
        assert_eq!(s.peek_tick(), Some(5));
        assert!(matches!(
            s.pop_earliest(),
            Some((5, BucketEvent::ClockEdge { .. }))
        ));
        assert_eq!(s.pop_earliest(), Some((6, change(0, 2))));
    }

    #[test]
    fn same_tick_clock_edges_put_the_primary_edge_first() {
        let mut s = Scheduler::new();
        s.push(5, clock_edge(false));
        s.push(5, clock_edge(true));
        let order: Vec<usize> = (0..2)
            .map(|_| match s.pop_earliest().unwrap().1 {
                BucketEvent::ClockEdge { clock, .. } => clock,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(order, vec![0, 1], "主时钟上升沿先于同 tick 的其它时钟沿");
    }
}
