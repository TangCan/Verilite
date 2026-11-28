//! 属性面板（FR-GUI-04）：LUT / DFF / Const / 边界 PortKind / 运算参数。
//!
//! 草稿用字符串承载输入，`to_params` 只做语法解析；语义非法值交给 core 校验分派
//! （`DffParamsInvalid` / `LutXTableUnsupported` / `WidthMismatch` / `ParamInvalid`）。

use egui::Ui;
use verilite_core::{
    DiagCode, Diagnostic, Edge, GraphId, Logic4, LogicVec, Node, NodeId, NodeKind, PortKind,
    PrimitiveParams, ResetKind, ResizeMode,
};

use crate::bridge::EditorHandle;
use crate::diag::DiagnosticSink;
use crate::ui::palette::kind_label;

/// 位串一律 MSB 在前（Verilog 风格）；`LogicVec.bits[0]` 是 LSB，故需反转。
pub fn parse_bits(s: &str) -> Result<LogicVec, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("位串不能为空".into());
    }
    let mut bits = Vec::with_capacity(t.len());
    for c in t.chars() {
        let b = match c {
            '0' => Logic4::Zero,
            '1' => Logic4::One,
            'x' | 'X' => Logic4::X,
            'z' | 'Z' => Logic4::Z,
            other => return Err(format!("非法位字符 `{other}`，只接受 0/1/x/z")),
        };
        bits.push(b);
    }
    bits.reverse();
    Ok(LogicVec::from_slice(&bits))
}

pub fn format_bits(v: &LogicVec) -> String {
    v.bits
        .iter()
        .rev()
        .map(|b| match b {
            Logic4::Zero => '0',
            Logic4::One => '1',
            Logic4::X => 'x',
            Logic4::Z => 'z',
        })
        .collect()
}

fn parse_u32(s: &str, field: &str) -> Result<u32, String> {
    s.trim()
        .parse::<u32>()
        .map_err(|_| format!("{field} 必须是非负整数"))
}

fn parse_usize(s: &str, field: &str) -> Result<usize, String> {
    s.trim()
        .parse::<usize>()
        .map_err(|_| format!("{field} 必须是非负整数"))
}

fn parse_widths(s: &str) -> Result<Vec<u32>, String> {
    let mut out = Vec::new();
    for part in s.split(',') {
        if part.trim().is_empty() {
            continue;
        }
        out.push(parse_u32(part, "Concat 位宽")?);
    }
    if out.is_empty() {
        return Err("Concat 至少需要一个输入位宽".into());
    }
    Ok(out)
}

/// 按 NodeKind 分化的可编辑字段。
#[derive(Clone, PartialEq)]
pub enum Fields {
    None,
    Const {
        bits: String,
    },
    Lut {
        n_inputs: String,
        table: String,
    },
    Dff {
        edge: Edge,
        reset: ResetKind,
        enable: bool,
        init: String,
        reset_value: String,
    },
    Boundary {
        port_kind: PortKind,
    },
    Slice {
        msb: String,
        lsb: String,
    },
    Concat {
        widths: String,
    },
    Resize {
        target_width: String,
        mode: ResizeMode,
    },
    Bram {
        depth: String,
        width: String,
    },
    Dsp {
        width: String,
    },
}

#[derive(Clone, PartialEq)]
pub struct Draft {
    pub name: String,
    pub fields: Fields,
}

