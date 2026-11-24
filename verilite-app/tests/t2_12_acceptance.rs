//! T2-12 阶段 2 验收：V1—V5 经顶栏导入、激励写入、应用与步进后，取值回显和波形同时可观测。

mod common;

use common::*;
use verilite_app::ui::echo;
use verilite_app::ui::inspector::Inspector;
use verilite_app::ui::properties::format_bits;
use verilite_core::{
    DiagCode, Direction, GraphId, InstancePath, Logic4, LogicVec, NodeId, NodeKind, PortId,
    PortKind, Project, Severity, SignalId, Wire,
};

fn fixture_path(name: &str) -> String {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../verilite-tests/fixtures/verilog")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn set_verilog_path(g: &mut Gui, path: &str) {
    let at = find_text(&g.settle(), "verilog path") + egui::vec2(4.0, 4.0);
    g.click(at);
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in path.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    g.settle();
}

fn tap(g: &mut Gui, at: Pos2) {
    g.frame(vec![Event::PointerMoved(at), press(at, true)]);
    g.frame(vec![Event::PointerMoved(at), press(at, false)]);
    g.settle();
}

fn click_bar(g: &mut Gui, label: &str) {
    let at = find_text(&g.settle(), label) + egui::vec2(4.0, 4.0);
    tap(g, at);
}

fn import(g: &mut Gui, path: &str) {
    set_verilog_path(g, path);
    let at = find_text(&g.settle(), "导入 Verilog") + egui::vec2(6.0, 6.0);
    tap(g, at);
}

fn import_fixture(g: &mut Gui, file: &str, root: &str, graphs: usize) {
    import(g, &fixture_path(file));
    let p = g.editor.project();
    assert_eq!(g.graph, p.root, "导入后应切到 root");
    assert_eq!(p.graphs[&p.root].name, root);
    assert_eq!(p.graphs.len(), graphs, "{file} 的层次图数");
    assert!(g.sim.is_none(), "导入应丢弃旧仿真句柄");
    assert!(g.sink.is_empty(), "{file} 不应有诊断：{:?}", g.codes());
    let out = g.settle_transform();
    assert!(has_text(&out, root), "root 图应实际渲染");
}

fn in_row(p: Pos2, q: Pos2) -> bool {
    (q.y - p.y) > -2.0 && (q.y - p.y) < 26.0
}

fn row_at(out: &egui::FullOutput, row: &str, widget: &str) -> Pos2 {
    let p = find_text(out, row);
    find_all(out, widget)
        .into_iter()
        .find(|q| in_row(p, *q))
        .unwrap_or_else(|| panic!("{row} 行内没有 {widget:?} 控件"))
        + egui::vec2(4.0, 4.0)
}

fn set_input(g: &mut Gui, name: &str, bits: &str) {
    g.open_inspector(Inspector::Stimulus);
    let out = g.settle();
    let row = format!("[{name}]");
    let path = InstancePath::root(name.to_owned());
    tap(g, row_at(&out, &row, "toggle"));
    let current = g.editor.project().stimulus.inputs[&path].clone();
    let out = g.settle();
    tap(g, row_at(&out, &row, &format_bits(&current)));
    g.frame(vec![ctrl(egui::Key::A)]);
    for ch in bits.chars() {
        g.frame(vec![Event::Text(ch.to_string())]);
    }
    let out = g.settle();
    tap(g, row_at(&out, &row, "写入"));
    let value = g
        .editor
        .project()
        .stimulus
        .inputs
        .get(&path)
        .cloned()
        .unwrap_or_else(|| panic!("{name} 激励未写入"));
    assert_eq!(format_bits(&value), bits, "{name} 的位串应逐位写入");
}

fn set_reset(g: &mut Gui, name: &str, bit: Logic4) {
    g.open_inspector(Inspector::Stimulus);
    let row = format!("[{name}]");
    let glyph = match bit {
        Logic4::Zero => "0",
        Logic4::One => "1",
        Logic4::X => "x",
        Logic4::Z => "z",
    };
    let out = g.settle();
    tap(g, row_at(&out, &row, glyph));
    let path = InstancePath::root(name.to_owned());
    assert_eq!(
        g.editor.project().stimulus.reset[&path].value,
        bit,
        "{name} 的复位电平应经面板写入"
    );
}

