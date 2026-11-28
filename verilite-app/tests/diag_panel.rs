//! T1a-09 验收：诊断面板（FR-GUI-16）与已删除实例键面板（FR-GUI-24）。
//!
//! 分级 / 过滤 / 定位 / 清空一律走无头 GUI；恢复与清理的成败判定始终在 core，
//! 面板只给入口，颜色高亮这类纯视觉口径不在断言范围内。

mod common;

use common::*;
use verilite_app::ui::{diag, inspector::Inspector};
use verilite_core::{
    ClockStimulus, DiagCode, Diagnostic, GraphId, InstancePath, NodeId, NodeKind, PortKind,
    PrimitiveParams, SubmoduleRef,
};

/// root 里实例化一个带数据边界的子图 `adder`，返回 (子图 id, 实例节点 id)。
fn with_instance(g: &mut Gui) -> (GraphId, NodeId) {
    let sub = g.editor.editor().create_subgraph("adder").unwrap();
    let data = PrimitiveParams::Boundary {
        port_kind: PortKind::Data,
    };
    g.editor
        .editor()
        .add_node(sub, NodeKind::Input, "d", data.clone())
        .unwrap();
    g.editor
        .editor()
        .add_node(sub, NodeKind::Output, "q", data)
        .unwrap();
    let inst = g
        .editor
        .editor()
        .instantiate_submodule(0, sub, "adder")
        .unwrap();
    (sub, inst)
}

/// 删掉实例并把面板切到「已删除键」页签，返回内核里的条目文本。
fn orphan_in_keys_tab(g: &mut Gui) -> String {
    let (sub, inst) = with_instance(g);
    g.editor.editor().remove_node(0, inst).unwrap();
    g.open_inspector(Inspector::Keys);
    let out = g.settle();
    assert!(
        has_text(&out, "恢复") && has_text(&out, "清理"),
        "已删除键行没有恢复 / 清理入口：{:?}",
        all_texts(&out)
    );
    format!("{} (graph {sub})", InstancePath::root("adder"))
}

fn tap(g: &mut Gui, out: &egui::FullOutput, text: &str) -> egui::FullOutput {
    g.click(find_text(out, text) + egui::vec2(6.0, 6.0));
    g.settle()
}

fn listed_keys(g: &Gui) -> Vec<String> {
    g.editor
        .project()
        .stimulus
        .removed_instance_keys
        .iter()
        .map(|k| format!("{} (graph {})", k.path, k.graph))
        .collect()
}

/// 某条诊断那一行的定位按钮：按行的 y 取最近的一个。
fn locate_button(out: &egui::FullOutput, message: &str) -> Pos2 {
    let row = find_text(out, message).y;
    find_all(out, "定位")
        .into_iter()
        .find(|p| (p.y - row).abs() < 12.0)
        .unwrap_or_else(|| panic!("{message:?} 那一行没有定位按钮"))
}

// ---------- 分级 ----------

#[test]
fn diagnostics_are_grouped_by_severity_in_a_fixed_order() {
    let mut g = Gui::new(project());
    g.sink
        .push(Diagnostic::error(DiagCode::WidthMismatch, "宽度不一致"));
    g.sink
        .push(Diagnostic::warning(DiagCode::MultiDriver, "多驱动"));
    g.sink
        .push(Diagnostic::info(DiagCode::StimulusKeyOrphaned, "孤键"));
    let out = g.settle();

    for want in ["错误（1）", "警告（1）", "提示（1）"] {
        assert!(
            has_text(&out, want),
            "{want:?} 未成为一段：{:?}",
            all_texts(&out)
        );
    }
    for want in ["宽度不一致", "多驱动", "孤键"] {
        assert!(
            has_text(&out, want),
            "{want:?} 未列出：{:?}",
            all_texts(&out)
        );
    }
    let y = |t: &str| find_text(&out, t).y;
    assert!(
        y("宽度不一致") < y("多驱动") && y("多驱动") < y("孤键"),
        "分段顺序不是错误→警告→提示"
    );
}

#[test]
fn same_severity_rows_share_one_heading() {
    let mut g = Gui::new(project());
    g.sink.push(Diagnostic::error(DiagCode::ParamInvalid, "甲"));
    g.sink
        .push(Diagnostic::error(DiagCode::PrimaryClockConflict, "乙"));
    let out = g.settle();
    assert!(has_text(&out, "错误（2）"), "{:?}", all_texts(&out));
    assert!(find_all(&out, "错误（1）").is_empty());
    assert_eq!(find_all(&out, "甲").len() + find_all(&out, "乙").len(), 2);
}

#[test]
fn turning_a_severity_off_hides_its_rows_without_dropping_them() {
    let mut g = Gui::new(project());
    g.sink
        .push(Diagnostic::error(DiagCode::WidthMismatch, "宽度不一致"));
    g.sink
        .push(Diagnostic::warning(DiagCode::MultiDriver, "多驱动"));
    let out = g.settle();

    let out = tap(&mut g, &out, "错误 1");
    assert!(
        !has_text(&out, "宽度不一致"),
        "关掉错误级仍画出了错误行：{:?}",
        all_texts(&out)
    );
    assert!(has_text(&out, "多驱动"), "过滤波及了别的段");
    assert_eq!(g.sink.len(), 2, "过滤只影响显示，不删条目");

    tap(&mut g, &out, "错误 1");
    let out = g.settle();
    assert!(has_text(&out, "宽度不一致"), "再点一次要能把段切回来");
}

