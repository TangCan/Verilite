//! 已应用 root 网表的波形导出（设计 §10.3）。

use std::collections::HashSet;
use std::fmt::Write;

use verilite_core::{DiagCode, Diagnostic, GraphId, Logic4, LogicVec, Project, SignalId};

use crate::bridge::{EditorHandle, SimHandle};
use crate::diag::DiagnosticSink;
use crate::ui::wave::driven_nets;

pub const VCD_TIMESCALE: &str = "1ns";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveformSignal {
    pub signal: SignalId,
    pub name: String,
    pub width: u32,
    pub changes: Vec<(u64, LogicVec)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveformFormat {
    Vcd,
    Csv,
}

pub fn collect_signals(
    sim: &mut SimHandle,
    project: &Project,
    graph: GraphId,
) -> Vec<WaveformSignal> {
    let Some(g) = project.graphs.get(&graph) else {
        return Vec::new();
    };
    let mut nets = driven_nets(sim, project, graph, g);
    nets.sort_by_key(|(signal, _)| *signal);
    nets.into_iter()
        .map(|(signal, name)| WaveformSignal {
            signal,
            name,
            width: sim.query_signal(signal).width,
            changes: sim.query_waveform(signal).changes.to_vec(),
        })
        .collect()
}

pub fn render_vcd(signals: &[WaveformSignal]) -> String {
    let mut out = String::new();
    let names = unique_vcd_names(signals);
    let _ = writeln!(out, "$date\n  Verilite waveform export\n$end");
    let _ = writeln!(out, "$version\n  Verilite 1.0\n$end");
    let _ = writeln!(out, "$timescale {VCD_TIMESCALE} $end");
    let _ = writeln!(out, "$scope module top $end");
    for (index, signal) in signals.iter().enumerate() {
        let _ = writeln!(
            out,
            "$var wire {} {} {} $end",
            signal.width,
            vcd_identifier(index),
            names[index]
        );
    }
    let _ = writeln!(out, "$upscope $end");
    let _ = writeln!(out, "$enddefinitions $end");

    let mut changes: Vec<(u64, usize, &LogicVec)> = signals
        .iter()
        .enumerate()
        .flat_map(|(index, signal)| {
            signal
                .changes
                .iter()
                .map(move |(tick, value)| (*tick, index, value))
        })
        .collect();
    changes.sort_by_key(|(tick, index, _)| (*tick, *index));
    let _ = writeln!(out, "$dumpvars");
    let mut at = None;
    for (tick, index, value) in changes {
        if at != Some(tick) {
            let _ = writeln!(out, "#{tick}");
            at = Some(tick);
        }
        let id = vcd_identifier(index);
        if signals[index].width == 1 {
            let _ = writeln!(out, "{}{id}", logic_char(&value.bits[0]));
        } else {
            let bits: String = value.bits.iter().rev().map(logic_char).collect();
            let _ = writeln!(out, "b{bits} {id}");
        }
    }
    let _ = writeln!(out, "$end");
    out
}

pub fn render_csv(signals: &[WaveformSignal], cycle_ticks: Option<u64>) -> String {
    let cycle_ticks = cycle_ticks.filter(|ticks| *ticks != 0);
    let mut out = String::from("tick,cycle,signal,value\n");
    let mut rows: Vec<(u64, usize, &LogicVec)> = signals
        .iter()
        .enumerate()
        .flat_map(|(index, signal)| {
            signal
                .changes
                .iter()
                .map(move |(tick, value)| (*tick, index, value))
        })
        .collect();
    rows.sort_by_key(|(tick, index, _)| (*tick, *index));
    for (tick, index, value) in rows {
        let cycle = cycle_ticks
            .map(|ticks| (tick / ticks).to_string())
            .unwrap_or_default();
        let value: String = value.bits.iter().rev().map(logic_char).collect();
        let _ = writeln!(
            out,
            "{tick},{cycle},{},{}",
            csv_field(&signals[index].name),
            value
        );
    }
    out
}

pub fn export_file(
    path: &str,
    format: WaveformFormat,
    sim: Option<&mut SimHandle>,
    editor: &EditorHandle,
    graph: GraphId,
    sink: &mut DiagnosticSink,
) -> bool {
    let fail = |sink: &mut DiagnosticSink, message: String| {
        sink.push(Diagnostic::error(DiagCode::Other, message));
        false
    };
    if path.trim().is_empty() {
        return fail(sink, "waveform path is empty".into());
    }
    if editor.is_pending() {
        return fail(sink, "未应用修改：先「应用修改」再导出波形".into());
    }
    let Some(sim) = sim else {
        return fail(sink, "无仿真网表：先「应用修改」再导出波形".into());
    };
    let project = editor.project();
    if project.root != graph {
        return fail(sink, "阶段 1a 只导出 root 图的 net".into());
    }
    if !project.graphs.contains_key(&graph) {
        return fail(sink, "当前图不存在，无法导出波形".into());
    }

    let signals = collect_signals(sim, project, graph);
    let text = match format {
        WaveformFormat::Vcd => render_vcd(&signals),
        WaveformFormat::Csv => render_csv(&signals, primary_cycle_ticks(project)),
    };
    if let Err(error) = std::fs::write(path, text) {
        return fail(sink, format!("write waveform `{path}` failed: {error}"));
    }
    true
}

fn primary_cycle_ticks(project: &Project) -> Option<u64> {
    project
        .stimulus
        .clock
        .values()
        .find(|clock| clock.primary)
        .and_then(|clock| clock.period_cycles.checked_mul(2))
}

fn logic_char(bit: &Logic4) -> char {
    match bit {
        Logic4::Zero => '0',
        Logic4::One => '1',
        Logic4::X => 'x',
        Logic4::Z => 'z',
    }
}

const VCD_ALPHABET: &[u8; 94] = b"!\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~";

fn vcd_identifier(index: usize) -> String {
    let mut index = index;
    let mut id = Vec::new();
    loop {
        id.push(VCD_ALPHABET[index % VCD_ALPHABET.len()]);
        index /= VCD_ALPHABET.len();
        if index == 0 {
            break;
        }
    }
    String::from_utf8(id).expect("VCD identifier alphabet is ASCII")
}

fn unique_vcd_names(signals: &[WaveformSignal]) -> Vec<String> {
    let mut used = HashSet::new();
    signals
        .iter()
        .map(|signal| {
            let base = vcd_name(&signal.name);
            let mut name = base.clone();
            let mut suffix = 2;
            while !used.insert(name.clone()) {
                name = format!("{base}_{suffix}");
                suffix += 1;
            }
            name
        })
        .collect()
}

fn vcd_name(name: &str) -> String {
    name.chars()
        .map(|ch| {
            if ch == '$' || !ch.is_ascii_graphic() {
                '_'
            } else {
                ch
            }
        })
        .collect()
}

fn csv_field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use verilite_core::Logic4::{One, Zero, X, Z};

    fn signal(signal: SignalId, name: &str, changes: &[(u64, &[Logic4])]) -> WaveformSignal {
        let changes: Vec<(u64, LogicVec)> = changes
            .iter()
            .map(|(tick, bits)| (*tick, LogicVec::from_slice(bits)))
            .collect();
        WaveformSignal {
            signal,
            name: name.into(),
            width: changes[0].1.width,
            changes,
        }
    }

    #[test]
    fn vcd_golden_preserves_ticks_scalars_vectors_and_unknowns() {
        let signals = [
            signal(
                0,
                "clk Clock.out",
                &[(0, &[Zero]), (2, &[One]), (4, &[Zero])],
            ),
            signal(
                1,
                "bus $out",
                &[(0, &[Zero, One, X, Z]), (3, &[One, One, Zero, One])],
            ),
        ];
        assert_eq!(
            render_vcd(&signals),
            concat!(
                "$date\n  Verilite waveform export\n$end\n",
                "$version\n  Verilite 1.0\n$end\n",
                "$timescale 1ns $end\n",
                "$scope module top $end\n",
                "$var wire 1 ! clk_Clock.out $end\n",
                "$var wire 4 \" bus__out $end\n",
                "$upscope $end\n",
                "$enddefinitions $end\n",
                "$dumpvars\n",
                "#0\n0!\nbzx10 \"\n",
                "#2\n1!\n",
                "#3\nb1011 \"\n",
                "#4\n0!\n",
                "$end\n",
            )
        );
    }

    #[test]
    fn csv_golden_uses_msb_first_values_and_optional_cycles() {
        let signals = [
            signal(
                0,
                "clk Clock.out",
                &[(0, &[Zero]), (2, &[One]), (4, &[Zero])],
            ),
            signal(1, "bus,\"quoted\"", &[(0, &[Zero, One, X, Z])]),
        ];
        assert_eq!(
            render_csv(&signals, Some(2)),
            concat!(
                "tick,cycle,signal,value\n",
                "0,0,clk Clock.out,0\n",
                "0,0,\"bus,\"\"quoted\"\"\",zx10\n",
                "2,1,clk Clock.out,1\n",
                "4,2,clk Clock.out,0\n",
            )
        );
        assert_eq!(
            render_csv(&signals, None),
            concat!(
                "tick,cycle,signal,value\n",
                "0,,clk Clock.out,0\n",
                "0,,\"bus,\"\"quoted\"\"\",zx10\n",
                "2,,clk Clock.out,1\n",
                "4,,clk Clock.out,0\n",
            )
        );
    }

    #[test]
    fn vcd_names_disambiguate_sanitization_collisions() {
        let signals = [
            signal(0, "a b", &[(0, &[Zero])]),
            signal(1, "a_b", &[(0, &[One])]),
            signal(2, "a b", &[(0, &[X])]),
        ];
        assert_eq!(
            unique_vcd_names(&signals),
            vec!["a_b".to_owned(), "a_b_2".to_owned(), "a_b_3".to_owned()]
        );
        assert_eq!(vcd_name("节点 a$\n"), "___a__");
    }

    #[test]
    fn empty_waveforms_are_still_valid_documents() {
        assert_eq!(
            render_vcd(&[]),
            concat!(
                "$date\n  Verilite waveform export\n$end\n",
                "$version\n  Verilite 1.0\n$end\n",
                "$timescale 1ns $end\n",
                "$scope module top $end\n",
                "$upscope $end\n",
                "$enddefinitions $end\n",
                "$dumpvars\n$end\n",
            )
        );
        assert_eq!(render_csv(&[], Some(2)), "tick,cycle,signal,value\n");
        assert_eq!(vcd_identifier(0), "!");
        assert_eq!(vcd_identifier(93), "~");
        assert_eq!(vcd_identifier(94), "!\"");
    }
}