fn apply(g: &mut Gui) {
    click_bar(g, "应用修改");
    assert!(g.sim.is_some(), "应用修改应建立仿真句柄");
    assert!(!g.editor.is_pending(), "成功后应提交编辑");
    assert!(
        g.sink.iter().all(|d| d.severity != Severity::Error),
        "应用不应产生 Error：{:?}",
        g.codes()
    );
}

fn node_named(p: &Project, graph: GraphId, name: &str) -> NodeId {
    *p.graphs[&graph]
        .nodes
        .iter()
        .find(|(_, n)| n.name == name)
        .unwrap_or_else(|| panic!("图 {graph} 没有节点 {name:?}"))
        .0
}

fn port_named(
    p: &Project,
    graph: GraphId,
    node: NodeId,
    direction: Direction,
    name: &str,
) -> PortId {
    *p.graphs[&graph].nodes[&node]
        .ports
        .iter()
        .find(|pid| {
            let port = &p.graphs[&graph].ports[*pid];
            port.direction == direction && port.name == name
        })
        .unwrap_or_else(|| panic!("{graph}/{node} 没有 {direction:?} 端口 {name:?}"))
}

fn only_port(p: &Project, graph: GraphId, node: NodeId) -> PortId {
    let ports = &p.graphs[&graph].nodes[&node].ports;
    assert_eq!(ports.len(), 1, "边界节点应只有一个端口");
    ports[0]
}

fn output_signal(g: &Gui, name: &str) -> SignalId {
    let p = g.editor.project();
    let graph = p.root;
    let node = node_named(p, graph, name);
    assert_eq!(p.graphs[&graph].nodes[&node].kind, NodeKind::Output);
    let port = only_port(p, graph, node);
    echo::endpoint_signal(g.sim.as_ref().expect("已应用"), p, graph, node, port)
        .unwrap_or_else(|| panic!("root 输出 {name} 应解析到 net"))
}

fn output_value(g: &Gui, name: &str) -> LogicVec {
    let signal = output_signal(g, name);
    g.sim.as_ref().unwrap().query_signal(signal).clone()
}

fn output_wire(g: &Gui, name: &str) -> Wire {
    let p = g.editor.project();
    let graph = p.root;
    let node = node_named(p, graph, name);
    let port = only_port(p, graph, node);
    p.graphs[&graph]
        .wires
        .values()
        .find(|w| w.to == (node, port))
        .cloned()
        .unwrap_or_else(|| panic!("root 输出 {name} 应有驱动线"))
}

fn port_label(p: &Project, graph: GraphId, port: PortId) -> String {
    let port = &p.graphs[&graph].ports[&port];
    if port.width > 1 {
        format!("{} [{}]", port.name, port.width)
    } else {
        port.name.clone()
    }
}

fn nearest_text(out: &egui::FullOutput, text: &str, mid: Pos2) -> Pos2 {
    find_all(out, text)
        .into_iter()
        .min_by(|a, b| a.distance(mid).total_cmp(&b.distance(mid)))
        .unwrap_or_else(|| panic!("未渲染出 {text:?}，实得 {:?}", all_texts(out)))
}

fn has_colored_text(out: &egui::FullOutput, text: &str, color: egui::Color32) -> bool {
    fn walk(shape: &egui::epaint::Shape, text: &str, color: egui::Color32) -> bool {
        match shape {
            egui::epaint::Shape::Text(t)
                if t.galley.text() == text
                    && t.galley
                        .job
                        .sections
                        .first()
                        .is_some_and(|s| s.format.color == color) =>
            {
                true
            }
            egui::epaint::Shape::Vec(v) => v.iter().any(|c| walk(c, text, color)),
            _ => false,
        }
    }
    out.shapes.iter().any(|cs| walk(&cs.shape, text, color))
}

