//! T0-14 验收：`StimulusConfig` 面板（FR-GUI-22、需求 §4.6.1 / §4.6.9、设计 §7.7、§10.1）。
//!
//! 无头 GUI：事件注入真实的 `Context::run_ui`，断言只看画出来的文本与内核模型。
//! 激励与属性按页签共用右栏，故夹具有 `open_inspector` 这一步。
//! 面板逐行布局、每行控件文本重复（`写入`/`toggle`/`0`…），故一律先按实例路径标签
//! 定 y，再取标签下一行的控件落点（`row_at` / `in_row`）。

mod common;

use common::*;
use verilite_app::ui::inspector::Inspector;
use verilite_app::ui::properties::format_bits;
use verilite_app::ui::stimulus::{self, Group};
use verilite_app::{load_project, DiagnosticSink};
use verilite_core::{
    DiagCode, Direction, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortId,
    PortKind, PrimitiveParams, Project,
};

fn boundary(kind: PortKind) -> PrimitiveParams {
    PrimitiveParams::Boundary { port_kind: kind }
}

/// `[u1/d]` → InstancePath(["u1","d"])：测试里写路径比拆数组省事。
fn path_parts(row: &str) -> InstancePath {
    let inner = row.trim_start_matches('[').trim_end_matches(']');
    InstancePath(inner.split('/').map(str::to_owned).collect())
}

