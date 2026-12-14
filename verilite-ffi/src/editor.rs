//! Editor session state — mirrors `verilite_app::bridge::EditorHandle` without GUI deps.

use verilite_core::{
    lower_to_flat, CommandHistory, Diagnostic, FlatNetlist, GraphEditor, GraphId, LowerError,
    Project,
};
use verilite_sim::RebuildError;

const HISTORY_DEPTH: usize = 100;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApplyError {
    #[error(transparent)]
    Lower(#[from] LowerError),
    #[error(transparent)]
    Rebuild(#[from] RebuildError),
}

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    revision: u64,
    applied_revision: u64,
    applied_snapshot: Project,
    diagnostics: Vec<Diagnostic>,
}

impl EditorHandle {
    pub fn new(project: Project) -> Self {
        Self {
            applied_snapshot: project.clone(),
            project,
            history: CommandHistory::new(HISTORY_DEPTH),
            revision: 0,
            applied_revision: 0,
            diagnostics: Vec::new(),
        }
    }

    pub fn empty_root(name: &str) -> Self {
        let mut project = Project::default();
        project
            .graphs
            .insert(0, verilite_core::CircuitGraph::new(0, name));
        project.next_graph_id = 1;
        Self::new(project)
    }

    pub fn editor(&mut self) -> GraphEditor<'_> {
        GraphEditor::new(
            &mut self.project,
            &mut self.history,
            &mut self.revision,
            &mut self.diagnostics,
        )
    }

    pub fn project(&self) -> &Project {
        &self.project
    }

    pub fn is_pending(&self) -> bool {
        self.revision != self.applied_revision
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn applied_revision(&self) -> u64 {
        self.applied_revision
    }

    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError> {
        Ok(lower_to_flat(&self.project, self.project.root)?)
    }

    pub fn mark_applied(&mut self) {
        self.applied_snapshot = self.project.clone();
        self.applied_revision = self.revision;
    }

    pub fn discard(&mut self) {
        let snapshot = self.applied_snapshot.clone();
        self.project = snapshot;
        self.history.clear();
        self.revision = self.applied_revision;
        self.diagnostics.clear();
    }

    pub fn open_project(&mut self, project: Project) {
        self.revision = 0;
        self.applied_revision = 0;
        self.diagnostics.clear();
        self.history = CommandHistory::new(HISTORY_DEPTH);
        self.applied_snapshot = project.clone();
        self.project = project;
    }

    pub fn root_graph(&self) -> GraphId {
        self.project.root
    }
}