fn assert_output_rendered(g: &mut Gui, name: &str) {
    let signal = output_signal(g, name);
    let value = g.sim.as_ref().unwrap().query_signal(signal).clone();
    let mut out = g.settle_transform();
    while g.canvas.scale() < 0.42 {
        out = g.zoom(0.1, 1);
    }
    assert!(g.canvas.scale() >= 0.4, "近 / 中 LOD 才画端口名与取值片");

    let p = g.editor.project();
    let graph = p.root;
    let wire = output_wire(g, name);
    let from_label = port_label(p, graph, wire.from.1);
    let to_label = port_label(p, graph, wire.to.1);
    assert!(
        g.canvas.rendered_node_count() > 0,
        "画布应有挂载节点：scale={} texts={:?}",
        g.canvas.scale(),
        all_texts(&out)
    );
    let from = pin(&out, &from_label, Direction::Out);
    let to = pin(
        &out,
        &to_label,
        p.graphs[&graph].ports[&wire.to.1].direction,
    );
    let mid = from.lerp(to, 0.5);
    let label = echo::label(&value);
    let at = nearest_text(&out, &label, mid);
    assert!(at.distance(mid) < 120.0, "{name} 的取值片应在线条中点");
    assert!(
        has_colored_text(&out, &label, echo::state_of(&value).color()),
        "{name} 的取值片应使用对应四态颜色"
    );

    let trace = g
        .wave
        .traces()
        .iter()
        .find(|t| t.signal == signal)
        .unwrap_or_else(|| {
            panic!(
                "root 输出 {name} 缺少波形迹线，实得 {:?}",
                g.wave.traces().iter().map(|t| &t.name).collect::<Vec<_>>()
            )
        });
    assert!(!trace.points.is_empty(), "{name} 的迹线应有历史点");
    assert_eq!(
        trace.points.last().unwrap()[1],
        echo::wave_level(&value),
        "{name} 的波形末点应等于当前生效值"
    );
}

fn assert_primary_clock(g: &Gui) {
    let p = g.editor.project();
    let clk = node_named(p, p.root, "clk");
    assert_eq!(p.graphs[&p.root].nodes[&clk].kind, NodeKind::Clock);
    let clock = &p.stimulus.clock[&InstancePath::root("clk".to_owned())];
    assert!(clock.primary);
    assert!(clock.running);
    assert_eq!(clock.period_cycles, 1);
}

fn assert_readout(g: &Gui, tick: u64, cycle: Option<u64>) {
    let readout = g.control.readout().expect("步进后应有读数");
    assert_eq!(readout.tick, tick);
    assert_eq!(readout.cycle, cycle);
}

#[test]
fn v1_half_adder_runs_all_four_input_vectors_through_the_gui() {
    let mut g = Gui::new(project());
    import_fixture(&mut g, "V1_half_adder.v", "v1_half_adder", 2);
    for (a, b, co, so) in [(0, 0, 0, 0), (0, 1, 0, 1), (1, 0, 0, 1), (1, 1, 1, 0)] {
        set_input(&mut g, "a", &a.to_string());
        set_input(&mut g, "b", &b.to_string());
        apply(&mut g);
        click_bar(&mut g, "单步");
        assert_eq!(echo::label(&output_value(&g, "co")), co.to_string());
        assert_eq!(echo::label(&output_value(&g, "so")), so.to_string());
        assert_readout(&g, 0, None);
        assert_output_rendered(&mut g, "co");
        assert_output_rendered(&mut g, "so");
    }
}

#[test]
fn v2_ripple_adder_runs_the_golden_vectors_and_zero_extends_the_output() {
    let mut g = Gui::new(project());
    import_fixture(&mut g, "V2_ripple_adder.v", "v2_width_top", 3);
    for (a, b, wide) in [(3, 4, 7), (5, 6, 11), (15, 0, 15), (9, 7, 0)] {
        set_input(&mut g, "a", &format!("{a:04b}"));
        set_input(&mut g, "b", &format!("{b:04b}"));
        apply(&mut g);
        click_bar(&mut g, "单步");
        assert_eq!(output_value(&g, "wide").width, 8);
        assert_eq!(echo::label(&output_value(&g, "wide")), wide.to_string());
        assert_readout(&g, 0, None);
        assert_output_rendered(&mut g, "wide");
    }
}

#[test]
fn v3_single_module_imports_as_root_and_counts_fifteen_clock_cycles() {
    let mut g = Gui::new(project());
    import_fixture(&mut g, "V3_counter4.v", "v3_counter4", 1);
    assert_primary_clock(&g);
    apply(&mut g);
    assert_eq!(echo::label(&output_value(&g, "q")), "0");

    click_bar(&mut g, "单步");
    assert_eq!(
        echo::label(&output_value(&g, "q")),
        "2",
        "一步消费 tick 0 与 tick 2"
    );
    assert_readout(&g, 2, Some(1));
    assert_output_rendered(&mut g, "q");

    for _ in 0..14 {
        click_bar(&mut g, "单步");
    }
    assert_eq!(echo::label(&output_value(&g, "q")), "0", "15 次单步后回卷");
    assert_readout(&g, 30, Some(15));
    assert_output_rendered(&mut g, "q");
}

