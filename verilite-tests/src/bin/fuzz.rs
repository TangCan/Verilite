//! Bounded black-box fuzz driver for the public parser and graph editor APIs.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use verilite_core::{
    ClockStimulus, CommandHistory, Edge, EnableStimulus, GraphEditor, GraphId, InstancePath,
    Logic4, LogicVec, NodeId, NodeKind, PortId, PortKind, PrimitiveParams, Project, ResetKind,
    ResetStimulus, ResizeMode, WireId,
};
use verilite_frontend::import;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Parser,
    Graph,
    Both,
}

#[derive(Debug, Clone, Copy)]
struct Config {
    seed: u64,
    seconds: u64,
    iterations: Option<u64>,
    target: Target,
}

impl Config {
    fn parse() -> Result<Option<Self>, String> {
        let mut config = Self {
            seed: 0x4e495246_5a495449,
            seconds: 60,
            iterations: None,
            target: Target::Both,
        };
        let mut args = env::args().skip(1);
        while let Some(arg) = args.next() {
            let mut value = || {
                args.next()
                    .ok_or_else(|| format!("missing value for {arg}"))
            };
            match arg.as_str() {
                "--seed" => config.seed = value()?.parse().map_err(|_| "invalid seed")?,
                "--seconds" => config.seconds = value()?.parse().map_err(|_| "invalid seconds")?,
                "--iterations" => {
                    config.iterations = Some(value()?.parse().map_err(|_| "invalid iterations")?)
                }
                "--target" => {
                    config.target = match value()?.as_str() {
                        "parser" => Target::Parser,
                        "graph" => Target::Graph,
                        "both" => Target::Both,
                        _ => return Err("target must be parser, graph, or both".into()),
                    }
                }
                "--help" | "-h" => {
                    println!(
                        "verilite-fuzz [--seed N] [--seconds N] [--iterations N] \
                         [--target parser|graph|both]"
                    );
                    return Ok(None);
                }
                _ => return Err(format!("unknown argument: {arg}")),
            }
        }
        Ok(Some(config))
    }
}

struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9e3779b97f4a7c15 } else { seed })
    }

    fn next_u64(&mut self) -> u64 {
        let mut value = self.0;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.0 = value;
        value.wrapping_mul(0x2545f4914f6cdd1d)
    }

    fn below(&mut self, limit: usize) -> usize {
        if limit == 0 {
            0
        } else {
            (self.next_u64() % limit as u64) as usize
        }
    }

    fn chance(&mut self, denominator: u64) -> bool {
        denominator != 0 && self.next_u64().is_multiple_of(denominator)
    }
}

const PARSER_SEEDS: &[&str] = &[
    "",
    "module top; endmodule\n",
    "module top(input a, input b, output y); assign y = a & b; endmodule\n",
    "module child(input a, output y); assign y = ~a; endmodule\n",
    "module top; wire [3:0] a; reg [3:0] q; always @(posedge clk) q <= a; endmodule\n",
    "module top(input [7:0] a); wire x = a[3:0] + {4{a[0]}}; endmodule\n",
    "module top; assign y = ; endmodule\n",
    "module 节点(input 数据); assign 输出 = 数据; endmodule\n",
    "module top(input a); always @(posedge clk or negedge rst_n) begin q <= a; end endmodule\n",
];

const PARSER_TOKENS: &[&str] = &[
    "module",
    "endmodule",
    "input",
    "output",
    "wire",
    "reg",
    "assign",
    "always",
    "@",
    "posedge",
    "negedge",
    "begin",
    "end",
    "if",
    "else",
    "case",
    "endcase",
    "for",
    "parameter",
    "localparam",
    "function",
    "endfunction",
    "generate",
    "endgenerate",
    "0",
    "1",
    "x",
    "z",
    "'b0",
    "'hff",
    ";",
    ",",
    ".",
    "(",
    ")",
    "[",
    "]",
    "{",
    "}",
    "+",
    "-",
    "*",
    "&",
    "|",
    "^",
    "~",
    "=",
    "<=",
    "==",
    "!=",
    "?",
    ":",
    "\n",
    " ",
    "\t",
    "\0",
    "节点",
    "数据",
    "\u{fffd}",
];

