//! UTF-8 激励向量：相对 tick 的 Input 写入序列（设计 §7.12）。

use std::collections::HashSet;
use std::fmt;

use crate::graph::{Direction, NodeKind};
use crate::logic::{Logic4, LogicVec};
use crate::naming::is_legal_identifier;
use crate::project::Project;
use crate::stimulus::InstancePath;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StimulusEvent {
    pub tick: u64,
    pub path: InstancePath,
    pub value: LogicVec,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StimulusVector {
    pub events: Vec<StimulusEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VectorError {
    pub line: usize,
    pub column: usize,
    pub message: String,
}

impl fmt::Display for VectorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: {}",
            self.line, self.column, self.message
        )
    }
}

impl std::error::Error for VectorError {}

impl StimulusVector {
    pub fn parse(text: &str) -> Result<Self, VectorError> {
        let mut events = Vec::new();
        let mut keys = HashSet::new();
        for (index, raw) in text.lines().enumerate() {
            let line = index + 1;
            let content = raw.split('#').next().unwrap_or(raw).trim();
            if content.is_empty() {
                continue;
            }
            let fields = fields(content);
            if fields.len() != 3 {
                let column = fields.get(3).map_or(content.len() + 1, |(_, at)| *at);
                return Err(error(line, column, "应为三字段：@tick [path] bits"));
            }
            let tick = parse_tick(fields[0].0, fields[0].1)
                .map_err(|message| error(line, fields[0].1, message))?;
            let path =
                parse_path(fields[1].0).map_err(|message| error(line, fields[1].1, message))?;
            let value =
                parse_value(fields[2].0).map_err(|message| error(line, fields[2].1, message))?;
            if !keys.insert((tick, path.clone())) {
                return Err(error(
                    line,
                    fields[1].1,
                    format!("tick {tick} 上路径 {path} 重复写入"),
                ));
            }
            events.push(StimulusEvent {
                tick,
                path,
                value,
                line,
            });
        }
        if events.is_empty() {
            return Err(error(1, 1, "向量文件没有激励记录"));
        }
        events.sort_by_key(|event| event.tick);
        Ok(Self { events })
    }

    /// 整份校验通过后才允许加载；只接受当前工程中可解析的 Input，位宽必须精确匹配。
    pub fn validate(&self, project: &Project) -> Result<(), VectorError> {
        for event in &self.events {
            let Some((graph, node)) = project.resolve_path(&event.path) else {
                return Err(error(
                    event.line,
                    1,
                    format!("路径 {} 不存在或中间段不是 Submodule", event.path),
                ));
            };
            let Some(graph) = project.graphs.get(&graph) else {
                return Err(error(
                    event.line,
                    1,
                    format!("路径 {} 所在图不存在", event.path),
                ));
            };
            let Some(node) = graph.nodes.get(&node) else {
                return Err(error(
                    event.line,
                    1,
                    format!("路径 {} 的节点不存在", event.path),
                ));
            };
            if node.kind != NodeKind::Input {
                return Err(error(
                    event.line,
                    1,
                    format!("路径 {} 不是 Input，而是 {:?}", event.path, node.kind),
                ));
            }
            let width = node.ports.iter().find_map(|port| {
                let port = graph.ports.get(port)?;
                (port.direction == Direction::Out).then_some(port.width)
            });
            let Some(width) = width else {
                return Err(error(
                    event.line,
                    1,
                    format!("Input {} 没有输出端口", event.path),
                ));
            };
            if event.value.bits.len() != width as usize {
                return Err(error(
                    event.line,
                    1,
                    format!(
                        "路径 {} 位宽不匹配：需要 {width} 位，文件给出 {} 位",
                        event.path,
                        event.value.bits.len()
                    ),
                ));
            }
        }
        Ok(())
    }
}

fn fields(content: &str) -> Vec<(&str, usize)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for token in content.split_whitespace() {
        let at = content[offset..]
            .find(token)
            .map_or(offset, |delta| offset + delta);
        out.push((token, at + 1));
        offset = at + token.len();
    }
    out
}

fn parse_tick(token: &str, column: usize) -> Result<u64, String> {
    let Some(digits) = token.strip_prefix('@') else {
        return Err("tick 必须以 @ 开头".into());
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!("非法相对 tick `{token}`"));
    }
    digits
        .parse()
        .map_err(|_| format!("相对 tick `{token}` 超出 u64 范围（column {column}）"))
}

fn parse_path(token: &str) -> Result<InstancePath, String> {
    let Some(inner) = token
        .strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
    else {
        return Err(format!("路径必须写成 [outer/inner/input]，得到 `{token}`"));
    };
    if inner.is_empty() {
        return Err("路径不能为空".into());
    }
    let parts: Vec<String> = inner.split('/').map(str::to_owned).collect();
    if parts.iter().any(|part| !is_legal_identifier(part)) {
        return Err(format!("路径 `{token}` 含空段或非法标识符"));
    }
    Ok(InstancePath(parts))
}