#[test]
fn clearing_drops_every_diagnostic() {
    let mut g = Gui::new(project());
    g.sink
        .push(Diagnostic::error(DiagCode::WidthMismatch, "宽度不一致"));
    g.sink.push(Diagnostic::info(DiagCode::Other, "提示"));
    let out = g.settle();

    let out = tap(&mut g, &out, "清空");
    assert!(g.sink.is_empty(), "清空后 sink 仍有内容");
    assert!(has_text(&out, "诊断 (0)"), "{:?}", all_texts(&out));
    assert!(!has_text(&out, "宽度不一致"));
}

#[test]
fn opening_another_project_replaces_old_diagnostics() {
    let mut g = Gui::new(project());
    g.sink
        .push(Diagnostic::error(DiagCode::WidthMismatch, "旧工程诊断"));
    let out = g.settle();
    assert!(has_text(&out, "旧工程诊断"));

    let before = g.editor.project().clone();
    let missing = std::env::temp_dir().join(format!(
        "verilite-diag-project-missing-{}.json",
        std::process::id()
    ));
    g.paths.project = missing.to_string_lossy().into_owned();
    let out = g.settle();
    let out = tap(&mut g, &out, "打开工程");
    assert_eq!(g.editor.project(), &before, "打开失败不能换掉当前工程");
    assert!(has_text(&out, "旧工程诊断"), "打开失败必须保留旧诊断");
    assert!(
        g.codes().contains(&DiagCode::Other),
        "打开失败须追加本条诊断"
    );

    let mut loaded = project();
    loaded.stimulus.clock.insert(
        InstancePath::root("fresh_clock"),
        ClockStimulus {
            period_cycles: 2,
            primary: false,
            running: true,
        },
    );
    let path =
        std::env::temp_dir().join(format!("verilite-diag-project-{}.json", std::process::id()));
    std::fs::write(&path, loaded.to_json().unwrap()).unwrap();
    g.paths.project = path.to_string_lossy().into_owned();
    let out = g.settle();
    let out = tap(&mut g, &out, "打开工程");

    assert_eq!(
        g.codes(),
        vec![DiagCode::StimulusKeyOrphaned],
        "新工程只应保留本次加载诊断"
    );
    assert!(!has_text(&out, "旧工程诊断"), "旧工程诊断不得残留");
    assert!(
        has_text(&out, "stimulus key [fresh_clock] has no matching instance"),
        "新工程加载诊断不得被旧诊断清空操作误删：{:?}",
        all_texts(&out)
    );
    let _ = std::fs::remove_file(&path);
}

// ---------- 定位 ----------

#[test]
fn locating_a_diagnostic_switches_graph_and_selects_the_node() {
    let mut g = Gui::new(project());
    let (sub, inst) = with_instance(&mut g);
    g.graph = sub;
    g.sink.push(
        Diagnostic::error(DiagCode::ParamInvalid, "实例名冲突").at(InstancePath::root("adder")),
    );
    let out = g.settle();
    assert_eq!(g.graph, sub, "开局停在子图");

    g.click(locate_button(&out, "实例名冲突") + egui::vec2(6.0, 6.0));
    let out = g.settle();

    assert_eq!(g.graph, 0, "定位没把当前图切回实例所在图");
    assert_eq!(g.canvas.selected(), Some(inst), "定位没选中该实例节点");
    assert!(
        has_text(&out, "● Submodule  adder"),
        "切图后画布没把该实例画成选中态：{:?}",
        all_texts(&out)
    );
}

#[test]
fn a_path_that_no_longer_resolves_has_no_live_locate_target() {
    let mut g = Gui::new(project());
    let (sub, _) = with_instance(&mut g);
    g.graph = sub;
    let ghost = Diagnostic::info(DiagCode::StimulusKeyOrphaned, "已经找不到的实例")
        .at(InstancePath::root("gone"));
    assert_eq!(diag::locate(g.editor.project(), &ghost), None);
    let hit =
        Diagnostic::error(DiagCode::ParamInvalid, "还在的实例").at(InstancePath::root("adder"));
    assert_eq!(
        diag::locate(g.editor.project(), &hit),
        Some((0, node_in_root(&g, "adder")))
    );

    g.sink.push(ghost);
    g.sink.push(hit);
    let out = g.settle();
    g.click(locate_button(&out, "已经找不到的实例") + egui::vec2(6.0, 6.0));
    g.settle();

    assert_eq!(g.graph, sub, "无落点的诊断不该改变当前图");
    assert_eq!(g.canvas.selected(), None, "无落点的诊断不该改变选中");
}

fn node_in_root(g: &Gui, name: &str) -> NodeId {
    let p = g.editor.project();
    *p.graphs[&0].name_index.get(name).unwrap()
}