fn parser_input(rng: &mut Rng) -> Vec<u8> {
    if rng.chance(4) {
        let len = rng.below(1025);
        let mut bytes = Vec::with_capacity(len);
        for _ in 0..len {
            bytes.push(if rng.chance(3) {
                PARSER_TOKENS[rng.below(PARSER_TOKENS.len())].as_bytes()[0]
            } else {
                rng.next_u64() as u8
            });
        }
        return bytes;
    }

    let mut bytes = PARSER_SEEDS[rng.below(PARSER_SEEDS.len())]
        .as_bytes()
        .to_vec();
    for _ in 0..1 + rng.below(8) {
        match rng.below(4) {
            0 => {
                let token = PARSER_TOKENS[rng.below(PARSER_TOKENS.len())].as_bytes();
                let at = rng.below(bytes.len() + 1);
                bytes.splice(at..at, token.iter().copied());
            }
            1 if !bytes.is_empty() => {
                let at = rng.below(bytes.len());
                let len = 1 + rng.below(bytes.len() - at);
                bytes.drain(at..at + len);
            }
            2 if !bytes.is_empty() => {
                let at = rng.below(bytes.len());
                bytes[at] = rng.next_u64() as u8;
            }
            3 if !bytes.is_empty() => {
                let at = rng.below(bytes.len());
                let end = (at + 1 + rng.below(bytes.len() - at)).min(bytes.len());
                let copy = bytes[at..end].to_vec();
                bytes.splice(at..at, copy);
            }
            _ => {}
        }
    }
    bytes.truncate(4096);
    bytes
}

fn run_parser_case(seed: u64, iteration: u64, path: &PathBuf) -> bool {
    let mut rng = Rng::new(seed ^ iteration.wrapping_mul(0x9e3779b97f4a7c15));
    let bytes = parser_input(&mut rng);
    fs::write(path, &bytes).expect("write fuzz input");
    import(path).is_ok()
}

fn project() -> Project {
    let mut project = Project::default();
    project
        .graphs
        .insert(0, verilite_core::CircuitGraph::new(0, "top"));
    project.root = 0;
    project.next_graph_id = 1;
    project
}

fn sorted_keys<T: Ord>(values: impl Iterator<Item = T>) -> Vec<T> {
    let mut values: Vec<_> = values.collect();
    values.sort_unstable();
    values
}

fn graph_id(project: &Project, rng: &mut Rng) -> GraphId {
    if rng.chance(4) {
        rng.below(12) as GraphId
    } else {
        let ids = sorted_keys(project.graphs.keys().copied());
        ids[rng.below(ids.len())]
    }
}

fn node_id(project: &Project, graph: GraphId, rng: &mut Rng) -> NodeId {
    if rng.chance(4) {
        rng.below(64) as NodeId
    } else {
        project
            .graphs
            .get(&graph)
            .map(|g| {
                let ids = sorted_keys(g.nodes.keys().copied());
                if ids.is_empty() {
                    rng.below(64) as NodeId
                } else {
                    ids[rng.below(ids.len())]
                }
            })
            .unwrap_or_else(|| rng.below(64) as NodeId)
    }
}

fn node_name(rng: &mut Rng) -> String {
    match rng.below(9) {
        0 => String::new(),
        1 => "clk".into(),
        2 => "a b".into(),
        3 => "节点".into(),
        4 => "$bad".into(),
        5 => "line\nbreak".into(),
        6 => "module".into(),
        _ => format!("n{}_{}", rng.below(16), rng.below(16)),
    }
}

fn logic(rng: &mut Rng) -> Logic4 {
    match rng.below(4) {
        0 => Logic4::Zero,
        1 => Logic4::One,
        2 => Logic4::X,
        _ => Logic4::Z,
    }
}

fn logic_vec(rng: &mut Rng) -> LogicVec {
    let bits: Vec<_> = (0..rng.below(9)).map(|_| logic(rng)).collect();
    LogicVec::from_slice(&bits)
}