fn parse_value(token: &str) -> Result<LogicVec, String> {
    if token.is_empty() {
        return Err("位串不能为空".into());
    }
    let mut bits = Vec::with_capacity(token.len());
    for ch in token.chars() {
        let bit = match ch {
            '0' => Logic4::Zero,
            '1' => Logic4::One,
            'x' | 'X' => Logic4::X,
            'z' | 'Z' => Logic4::Z,
            other => return Err(format!("非法位字符 `{other}`，只接受 0/1/x/z")),
        };
        bits.push(bit);
    }
    bits.reverse();
    Ok(LogicVec::from_slice(&bits))
}

fn error(line: usize, column: usize, message: impl Into<String>) -> VectorError {
    VectorError {
        line,
        column,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    use crate::graph::{CircuitGraph, Node, Port, PortKind, PrimitiveParams, SubmoduleRef};
    use crate::logic::Logic4;
    use smallvec::SmallVec;

    fn project() -> Project {
        let mut p = Project::default();
        let mut root = CircuitGraph::new(0, "top");
        add_input(&mut root, 0, "d", 2);
        root.rebuild_name_index();
        let mut child = CircuitGraph::new(1, "child");
        add_input(&mut child, 0, "d", 1);
        child.nodes.insert(
            1,
            Node {
                kind: NodeKind::Output,
                name: "q".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            },
        );
        child.rebuild_name_index();
        root.nodes.insert(
            1,
            Node {
                kind: NodeKind::Submodule(SubmoduleRef { graph: 1 }),
                name: "u".into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::None,
            },
        );
        root.rebuild_name_index();
        p.graphs = HashMap::from([(0, root), (1, child)]);
        p.root = 0;
        p.next_graph_id = 2;
        p
    }

    fn add_input(graph: &mut CircuitGraph, id: u64, name: &str, width: u32) {
        graph.nodes.insert(
            id,
            Node {
                kind: NodeKind::Input,
                name: name.into(),
                ports: SmallVec::new(),
                params: PrimitiveParams::Boundary {
                    port_kind: PortKind::Data,
                },
            },
        );
        graph.ports.insert(
            id,
            Port {
                node: id,
                name: "Input.out".into(),
                direction: Direction::Out,
                width,
                kind: PortKind::Data,
            },
        );
        graph.nodes.get_mut(&id).unwrap().ports.push(id);
        graph.next_node_id = id + 1;
        graph.next_port_id = id + 1;
    }

    #[test]
    fn parses_comments_bits_and_stable_tick_order() {
        let vector =
            StimulusVector::parse("# header\n@5 [d] 10\n\n@0 [u/d] X # inline\n@5 [u/d] z\n")
                .unwrap();
        assert_eq!(
            vector
                .events
                .iter()
                .map(|event| event.tick)
                .collect::<Vec<_>>(),
            [0, 5, 5]
        );
        assert_eq!(vector.events[0].value.bits.as_slice(), [Logic4::X]);
        assert_eq!(vector.events[1].path.to_string(), "[d]");
        assert_eq!(
            vector.events[1].value.bits.as_slice(),
            [Logic4::Zero, Logic4::One]
        );
        assert_eq!(vector.events[2].line, 5);
    }

    #[test]
    fn rejects_malformed_records_with_source_positions() {
        for (text, line, column) in [
            ("1 [d] 0", 1, 1),
            ("@ [d] 0", 1, 1),
            ("@18446744073709551616 [d] 0", 1, 1),
            ("@0 d 0", 1, 4),
            ("@0 [] 0", 1, 4),
            ("@0 [u//d] 0", 1, 4),
            ("@0 [9d] 0", 1, 4),
            ("@0 [d] 02", 1, 8),
            ("@0 [d] 0 extra", 1, 10),
            ("# empty", 1, 1),
        ] {
            let err = StimulusVector::parse(text).unwrap_err();
            assert_eq!((err.line, err.column), (line, column), "{text}: {err}");
        }
    }

    #[test]
    fn validates_paths_kinds_and_exact_widths() {
        let p = project();
        let good = StimulusVector::parse("@0 [d] 10\n@1 [u/d] 1\n").unwrap();
        good.validate(&p).unwrap();

        for text in [
            "@0 [missing] 1",
            "@0 [u/missing] 1",
            "@0 [u] 1",
            "@0 [q] 1",
            "@0 [d] 1",
            "@0 [u/d] 01",
        ] {
            let vector = StimulusVector::parse(text).unwrap();
            let err = vector.validate(&p).unwrap_err();
            assert_eq!(err.line, 1, "{text}");
        }
    }

    #[test]
    fn duplicate_writes_are_rejected_but_retriggering_is_allowed() {
        let err = StimulusVector::parse("@0 [d] 0\n@0 [d] 1").unwrap_err();
        assert!(err.message.contains("重复写入"));
        StimulusVector::parse("@0 [d] 00\n@1 [d] 01")
            .unwrap()
            .validate(&project())
            .unwrap();
    }
}