// ---------- StimulusKeyOrphaned 可见（FR-GUI-24 与诊断面板的连通口径） ----------

#[test]
fn deleting_an_instance_shows_its_orphan_key_in_the_diagnostic_panel() {
    let mut g = Gui::new(project());
    let (sub, inst) = with_instance(&mut g);
    g.editor.editor().remove_node(0, inst).unwrap();
    // 暂存诊断在帧末才汇入 sink（与 app.rs §9.3 同序），所以面板要到下一帧才列出这一行。
    g.settle();
    let out = g.settle();

    assert!(
        g.codes().contains(&DiagCode::StimulusKeyOrphaned),
        "删除实例未回传孤键诊断：{:?}",
        g.codes()
    );
    let want = format!(
        "removed instance key {} (graph {sub}) has no matching instance",
        InstancePath::root("adder")
    );
    assert!(
        has_text(&out, &want),
        "孤键诊断未进面板：{:?}",
        all_texts(&out)
    );
    assert!(
        has_text(&out, "提示（1）"),
        "StimulusKeyOrphaned 是 Info 级，要落在提示段：{:?}",
        all_texts(&out)
    );
    assert!(has_text(&out, "StimulusKeyOrphaned"), "段内未显示 DiagCode");
}

// ---------- 已删除实例键面板 ----------

#[test]
fn the_panel_lists_removed_keys_and_clearing_drops_the_entry() {
    let mut g = Gui::new(project());
    let want = orphan_in_keys_tab(&mut g);
    assert!(has_text(&g.settle(), &want), "{want:?} 未列出");

    let out = g.settle();
    assert!(
        has_text(
            &out,
            "StimulusKeyOrphaned：无匹配实例，重新实例化同路径同子图即可恢复"
        ),
        "无匹配条目未附诊断说明：{:?}",
        all_texts(&out)
    );

    let before = g.editor.revision();
    let out = tap(&mut g, &out, "清理");
    assert!(
        listed_keys(&g).is_empty(),
        "清理没生效：{:?}",
        listed_keys(&g)
    );
    assert_eq!(
        g.editor.revision(),
        before + 1,
        "清理必须是一条可撤销的编辑"
    );
    assert!(has_text(&out, "暂无已删除实例键"));

    g.frame(vec![ctrl(Key::Z)]);
    assert_eq!(listed_keys(&g), vec![want], "撤销要把条目放回原位");
}

#[test]
fn recover_waits_for_a_matching_instance_then_drops_the_key() {
    let mut g = Gui::new(project());
    let (sub, _) = with_instance(&mut g);
    let inst = node_in_root(&g, "adder");
    g.editor.editor().remove_node(0, inst).unwrap();
    g.open_inspector(Inspector::Keys);
    let out = g.settle();

    // 无匹配实例：按钮置灰，点了不动模型。
    tap(&mut g, &out, "恢复");
    assert_eq!(listed_keys(&g).len(), 1, "没有匹配实例时恢复不得生效");

    // add_node 这条路径不自动消费键（core 只在 instantiate_submodule 里消费），
    // 「恢复」就是为它准备的入口。
    g.editor
        .editor()
        .add_node(
            0,
            NodeKind::Submodule(SubmoduleRef { graph: sub }),
            "adder",
            PrimitiveParams::None,
        )
        .unwrap();
    let out = g.settle();
    assert!(
        !has_text(
            &out,
            "StimulusKeyOrphaned：无匹配实例，重新实例化同路径同子图即可恢复"
        ),
        "实例已匹配却仍标注无匹配：{:?}",
        all_texts(&out)
    );

    tap(&mut g, &out, "恢复");
    assert!(listed_keys(&g).is_empty(), "匹配实例后恢复没清掉标记");
}

#[test]
fn an_empty_removed_key_list_says_so() {
    let mut g = Gui::new(project());
    g.open_inspector(Inspector::Keys);
    let out = g.settle();
    assert!(has_text(&out, "暂无已删除实例键"), "{:?}", all_texts(&out));
    assert!(
        !all_texts(&out).iter().any(|s| s == "清理"),
        "空列表不应给出清理入口"
    );
}

#[test]
fn the_keys_tab_shares_the_right_column_with_properties_and_stimulus() {
    let mut g = Gui::new(project());
    with_instance(&mut g);
    let out = g.settle();
    assert!(has_text(&out, "未选中节点"), "开局停在属性页签");

    g.open_inspector(Inspector::Keys);
    let out = g.settle();
    assert!(has_text(&out, "已删除键"));
    assert!(
        !has_text(&out, "未选中节点"),
        "已删除键页签下不该画出属性面板"
    );

    g.open_inspector(Inspector::Stimulus);
    let out = g.settle();
    assert!(has_text(&out, "时钟源"), "切回激励页签没接上");
    assert!(
        !all_texts(&out)
            .iter()
            .any(|s| s.starts_with("暂无已删除实例键")),
        "激励页签下不该画出已删除键面板：{:?}",
        all_texts(&out)
    );
}