/// root：`clk`/`rst`/`en` 三个源 + 数据输入 `d`。子图 `sub`：Clock 边界 `clk`、
/// 数据边界 `d`、输出 `q`。`u1` 的 clk 边界接了 root 时钟，`u2` 的没接——
/// 只有 `u2` 的两行该被标注「该实例时序逻辑不推进」。
fn fixture() -> Gui {
    let mut g = Gui::new(project());
    let mut e = g.editor.editor();
    let clk = e
        .add_node(0, NodeKind::Clock, "clk", PrimitiveParams::None)
        .unwrap();
    e.add_node(0, NodeKind::Reset, "rst", PrimitiveParams::None)
        .unwrap();
    e.add_node(0, NodeKind::Enable, "en", PrimitiveParams::None)
        .unwrap();
    e.add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();
    let sub = e.create_subgraph("sub").unwrap();
    e.add_node(sub, NodeKind::Input, "clk", boundary(PortKind::Clock))
        .unwrap();
    e.add_node(sub, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();
    e.add_node(sub, NodeKind::Output, "q", boundary(PortKind::Data))
        .unwrap();
    let u1 = e.instantiate_submodule(0, sub, "u1").unwrap();
    e.instantiate_submodule(0, sub, "u2").unwrap();

    let clk_out = port_of(g.editor.project(), 0, clk, Direction::Out, "Clock.out");
    let u1_clk = port_of(g.editor.project(), 0, u1, Direction::In, "clk");
    g.editor
        .editor()
        .connect(0, (clk, clk_out), (u1, u1_clk))
        .unwrap();
    g.open_inspector(Inspector::Stimulus);
    g
}

fn port_of(p: &Project, graph: GraphId, node: NodeId, dir: Direction, name: &str) -> PortId {
    let g = &p.graphs[&graph];
    *g.nodes[&node]
        .ports
        .iter()
        .find(|pid| {
            let port = &g.ports[*pid];
            port.direction == dir && port.name == name
        })
        .unwrap_or_else(|| panic!("{graph}/{node} 上没有 {dir:?} 端口 {name:?}"))
}

fn node_by_name(g: &Gui, graph: GraphId, name: &str) -> NodeId {
    *g.editor.project().graphs[&graph]
        .nodes
        .iter()
        .find(|(_, n)| n.name == name)
        .unwrap()
        .0
}

fn listed(g: &Gui, group: Group) -> Vec<String> {
    let mut v: Vec<String> = stimulus::rows(g.editor.project())
        .iter()
        .filter(|r| r.group == group)
        .map(|r| r.path.to_string())
        .collect();
    v.sort();
    v
}

fn idle(g: &Gui) -> Vec<String> {
    let mut v: Vec<String> = stimulus::rows(g.editor.project())
        .iter()
        .filter(|r| r.clock_idle)
        .map(|r| r.path.to_string())
        .collect();
    v.sort();
    v
}

fn input(g: &Gui, row: &str) -> Option<String> {
    g.editor
        .project()
        .stimulus
        .inputs
        .get(&path_parts(row))
        .map(format_bits)
}

/// 控件画在路径标签的下一行：只取正下方一行的落点，不能越到下一行去。
fn in_row(p: Pos2, q: Pos2) -> bool {
    (q.y - p.y) > -2.0 && (q.y - p.y) < 26.0
}

/// 某一行内控件文本的落点：先按路径标签定 y，再取标签下一行的匹配。
fn row_at(out: &egui::FullOutput, row: &str, widget: &str) -> Pos2 {
    let p = find_text(out, row);
    find_all(out, widget)
        .into_iter()
        .find(|q| in_row(p, *q))
        .unwrap_or_else(|| panic!("{row} 行内没有 {widget:?} 控件（行 y={}）", p.y))
        + egui::vec2(4.0, 4.0)
}

fn tap_row(g: &mut Gui, out: &egui::FullOutput, row: &str, widget: &str) -> egui::FullOutput {
    g.click(row_at(out, row, widget));
    g.settle()
}

/// 向某行的位串字段灌内容：点字段 → 全选 → 逐字符键入。
fn type_into_row(g: &mut Gui, out: &egui::FullOutput, row: &str, text: &str) {
    g.click(row_at(out, row, "x"));
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in text.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
}

#[test]
fn rows_are_keyed_by_instance_path_and_split_root_from_submodule_inputs() {
    let g = fixture();
    assert_eq!(listed(&g, Group::Clock), ["[clk]"]);
    assert_eq!(listed(&g, Group::Reset), ["[rst]"]);
    assert_eq!(listed(&g, Group::Enable), ["[en]"]);
    assert_eq!(listed(&g, Group::RootInput), ["[d]"]);
    // 同一子图两次实例化 → 每份路径各一行，激励互不共用。
    assert_eq!(
        listed(&g, Group::SubInput),
        ["[u1/clk]", "[u1/d]", "[u2/clk]", "[u2/d]"]
    );
}

#[test]
fn only_the_instance_with_an_unconnected_clock_boundary_is_idle() {
    let g = fixture();
    assert_eq!(idle(&g), ["[u2/clk]", "[u2/d]"]);
}

#[test]
fn the_two_inspector_tabs_share_one_right_column() {
    let mut g = fixture();
    let out = g.settle();
    assert!(has_text(&out, "时钟源"));
    assert!(
        !has_text(&out, "未选中节点"),
        "激励页签下不该同时画出属性面板"
    );

    g.open_inspector(Inspector::Properties);
    let out = g.settle();
    assert!(has_text(&out, "未选中节点"), "切页签后属性面板要接上");
    assert!(!has_text(&out, "时钟源"), "属性页签下不该同时画出激励面板");
}

#[test]
fn wiring_the_second_instance_clock_boundary_clears_its_idle_mark() {
    let mut g = fixture();
    let clk = node_by_name(&g, 0, "clk");
    let u2 = node_by_name(&g, 0, "u2");
    let clk_out = port_of(g.editor.project(), 0, clk, Direction::Out, "Clock.out");
    let u2_clk = port_of(g.editor.project(), 0, u2, Direction::In, "clk");
    g.editor
        .editor()
        .connect(0, (clk, clk_out), (u2, u2_clk))
        .unwrap();
    assert!(idle(&g).is_empty());
}

#[test]
fn the_walk_terminates_on_a_cyclic_hierarchy() {
    let mut g = fixture();
    let sub = g
        .editor
        .project()
        .graphs
        .values()
        .find(|x| x.name == "sub")
        .unwrap()
        .id;
    // core 到阶段 1a 降级期才判环（`LowerError::CycleDetected`），面板遍历得先自保。
    g.editor
        .editor()
        .instantiate_submodule(sub, sub, "loop")
        .unwrap();
    let rows = stimulus::rows(g.editor.project());
    assert_eq!(
        rows.iter()
            .filter(|r| r.path.to_string().contains("loop"))
            .count(),
        0
    );
    assert!(rows.iter().any(|r| r.path.to_string() == "[u1/d]"));
}

#[test]
fn a_subgraph_that_is_never_instantiated_has_no_rows() {
    let mut g = fixture();
    let orphan = g.editor.editor().create_subgraph("orphan").unwrap();
    g.editor
        .editor()
        .add_node(orphan, NodeKind::Input, "loose", boundary(PortKind::Data))
        .unwrap();
    assert!(!stimulus::rows(g.editor.project())
        .iter()
        .any(|r| r.path.to_string().contains("loose")));
}

#[test]
fn the_panel_paints_five_groups_with_their_paths_and_the_idle_note() {
    let mut g = fixture();
    let out = g.settle();
    for heading in ["时钟源", "复位源", "使能源", "root 输入", "子图边界输入"] {
        assert!(has_text(&out, heading), "缺分组标题 {heading:?}");
    }
    for row in ["[clk]", "[rst]", "[en]", "[d]", "[u1/d]", "[u2/clk]"] {
        assert!(has_text(&out, row), "缺路径 {row:?}");
    }
    // 标注落在饿着的那个实例的两行上，接了时钟的实例一行都不该有。
    assert_eq!(find_all(&out, "该实例时序逻辑不推进").len(), 2);
}

#[test]
fn a_root_input_notes_its_effect_time_from_the_clock_that_exists() {
    let mut g = fixture();
    let out = g.settle();
    assert!(
        has_text(&out, "下一主时钟上升沿生效"),
        "root 有 primary 时钟，应走下一沿"
    );

    let mut bare = Gui::new(project());
    bare.editor
        .editor()
        .add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();
    bare.open_inspector(Inspector::Stimulus);
    let out = bare.settle();
    assert!(
        has_text(&out, "立即生效（图内无主时钟）"),
        "无时钟图应走立即收敛"
    );
}

#[test]
fn toggling_one_instance_leaves_the_other_instance_value_untouched() {
    let mut g = fixture();
    let out = g.settle();
    let out = tap_row(&mut g, &out, "[u1/d]", "toggle");
    assert_eq!(input(&g, "[u1/d]").as_deref(), Some("1"));
    assert_eq!(input(&g, "[u2/d]"), None, "没点过的那一份不能被带着写");

    let out = tap_row(&mut g, &out, "[u2/d]", "toggle");
    assert_eq!(input(&g, "[u2/d]").as_deref(), Some("1"));

    tap_row(&mut g, &out, "[u1/d]", "toggle");
    assert_eq!(input(&g, "[u1/d]").as_deref(), Some("0"), "再按一次取反");
    assert_eq!(input(&g, "[u2/d]").as_deref(), Some("1"));
}

#[test]
fn typing_a_vector_into_an_input_row_writes_the_pending_value() {
    let mut g = fixture();
    let out = g.settle();
    type_into_row(&mut g, &out, "[d]", "101");
    let out = g.settle();
    assert_eq!(input(&g, "[d]"), None, "未提交前只停在草稿");
    tap_row(&mut g, &out, "[d]", "写入");
    assert_eq!(input(&g, "[d]").as_deref(), Some("101"));
}

#[test]
fn a_malformed_vector_is_refused_and_the_draft_stays_editable() {
    let mut g = fixture();
    let out = g.settle();
    type_into_row(&mut g, &out, "[d]", "1x2");
    let out = tap_row(&mut g, &out, "[d]", "写入");
    assert_eq!(input(&g, "[d]"), None, "非法位串不能落进内核");
    assert_eq!(g.codes(), vec![DiagCode::ParamInvalid]);
    let row = find_text(&out, "[d]");
    assert!(
        find_all(&out, "1x2").iter().any(|q| in_row(row, *q)),
        "报错后要留着用户的草稿"
    );
}

#[test]
fn clock_fields_are_editable_and_a_second_primary_is_refused() {
    let mut g = fixture();
    let out = g.settle();
    // 无条目时 [clk] 按声明顺序显示为 primary；点「运行」把整条激励落盘。
    tap_row(&mut g, &out, "[clk]", "运行");
    let cur = g.editor.project().stimulus.clock[&path_parts("[clk]")].clone();
    assert_eq!(
        (cur.primary, cur.running),
        (true, false),
        "primary 保持显示值，运行被关掉"
    );
    let before = g.editor.revision();

    g.editor
        .editor()
        .add_node(0, NodeKind::Clock, "k2", PrimitiveParams::None)
        .unwrap();
    let out = g.settle();
    tap_row(&mut g, &out, "[k2]", "primary");
    assert_eq!(
        g.editor.project().stimulus.clock.get(&path_parts("[k2]")),
        None
    );
    assert_eq!(
        g.editor.revision(),
        before + 1,
        "被拒的编辑不入栈、不涨版本"
    );
    assert!(
        g.codes().contains(&DiagCode::PrimaryClockConflict),
        "第二个 primary 必须被 core 拒绝"
    );
    assert!(g.editor.project().stimulus.clock[&path_parts("[clk]")].primary);
}

#[test]
fn dragging_the_period_field_writes_one_history_entry() {
    let mut g = fixture();
    let out = g.settle();
    let at = row_at(&out, "[clk]", "1");
    let before = g.editor.revision();
    g.drag(at, at + egui::vec2(24.0, 0.0));
    let period = g
        .editor
        .project()
        .stimulus
        .clock
        .get(&path_parts("[clk]"))
        .map(|c| c.period_cycles);
    assert!(
        period.is_some_and(|p| p > 1),
        "周期字段拖拽后要写回，实得 {period:?}"
    );
    assert_eq!(
        g.editor.revision(),
        before + 1,
        "一次拖拽只能落一条撤销记录"
    );
}

#[test]
fn reset_and_enable_values_are_editable() {
    let mut g = fixture();
    let out = g.settle();
    let out = tap_row(&mut g, &out, "[rst]", "1");
    let r = &g.editor.project().stimulus.reset[&path_parts("[rst]")];
    assert_eq!((r.active_low, r.value), (false, Logic4::One));

    let out = tap_row(&mut g, &out, "[rst]", "低有效");
    let r = &g.editor.project().stimulus.reset[&path_parts("[rst]")];
    assert_eq!(
        (r.active_low, r.value),
        (true, Logic4::One),
        "改极性不该顺手改值"
    );

    tap_row(&mut g, &out, "[en]", "0");
    assert_eq!(
        g.editor.project().stimulus.enable[&path_parts("[en]")].value,
        Logic4::Zero
    );
}

#[test]
fn undo_rolls_a_stimulus_write_back_to_no_entry() {
    let mut g = fixture();
    let out = g.settle();
    tap_row(&mut g, &out, "[u1/d]", "toggle");
    assert!(g
        .editor
        .project()
        .stimulus
        .inputs
        .contains_key(&path_parts("[u1/d]")));
    let rev = g.editor.revision();
    g.key(
        egui::Key::Z,
        Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        },
    );
    assert_eq!(
        g.editor.revision(),
        rev + 1,
        "core 的 revision 单调递增，撤销也算一代"
    );
    assert!(!g
        .editor
        .project()
        .stimulus
        .inputs
        .contains_key(&path_parts("[u1/d]")));
}

