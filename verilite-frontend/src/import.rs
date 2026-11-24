//! Verilog 导入入口（设计 §5.2 / §6.4）：读文件 → `parse` → `elaborate` → `check_all` → 自动布局。
//!
//! 成功与失败两侧都携带诊断，由调用方（app）汇入 `DiagnosticSink`——frontend 不访问 Sink。
//! 含 `Severity::Error` 即整次拒收，不改动调用方的当前 `Project`（需求 FR-VF-01）。
//! 布局只给成功产物写位置（需求 FR-CG-08）：它是呈现层数据，不参与仿真语义（设计 §6.2.1）。

use std::path::Path;

use verilite_core::{auto_layout, validate, Diagnostic, LoadedProject, Severity};

use crate::elaborate::elaborate;
use crate::parse::parse;
use crate::span::Source;

/// 导入失败的四类来源。`Io` 不自带诊断，由 app 按设计 §9.3「app 转换」条转成一条 `Diagnostic`；
/// 其余三类自带 `parse` / `elaborate` / `check_all` 的原始诊断，app 直接汇入、不重复转换。
#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error("read failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("parse failed")]
    Parse(Vec<Diagnostic>),
    #[error("elaborate failed")]
    Elaborate(Vec<Diagnostic>),
    #[error("validation failed")]
    Validate(Vec<Diagnostic>),
}

/// 读一份 `.v` 并展开为工程。诊断里的文件名取路径末段，与夹具判据的 `Source` 命名一致。
pub fn import(path: &Path) -> Result<LoadedProject, ImportError> {
    let text = std::fs::read_to_string(path)?;
    let name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let source = Source::new(name, text);
    let ast = parse(&source).map_err(ImportError::Parse)?;
    if let Some(diagnostic) = crate::elaborate::async_reset_diagnostic(&ast, &source) {
        return Err(ImportError::Validate(vec![diagnostic]));
    }
    let mut project = elaborate(&ast, &source).map_err(ImportError::Elaborate)?;
    let diagnostics = validate::check_all(&project);
    if diagnostics.iter().any(|d| d.severity == Severity::Error) {
        return Err(ImportError::Validate(diagnostics));
    }
    for graph in project.graphs.values_mut() {
        let slots = auto_layout(graph);
        graph.layout.positions.extend(slots);
    }
    Ok(LoadedProject {
        project,
        diagnostics,
    })
}