fn params(rng: &mut Rng) -> PrimitiveParams {
    match rng.below(10) {
        0 => PrimitiveParams::None,
        1 => PrimitiveParams::Const(logic_vec(rng)),
        2 => PrimitiveParams::Lut {
            n_inputs: rng.below(9) as u8,
            table: (0..rng.below(257)).map(|_| logic(rng)).collect(),
        },
        3 => PrimitiveParams::Dff {
            edge: if rng.chance(2) {
                Edge::Posedge
            } else {
                Edge::Negedge
            },
            reset: match rng.below(3) {
                0 => ResetKind::None,
                1 => ResetKind::Sync,
                _ => ResetKind::Async,
            },
            enable: rng.chance(2),
            init: logic_vec(rng),
            reset_value: rng.chance(2).then(|| logic_vec(rng)),
        },
        4 => PrimitiveParams::Boundary {
            port_kind: if rng.chance(2) {
                PortKind::Data
            } else {
                PortKind::Clock
            },
        },
        5 => PrimitiveParams::Slice {
            msb: [0, 1, 7, u32::MAX][rng.below(4)],
            lsb: [0, 1, 7, u32::MAX][rng.below(4)],
        },
        6 => PrimitiveParams::Concat {
            widths: (0..rng.below(5))
                .map(|_| [0, 1, 8, u32::MAX][rng.below(4)])
                .collect(),
        },
        7 => PrimitiveParams::Resize {
            target_width: [0, 1, 8, u32::MAX][rng.below(4)],
            mode: if rng.chance(2) {
                ResizeMode::ZeroExtend
            } else {
                ResizeMode::Truncate
            },
        },
        8 => PrimitiveParams::Bram {
            depth: [0, 1, 2, 16, usize::MAX][rng.below(5)],
            width: [0, 1, 8, u32::MAX][rng.below(4)],
        },
        _ => PrimitiveParams::Dsp {
            width: [0, 1, 8, u32::MAX][rng.below(4)],
        },
    }
}

fn node_kind(rng: &mut Rng) -> NodeKind {
    match rng.below(30) {
        0 => NodeKind::Input,
        1 => NodeKind::Output,
        2 => NodeKind::Const,
        3 => NodeKind::Clock,
        4 => NodeKind::Reset,
        5 => NodeKind::Enable,
        6 => NodeKind::Dff,
        7 => NodeKind::Bram,
        8 => NodeKind::Dsp,
        9 => NodeKind::Lut,
        10 => NodeKind::Add,
        11 => NodeKind::Sub,
        12 => NodeKind::And,
        13 => NodeKind::Or,
        14 => NodeKind::Xor,
        15 => NodeKind::Not,
        16 => NodeKind::LogicNot,
        17 => NodeKind::Mux,
        18 => NodeKind::Slice,
        19 => NodeKind::Concat,
        20 => NodeKind::Resize,
        21 => NodeKind::Mul,
        22 => NodeKind::Shl,
        23 => NodeKind::Shr,
        24 => NodeKind::Eq,
        25 => NodeKind::Neq,
        26 => NodeKind::Lt,
        27 => NodeKind::Le,
        28 => NodeKind::Gt,
        _ => NodeKind::Ge,
    }
}

fn matching_params(kind: &NodeKind, rng: &mut Rng) -> PrimitiveParams {
    match kind {
        NodeKind::Const => PrimitiveParams::Const(logic_vec(rng)),
        NodeKind::Input | NodeKind::Output => PrimitiveParams::Boundary {
            port_kind: if rng.chance(2) {
                PortKind::Data
            } else {
                PortKind::Clock
            },
        },
        NodeKind::Dff => params(rng),
        NodeKind::Bram => PrimitiveParams::Bram {
            depth: [0, 1, 2, 16, usize::MAX][rng.below(5)],
            width: [0, 1, 8, u32::MAX][rng.below(4)],
        },
        NodeKind::Dsp => PrimitiveParams::Dsp {
            width: [0, 1, 8, u32::MAX][rng.below(4)],
        },
        NodeKind::Lut => PrimitiveParams::Lut {
            n_inputs: rng.below(9) as u8,
            table: (0..1 << rng.below(9)).map(|_| logic(rng)).collect(),
        },
        NodeKind::Slice => params(rng),
        NodeKind::Concat => params(rng),
        NodeKind::Resize => params(rng),
        _ => PrimitiveParams::None,
    }
}

fn stimulus_path(project: &Project, rng: &mut Rng) -> InstancePath {
    let names = sorted_keys(
        project.graphs[&0]
            .nodes
            .values()
            .map(|node| node.name.clone()),
    );
    if !names.is_empty() && rng.chance(3) {
        InstancePath::root(names[rng.below(names.len())].clone())
    } else {
        InstancePath::root(node_name(rng))
    }
}