#[test]
fn panel_edits_persist_through_save_and_load() {
    let mut g = fixture();
    let out = g.settle();
    let out = tap_row(&mut g, &out, "[u1/d]", "toggle");
    tap_row(&mut g, &out, "[en]", "0");

    let before = g.editor.project().stimulus.clone();
    assert!(before.inputs.contains_key(&path_parts("[u1/d]")));
    assert!(before.enable.contains_key(&path_parts("[en]")));

    let json = g.editor.project().to_json().unwrap();
    assert!(json.contains("\"[u1/d]\""), "待生效值要按实例路径序列化");
    assert!(json.contains("\"[en]\""));

    let mut sink = DiagnosticSink::new();
    let loaded = load_project(&json, &mut sink).unwrap();
    assert_eq!(loaded.stimulus, before, "保存→加载后激励逐键相等");
    assert!(sink.iter().next().is_none(), "合法项目加载不该产诊断");
}

#[test]
fn opening_another_project_discards_uncommitted_input_drafts() {
    let mut g = Gui::new(project());
    g.editor
        .editor()
        .add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();
    g.open_inspector(Inspector::Stimulus);
    let out = g.settle();
    type_into_row(&mut g, &out, "[d]", "0");
    g.settle();
    assert_eq!(input(&g, "[d]"), None, "夹具只留下未提交草稿");

    let before = g.editor.project().clone();
    let missing = std::env::temp_dir().join(format!(
        "verilite-stimulus-project-missing-{}.json",
        std::process::id()
    ));
    g.paths.project = missing.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    let out = g.settle();
    assert_eq!(g.editor.project(), &before, "打不开就不能换掉当前工程");
    let row = find_text(&out, "[d]");
    assert!(
        find_all(&out, "0").iter().any(|q| in_row(row, *q)),
        "打开失败必须保留当前工程的草稿"
    );

    let mut next = Gui::new(project());
    next.editor
        .editor()
        .add_node(0, NodeKind::Input, "d", boundary(PortKind::Data))
        .unwrap();
    next.editor
        .editor()
        .set_input(path_parts("[d]"), LogicVec::from_slice(&[Logic4::One]))
        .unwrap();
    let path = std::env::temp_dir().join(format!(
        "verilite-stimulus-project-reset-{}.json",
        std::process::id()
    ));
    std::fs::write(&path, next.editor.project().to_json().unwrap()).unwrap();
    g.paths.project = path.to_string_lossy().into_owned();
    let out = g.settle();
    g.click(find_text(&out, "打开工程") + egui::vec2(4.0, 4.0));
    g.settle();
    assert_eq!(input(&g, "[d]").as_deref(), Some("1"));

    let out = g.settle();
    tap_row(&mut g, &out, "[d]", "写入");
    assert_eq!(
        input(&g, "[d]").as_deref(),
        Some("1"),
        "新工程不得继承旧工程同名输入的未提交草稿"
    );
    let _ = std::fs::remove_file(&path);
}