impl Draft {
    pub fn from_node(node: &Node) -> Self {
        let fields = match &node.params {
            PrimitiveParams::None => Fields::None,
            PrimitiveParams::Const(v) => Fields::Const {
                bits: format_bits(v),
            },
            PrimitiveParams::Lut { n_inputs, table } => Fields::Lut {
                n_inputs: n_inputs.to_string(),
                table: table.iter().map(|b| bit_char(*b)).collect(),
            },
            PrimitiveParams::Dff {
                edge,
                reset,
                enable,
                init,
                reset_value,
            } => Fields::Dff {
                edge: *edge,
                reset: *reset,
                enable: *enable,
                init: format_bits(init),
                reset_value: reset_value.as_ref().map(format_bits).unwrap_or_default(),
            },
            PrimitiveParams::Boundary { port_kind } => Fields::Boundary {
                port_kind: *port_kind,
            },
            PrimitiveParams::Slice { msb, lsb } => Fields::Slice {
                msb: msb.to_string(),
                lsb: lsb.to_string(),
            },
            PrimitiveParams::Concat { widths } => Fields::Concat {
                widths: widths
                    .iter()
                    .map(|w| w.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            },
            PrimitiveParams::Resize { target_width, mode } => Fields::Resize {
                target_width: target_width.to_string(),
                mode: *mode,
            },
            PrimitiveParams::Bram { depth, width } => Fields::Bram {
                depth: depth.to_string(),
                width: width.to_string(),
            },
            PrimitiveParams::Dsp { width } => Fields::Dsp {
                width: width.to_string(),
            },
        };
        Self {
            name: node.name.clone(),
            fields,
        }
    }

    pub fn to_params(&self) -> Result<PrimitiveParams, String> {
        match &self.fields {
            Fields::None => Ok(PrimitiveParams::None),
            Fields::Const { bits } => Ok(PrimitiveParams::Const(parse_bits(bits)?)),
            Fields::Lut { n_inputs, table } => {
                let n = parse_u32(n_inputs, "LUT 输入数")?;
                if n == 0 || n > 8 {
                    return Err("LUT 输入数必须在 1..=8".into());
                }
                let n = n as u8;
                let rows: Vec<char> = table.chars().filter(|c| !c.is_whitespace()).collect();
                let expected = 1usize << n;
                if rows.len() != expected {
                    return Err(format!("LUT 真值表需要 {expected} 项，实得 {}", rows.len()));
                }
                let mut t = Vec::with_capacity(expected);
                for c in rows {
                    t.push(char_bit(c)?);
                }
                Ok(PrimitiveParams::Lut {
                    n_inputs: n,
                    table: t,
                })
            }
            Fields::Dff {
                edge,
                reset,
                enable,
                init,
                reset_value,
            } => {
                let init = parse_bits(init)?;
                let rv = if reset_value.trim().is_empty() {
                    None
                } else {
                    Some(parse_bits(reset_value)?)
                };
                Ok(PrimitiveParams::Dff {
                    edge: *edge,
                    reset: *reset,
                    enable: *enable,
                    init,
                    reset_value: rv,
                })
            }
            Fields::Boundary { port_kind } => Ok(PrimitiveParams::Boundary {
                port_kind: *port_kind,
            }),
            Fields::Slice { msb, lsb } => Ok(PrimitiveParams::Slice {
                msb: parse_u32(msb, "Slice msb")?,
                lsb: parse_u32(lsb, "Slice lsb")?,
            }),
            Fields::Concat { widths } => Ok(PrimitiveParams::Concat {
                widths: parse_widths(widths)?.into_iter().collect(),
            }),
            Fields::Resize { target_width, mode } => Ok(PrimitiveParams::Resize {
                target_width: parse_u32(target_width, "Resize 目标位宽")?,
                mode: *mode,
            }),
            Fields::Bram { depth, width } => Ok(PrimitiveParams::Bram {
                depth: parse_usize(depth, "BRAM depth")?,
                width: parse_u32(width, "BRAM width")?,
            }),
            Fields::Dsp { width } => Ok(PrimitiveParams::Dsp {
                width: parse_u32(width, "DSP width")?,
            }),
        }
    }
}

fn bit_char(b: Logic4) -> char {
    match b {
        Logic4::Zero => '0',
        Logic4::One => '1',
        Logic4::X => 'x',
        Logic4::Z => 'z',
    }
}

fn char_bit(c: char) -> Result<Logic4, String> {
    match c {
        '0' => Ok(Logic4::Zero),
        '1' => Ok(Logic4::One),
        'x' | 'X' => Ok(Logic4::X),
        'z' | 'Z' => Ok(Logic4::Z),
        other => Err(format!("非法位字符 `{other}`，只接受 0/1/x/z")),
    }
}

pub struct Properties {
    editing: Option<(GraphId, NodeId)>,
    draft: Option<Draft>,
}

impl Properties {
    pub fn new() -> Self {
        Self {
            editing: None,
            draft: None,
        }
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        editor: &mut EditorHandle,
        sink: &mut DiagnosticSink,
        graph: GraphId,
        selected: Option<NodeId>,
    ) {
        let Some(id) = selected else {
            self.editing = None;
            self.draft = None;
            ui.label("未选中节点");
            return;
        };

        let key = (graph, id);
        if self.editing != Some(key) || self.draft.is_none() {
            let Some(node) = editor
                .project()
                .graphs
                .get(&graph)
                .and_then(|g| g.nodes.get(&id))
            else {
                self.editing = None;
                self.draft = None;
                ui.label("节点已删除");
                return;
            };
            self.draft = Some(Draft::from_node(node));
            self.editing = Some(key);
        }

        let kind = editor
            .project()
            .graphs
            .get(&graph)
            .and_then(|g| g.nodes.get(&id))
            .map(|n| n.kind);
        let Some(kind) = kind else {
            ui.label("节点已删除");
            return;
        };
        ui.label(format!("类型：{}", kind_label(kind)));

        let mut draft = self.draft.take().expect("draft initialized above");
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("名称");
                ui.text_edit_singleline(&mut draft.name);
            });
            edit_fields(ui, &mut draft.fields);

            if ui.button("应用").clicked() {
                apply(editor, sink, graph, id, &draft);
            }
        });
        self.draft = Some(draft);
    }
}

impl Default for Properties {
    fn default() -> Self {
        Self::new()
    }
}

/// 提交草稿：改名 + 改参数。语法错误就地转 `ParamInvalid`，语义错误由 core 分派。
pub fn apply(
    editor: &mut EditorHandle,
    sink: &mut DiagnosticSink,
    graph: GraphId,
    id: NodeId,
    draft: &Draft,
) {
    let params = match draft.to_params() {
        Ok(p) => p,
        Err(msg) => {
            sink.push(Diagnostic::error(DiagCode::ParamInvalid, msg));
            return;
        }
    };
    let _ = editor.editor().rename_node(graph, id, &draft.name);
    let _ = editor.editor().set_params(graph, id, params);
    sink.push_many(editor.take_diagnostics());
}