fn run_graph_case(seed: u64, iteration: u64) {
    let mut rng = Rng::new(seed ^ iteration.wrapping_mul(0xd6e8feb86659fd93));
    let mut project = project();
    let mut history = CommandHistory::new(32);
    let mut revision = 0;
    let mut diagnostics = Vec::new();

    for step in 0..48 {
        match rng.below(17) {
            0 => {
                let graph = graph_id(&project, &mut rng);
                let can_add = project
                    .graphs
                    .get(&graph)
                    .is_some_and(|g| g.nodes.len() < 32);
                let kind = if can_add {
                    node_kind(&mut rng)
                } else {
                    NodeKind::Not
                };
                let params = matching_params(&kind, &mut rng);
                let name = node_name(&mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.add_node(graph, kind, &name, params);
            }
            1 => {
                let graph = graph_id(&project, &mut rng);
                let node = node_id(&project, graph, &mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.remove_node(graph, node);
            }
            2 => {
                let graph = graph_id(&project, &mut rng);
                let node = node_id(&project, graph, &mut rng);
                let name = node_name(&mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.rename_node(graph, node, &name);
            }
            3 => {
                let graph = graph_id(&project, &mut rng);
                let node = node_id(&project, graph, &mut rng);
                let params = params(&mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.set_params(graph, node, params);
            }
            4 => {
                let graph = graph_id(&project, &mut rng);
                let node = node_id(&project, graph, &mut rng);
                let x = rng.below(10000) as f32 / 10.0;
                let y = rng.below(10000) as f32 / 10.0;
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.move_node(graph, node, [x, y]);
            }
            5 => {
                let graph = graph_id(&project, &mut rng);
                let endpoints = project.graphs.get(&graph).map(|g| {
                    let ports = sorted_keys(g.ports.keys().copied());
                    (0..2)
                        .map(|_| {
                            if ports.is_empty() || rng.chance(4) {
                                (rng.below(64) as NodeId, rng.below(128) as PortId)
                            } else {
                                let port = ports[rng.below(ports.len())];
                                (g.ports[&port].node, port)
                            }
                        })
                        .collect::<Vec<_>>()
                });
                if let Some(endpoints) = endpoints {
                    let mut editor = GraphEditor::new(
                        &mut project,
                        &mut history,
                        &mut revision,
                        &mut diagnostics,
                    );
                    let _ = editor.connect(graph, endpoints[0], endpoints[1]);
                }
            }
            6 => {
                let graph = graph_id(&project, &mut rng);
                let wire = project
                    .graphs
                    .get(&graph)
                    .map(|g| {
                        let ids = sorted_keys(g.wires.keys().copied());
                        if ids.is_empty() || rng.chance(4) {
                            rng.below(96) as WireId
                        } else {
                            ids[rng.below(ids.len())]
                        }
                    })
                    .unwrap_or_else(|| rng.below(96) as WireId);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.disconnect(graph, wire);
            }
            7 => {
                let name = node_name(&mut rng);
                if project.graphs.len() < 8 {
                    let mut editor = GraphEditor::new(
                        &mut project,
                        &mut history,
                        &mut revision,
                        &mut diagnostics,
                    );
                    let _ = editor.create_subgraph(&name);
                }
            }
            8 => {
                let graph = graph_id(&project, &mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.delete_subgraph(graph);
            }
            9 => {
                let parent = graph_id(&project, &mut rng);
                let children = sorted_keys(
                    project
                        .graphs
                        .keys()
                        .copied()
                        .filter(|graph| *graph > parent),
                );
                if !children.is_empty() {
                    let child = children[rng.below(children.len())];
                    let name = node_name(&mut rng);
                    let mut editor = GraphEditor::new(
                        &mut project,
                        &mut history,
                        &mut revision,
                        &mut diagnostics,
                    );
                    let _ = editor.instantiate_submodule(parent, child, &name);
                }
            }
            10 => {
                let parent = graph_id(&project, &mut rng);
                let ids = project.graphs.get(&parent).and_then(|g| {
                    let ids = sorted_keys(g.nodes.keys().copied());
                    if ids.is_empty() {
                        return None;
                    }
                    let mut picked: Vec<_> = (0..1 + rng.below(4.min(ids.len())))
                        .map(|_| ids[rng.below(ids.len())])
                        .collect();
                    picked.sort_unstable();
                    picked.dedup();
                    Some(picked)
                });
                if let Some(ids) = ids {
                    if !ids.is_empty() && project.graphs.len() < 8 {
                        let name = node_name(&mut rng);
                        let mut editor = GraphEditor::new(
                            &mut project,
                            &mut history,
                            &mut revision,
                            &mut diagnostics,
                        );
                        let _ = editor.encapsulate(parent, &ids, &name);
                    }
                }
            }
            11 => {
                let path = stimulus_path(&project, &mut rng);
                let stimulus = ClockStimulus {
                    period_cycles: [0, 1, 2, u64::MAX][rng.below(4)],
                    primary: rng.chance(2),
                    running: rng.chance(2),
                };
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.set_clock(path, stimulus);
            }
            12 => {
                let path = stimulus_path(&project, &mut rng);
                let stimulus = ResetStimulus {
                    active_low: rng.chance(2),
                    value: logic(&mut rng),
                };
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.set_reset(path, stimulus);
            }
            13 => {
                let path = stimulus_path(&project, &mut rng);
                let stimulus = EnableStimulus {
                    value: logic(&mut rng),
                };
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.set_enable(path, stimulus);
            }
            14 => {
                let path = stimulus_path(&project, &mut rng);
                let value = logic_vec(&mut rng);
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.set_input(path, value);
            }
            15 => {
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.undo();
            }
            _ => {
                let mut editor =
                    GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
                let _ = editor.redo();
            }
        }

        if step % 8 == 0 {
            let _ = verilite_core::validate::check_all(&project);
            serde_json::to_vec(&project).expect("serialize fuzzed project");
        }
    }

    for _ in 0..8 {
        let mut editor =
            GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
        let _ = editor.undo();
    }
    for _ in 0..8 {
        let mut editor =
            GraphEditor::new(&mut project, &mut history, &mut revision, &mut diagnostics);
        let _ = editor.redo();
    }
    let _ = verilite_core::validate::check_all(&project);
    serde_json::to_vec(&project).expect("serialize final fuzzed project");
}

fn main() -> Result<(), String> {
    let Some(config) = Config::parse()? else {
        return Ok(());
    };
    if config.seconds == 0 && config.iterations.is_none() {
        return Err("--seconds 0 requires --iterations".into());
    }
    let started = Instant::now();
    let duration = Duration::from_secs(config.seconds);
    let current_path = PathBuf::from("target/fuzz-current.txt");
    fs::create_dir_all("target").expect("create fuzz state directory");
    let path = env::temp_dir().join(format!("verilite-fuzz-{}.v", std::process::id()));
    let mut parser_cases = 0;
    let mut graph_cases = 0;
    let mut iteration = 0;

    loop {
        if config.iterations.is_some_and(|limit| iteration >= limit)
            || (config.seconds != 0 && started.elapsed() >= duration)
        {
            break;
        }
        let target = match config.target {
            Target::Parser => Target::Parser,
            Target::Graph => Target::Graph,
            Target::Both if iteration % 2 == 0 => Target::Parser,
            Target::Both => Target::Graph,
        };
        fs::write(
            &current_path,
            format!(
                "seed={} iteration={iteration} target={target:?}\n",
                config.seed
            ),
        )
        .expect("write current fuzz case");
        match target {
            Target::Parser => {
                run_parser_case(config.seed, iteration, &path);
                parser_cases += 1;
            }
            Target::Graph => {
                run_graph_case(config.seed, iteration);
                graph_cases += 1;
            }
            Target::Both => unreachable!("both is resolved before dispatch"),
        }
        iteration += 1;
    }

    let _ = fs::remove_file(path);
    eprintln!(
        "fuzz complete: seed={} parser_cases={parser_cases} graph_cases={graph_cases} \
         iterations={iteration} elapsed={:.3}s",
        config.seed,
        started.elapsed().as_secs_f32()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prng_is_reproducible() {
        let mut left = Rng::new(42);
        let mut right = Rng::new(42);
        for _ in 0..100 {
            assert_eq!(left.next_u64(), right.next_u64());
        }
    }

    #[test]
    fn parser_mutations_are_bounded() {
        let mut rng = Rng::new(7);
        for _ in 0..100 {
            assert!(parser_input(&mut rng).len() <= 4096);
        }
    }

    #[test]
    fn parser_seed_corpus_imports_without_panicking() {
        let path = env::temp_dir().join(format!("verilite-fuzz-test-{}.v", std::process::id()));
        for source in PARSER_SEEDS {
            fs::write(&path, source).unwrap();
            let _ = import(&path);
        }
        let _ = fs::remove_file(path);
    }

    #[test]
    fn graph_smoke_has_no_panics() {
        for iteration in 0..8 {
            run_graph_case(0x4e495246, iteration);
        }
    }
}