#[test]
fn v4_shift_register_fills_the_bus_and_rebuild_preserves_state_before_sync_reset() {
    let mut g = Gui::new(project());
    import_fixture(&mut g, "V4_shift8.v", "v4_shift8", 1);
    assert_primary_clock(&g);
    set_input(&mut g, "din", "1");
    apply(&mut g);

    // 首次 step_cycle 同时消费 tick 0 与 tick 2，之后每步消费一个新上升沿。
    for expected in [3, 7, 15, 31, 63, 127, 255, 255] {
        click_bar(&mut g, "单步");
        assert_eq!(echo::label(&output_value(&g, "q")), expected.to_string());
    }
    assert_readout(&g, 16, Some(8));
    assert_output_rendered(&mut g, "q");

    set_reset(&mut g, "rst", Logic4::One);
    apply(&mut g);
    assert_eq!(
        echo::label(&output_value(&g, "q")),
        "255",
        "rebuild 必须延续 DFF 状态"
    );
    assert_eq!(g.control.break_at(), Some(16));
    assert_eq!(g.control.reset_at(), None);
    assert_output_rendered(&mut g, "q");

    click_bar(&mut g, "单步");
    assert_eq!(
        echo::label(&output_value(&g, "q")),
        "0",
        "同步复位在下一上升沿生效"
    );
    assert_readout(&g, 18, Some(9));
    assert_output_rendered(&mut g, "q");
}

#[test]
fn v5_two_level_logic_infers_the_clock_boundary_and_renders_the_root_output() {
    for (din, dout) in [(0, 2), (1, 2), (2, 0), (3, 1)] {
        let mut g = Gui::new(project());
        import_fixture(&mut g, "V5_two_level.v", "v5_top", 3);
        assert_primary_clock(&g);
        let p = g.editor.project();
        let u_slice = node_named(p, p.root, "u_slice");
        let clk = port_named(p, p.root, u_slice, Direction::In, "clk");
        assert_eq!(p.graphs[&p.root].ports[&clk].kind, PortKind::Clock);
        let NodeKind::Submodule(sub) = p.graphs[&p.root].nodes[&u_slice].kind else {
            panic!("u_slice 应是子模块实例");
        };
        let leaf_clk = node_named(p, sub.graph, "clk");
        assert_eq!(p.graphs[&sub.graph].nodes[&leaf_clk].kind, NodeKind::Input);
        assert_eq!(
            p.graphs[&sub.graph].ports[&only_port(p, sub.graph, leaf_clk)].kind,
            PortKind::Clock
        );

        set_input(&mut g, "din", &format!("{din:02b}"));
        apply(&mut g);
        assert_eq!(echo::label(&output_value(&g, "dout")), "X");
        click_bar(&mut g, "单步");
        assert_eq!(echo::label(&output_value(&g, "dout")), dout.to_string());
        assert_readout(&g, 2, Some(1));
        assert_output_rendered(&mut g, "dout");
    }
}

#[test]
fn a_verilog_multi_driver_warning_survives_apply_and_remains_visible() {
    let mut path = std::env::temp_dir();
    path.push(format!("verilite-t212-multi-{}.v", std::process::id()));
    std::fs::write(
        &path,
        "module top(input a, b, output y);\n assign y = a;\n assign y = b;\nendmodule\n",
    )
    .unwrap();
    let mut g = Gui::new(project());
    import(&mut g, &path.to_string_lossy());
    assert_eq!(g.codes(), vec![DiagCode::MultiDriver]);
    apply(&mut g);
    let out = g.settle();
    assert!(g.codes().contains(&DiagCode::MultiDriver));
    assert!(has_text(&out, "MultiDriver"));
    assert!(g.sink.iter().all(|d| d.severity != Severity::Error));
    assert_output_rendered(&mut g, "y");
    std::fs::remove_file(path).unwrap();
}