fn edit_fields(ui: &mut Ui, fields: &mut Fields) {
    match fields {
        Fields::None => {
            ui.label("该类型无可编辑参数");
        }
        Fields::Const { bits } => {
            ui.horizontal(|ui| {
                ui.label("值（MSB 在前）");
                ui.text_edit_singleline(bits);
            });
        }
        Fields::Lut { n_inputs, table } => {
            ui.horizontal(|ui| {
                ui.label("输入数");
                ui.text_edit_singleline(n_inputs);
            });
            ui.horizontal(|ui| {
                ui.label("真值表（行 0 起）");
                ui.text_edit_singleline(table);
            });
        }
        Fields::Dff {
            edge,
            reset,
            enable,
            init,
            reset_value,
        } => {
            egui::ComboBox::from_id_salt("dff-edge")
                .selected_text(format!("{edge:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(edge, Edge::Posedge, "Posedge");
                    ui.selectable_value(edge, Edge::Negedge, "Negedge");
                });
            egui::ComboBox::from_id_salt("dff-reset")
                .selected_text(format!("{reset:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(reset, ResetKind::None, "None");
                    ui.selectable_value(reset, ResetKind::Sync, "Sync");
                    ui.selectable_value(reset, ResetKind::Async, "Async");
                });
            ui.checkbox(enable, "使能");
            ui.horizontal(|ui| {
                ui.label("init");
                ui.text_edit_singleline(init);
            });
            ui.horizontal(|ui| {
                ui.label("reset_value（空=None）");
                ui.text_edit_singleline(reset_value);
            });
        }
        Fields::Boundary { port_kind } => {
            egui::ComboBox::from_id_salt("boundary-kind")
                .selected_text(format!("{port_kind:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(port_kind, PortKind::Data, "Data");
                    ui.selectable_value(port_kind, PortKind::Clock, "Clock");
                    ui.selectable_value(port_kind, PortKind::Reset, "Reset");
                    ui.selectable_value(port_kind, PortKind::Enable, "Enable");
                });
        }
        Fields::Slice { msb, lsb } => {
            ui.horizontal(|ui| {
                ui.label("msb");
                ui.text_edit_singleline(msb);
            });
            ui.horizontal(|ui| {
                ui.label("lsb");
                ui.text_edit_singleline(lsb);
            });
        }
        Fields::Concat { widths } => {
            ui.horizontal(|ui| {
                ui.label("各路位宽（逗号分隔）");
                ui.text_edit_singleline(widths);
            });
        }
        Fields::Resize { target_width, mode } => {
            ui.horizontal(|ui| {
                ui.label("目标位宽");
                ui.text_edit_singleline(target_width);
            });
            egui::ComboBox::from_id_salt("resize-mode")
                .selected_text(format!("{mode:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(mode, ResizeMode::ZeroExtend, "ZeroExtend");
                    ui.selectable_value(mode, ResizeMode::SignExtend, "SignExtend");
                    ui.selectable_value(mode, ResizeMode::Truncate, "Truncate");
                });
        }
        Fields::Bram { depth, width } => {
            ui.horizontal(|ui| {
                ui.label("depth");
                ui.text_edit_singleline(depth);
            });
            ui.horizontal(|ui| {
                ui.label("width");
                ui.text_edit_singleline(width);
            });
        }
        Fields::Dsp { width } => {
            ui.horizontal(|ui| {
                ui.label("width");
                ui.text_edit_singleline(width);
            });
        }
    }
}

/// 节点体内的参数摘要（近景 LOD 内容由 T0-12 分档）。
pub fn summary(kind: NodeKind, params: &PrimitiveParams) -> String {
    match params {
        PrimitiveParams::Const(v) => format!("= {}'b{}", v.width, format_bits(v)),
        PrimitiveParams::Lut { n_inputs, table } => {
            let rows: String = table.iter().map(|b| bit_char(*b)).collect();
            format!("LUT{n_inputs} [{rows}]")
        }
        PrimitiveParams::Dff {
            edge,
            reset,
            enable,
            init,
            ..
        } => {
            let e = if *enable { " en" } else { "" };
            format!("{edge:?} {reset:?}{e} init={}", format_bits(init))
        }
        PrimitiveParams::Boundary { port_kind } => format!("{port_kind:?}"),
        PrimitiveParams::Slice { msb, lsb } => format!("[{msb}:{lsb}]"),
        PrimitiveParams::Concat { widths } => {
            format!(
                "{{{}}}",
                widths
                    .iter()
                    .map(|w| w.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
        PrimitiveParams::Resize { target_width, mode } => format!("→{target_width} {mode:?}"),
        PrimitiveParams::Bram { depth, width } => format!("{depth}x{width}"),
        PrimitiveParams::Dsp { width } => format!("w{width}"),
        PrimitiveParams::None => match kind {
            NodeKind::Submodule(r) => format!("graph {}", r.graph),
            _ => String::new(),
        },
    }
}
