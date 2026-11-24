use std::collections::HashMap;

use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use verilite_core::{CircuitGraph, NodeId};

use crate::ui::palette;

const PANEL_SIZE: Vec2 = Vec2::new(192.0, 142.0);
const VIEWPORT_COLOR: Color32 = Color32::from_rgb(245, 200, 70);
const WIRE_COLOR: Color32 = Color32::from_rgb(125, 135, 150);

#[derive(Clone, Copy)]
struct Mapping {
    world: Rect,
    screen: Rect,
    scale: f32,
}

impl Mapping {
    fn new(mut world: Rect, screen: Rect) -> Option<Self> {
        let padding = (world.size().max(Vec2::splat(160.0)) * 0.08).max(Vec2::splat(8.0));
        world = world.expand2(padding);
        if !finite_rect(world) || !finite_rect(screen) || !screen.is_positive() {
            return None;
        }
        let scale = (screen.width() / world.width()).min(screen.height() / world.height());
        let size = world.size() * scale;
        let mapped = Rect::from_center_size(screen.center(), size);
        Some(Self {
            world,
            screen: mapped,
            scale,
        })
    }

    fn world_to_screen(&self, point: Pos2) -> Pos2 {
        self.screen.min + (point - self.world.min) * self.scale
    }

    fn screen_to_world(&self, point: Pos2) -> Pos2 {
        self.world.min + (point - self.screen.min) / self.scale
    }

    fn rect(&self, rect: Rect) -> Rect {
        Rect::from_two_pos(
            self.world_to_screen(rect.min),
            self.world_to_screen(rect.max),
        )
    }
}

fn finite_rect(rect: Rect) -> bool {
    [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
        .into_iter()
        .all(f32::is_finite)
}

fn panel_rect(area: Rect) -> Option<Rect> {
    if !finite_rect(area) || !area.is_positive() {
        return None;
    }
    let inset = Vec2::splat(10.0);
    let available = (area.size() - inset * 2.0).max(Vec2::ZERO);
    let size = PANEL_SIZE.min(available);
    if size.x < 96.0 || size.y < 92.0 {
        return None;
    }
    Some(Rect::from_min_size(area.max - inset - size, size))
}

#[derive(Default)]
pub(crate) struct Minimap {
    node_sizes: HashMap<NodeId, Vec2>,
    viewport: Option<Rect>,
    viewport_screen: Option<Rect>,
    panel: Option<Rect>,
    nodes: Vec<(NodeId, Rect)>,
    wires: usize,
    viewport_rect: Option<Rect>,
    pending_center: Option<Pos2>,
}

impl Minimap {
    pub(crate) fn observe(&mut self, sizes: &[(NodeId, Vec2)]) {
        for &(id, size) in sizes {
            if !size.x.is_finite() || !size.y.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
                continue;
            }
            let observed = self.node_sizes.entry(id).or_insert(size);
            *observed = observed.max(size);
        }
    }

    pub(crate) fn set_viewport(&mut self, world: Rect, screen: Rect) {
        self.viewport = finite_rect(world).then_some(world);
        self.viewport_screen = (finite_rect(screen) && screen.is_positive()).then_some(screen);
    }

    pub(crate) fn clear_graph(&mut self) {
        self.node_sizes.clear();
        self.viewport = None;
        self.viewport_screen = None;
        self.panel = None;
        self.nodes.clear();
        self.wires = 0;
        self.viewport_rect = None;
        self.pending_center = None;
    }

    pub(crate) fn contains(&self, pos: Pos2) -> bool {
        self.panel.is_some_and(|rect| rect.contains(pos))
    }

    pub(crate) fn take_jump(&mut self) -> Option<(Pos2, Rect)> {
        Some((self.pending_center.take()?, self.viewport_screen?))
    }

    pub(crate) fn panel(&self) -> Option<Rect> {
        self.panel
    }

    pub(crate) fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub(crate) fn wire_count(&self) -> usize {
        self.wires
    }

    pub(crate) fn node_rect(&self, id: NodeId) -> Option<Rect> {
        self.nodes
            .iter()
            .find_map(|(node, rect)| (*node == id).then_some(*rect))
    }

    pub(crate) fn viewport_rect(&self) -> Option<Rect> {
        self.viewport_rect
    }

    pub(crate) fn world_viewport(&self) -> Option<Rect> {
        self.viewport
    }

    fn world_rects(&self, graph: &CircuitGraph) -> Vec<(NodeId, Rect)> {
        let mut rects: Vec<_> = graph
            .nodes
            .keys()
            .map(|&id| {
                let position = graph
                    .layout
                    .positions
                    .get(&id)
                    .copied()
                    .unwrap_or([0.0, 0.0]);
                let size = self
                    .node_sizes
                    .get(&id)
                    .copied()
                    .unwrap_or_else(|| estimate_size(graph, id))
                    .max(Vec2::splat(1.0));
                let min = Pos2::new(position[0], position[1]);
                (id, Rect::from_min_size(min, size))
            })
            .filter(|(_, rect)| finite_rect(*rect) && rect.is_positive())
            .collect();
        rects.sort_by_key(|(id, _)| *id);
        rects
    }

    pub(crate) fn show(&mut self, ui: &Ui, area: Rect, graph: &CircuitGraph) {
        self.panel = None;
        self.nodes.clear();
        self.wires = 0;
        self.viewport_rect = None;
        let Some(panel) = panel_rect(area) else {
            return;
        };
        let content = Rect::from_min_max(
            panel.min + Vec2::new(7.0, 23.0),
            panel.max - Vec2::splat(7.0),
        );
        if !content.is_positive() {
            return;
        }
        let rects = self.world_rects(graph);
        let mut bounds = rects.iter().fold(None, |bounds: Option<Rect>, (_, rect)| {
            Some(bounds.map_or(*rect, |bounds: Rect| bounds.union(*rect)))
        });
        if let Some(viewport) = self
            .viewport
            .filter(|rect| finite_rect(*rect) && rect.is_positive())
        {
            bounds = Some(bounds.map_or(viewport, |bounds| bounds.union(viewport)));
        }
        let Some(bounds) = bounds else {
            self.panel = Some(panel);
            let response = egui::Area::new(egui::Id::new("verilite-minimap-empty"))
                .fixed_pos(panel.min)
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |ui| {
                    ui.allocate_response(panel.size(), Sense::click());
                });
            let _ = response;
            return;
        };
        let Some(map) = Mapping::new(bounds, content) else {
            return;
        };

        let mut jump = None;
        let response = egui::Area::new(egui::Id::new("verilite-minimap"))
            .fixed_pos(panel.min)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                let sense = if rects.is_empty() {
                    Sense::hover()
                } else {
                    Sense::click()
                };
                let response = ui.allocate_response(panel.size(), sense);
                if response.clicked() {
                    jump = response
                        .interact_pointer_pos()
                        .filter(|pos| content.contains(*pos))
                        .map(|pos| map.screen_to_world(pos));
                }
                let painter = ui.painter().with_clip_rect(panel);
                painter.rect_filled(panel, 5.0, Color32::from_black_alpha(220));
                painter.rect_stroke(
                    panel,
                    5.0,
                    Stroke::new(1.0, Color32::from_gray(95)),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    panel.min + Vec2::new(8.0, 4.0),
                    egui::Align2::LEFT_TOP,
                    "Overview",
                    egui::FontId::proportional(12.0),
                    Color32::from_gray(210),
                );
                if rects.is_empty() {
                    painter.text(
                        content.center(),
                        egui::Align2::CENTER_CENTER,
                        "empty graph",
                        egui::FontId::proportional(11.0),
                        Color32::from_gray(160),
                    );
                    return;
                }
                let by_id: HashMap<_, _> = rects.iter().copied().collect();
                let mut wires: Vec<_> = graph.wires.values().collect();
                wires.sort_by_key(|wire| (wire.from.0, wire.from.1, wire.to.0));
                for wire in wires {
                    if let (Some(from), Some(to)) = (by_id.get(&wire.from.0), by_id.get(&wire.to.0))
                    {
                        painter.line_segment(
                            [
                                map.world_to_screen(from.right_center()),
                                map.world_to_screen(to.left_center()),
                            ],
                            Stroke::new(1.0, WIRE_COLOR),
                        );
                    }
                }
                for (id, rect) in &rects {
                    let screen = map.rect(*rect);
                    painter.rect_filled(screen, 1.5, palette::role_color(graph.nodes[id].kind));
                    painter.rect_stroke(
                        screen,
                        1.5,
                        Stroke::new(0.7, Color32::from_gray(210)),
                        egui::StrokeKind::Inside,
                    );
                }
                if let Some(viewport) = self
                    .viewport
                    .filter(|rect| finite_rect(*rect) && rect.is_positive())
                {
                    let viewport = map.rect(viewport);
                    painter.rect_filled(
                        viewport,
                        1.0,
                        Color32::from_rgba_unmultiplied(245, 200, 70, 28),
                    );
                    painter.rect_stroke(
                        viewport,
                        1.0,
                        Stroke::new(1.5, VIEWPORT_COLOR),
                        egui::StrokeKind::Inside,
                    );
                }
            });
        let _ = response;
        self.panel = Some(panel);
        self.nodes = rects
            .into_iter()
            .map(|(id, rect)| (id, map.rect(rect)))
            .collect();
        self.wires = graph.wires.len();
        self.viewport_rect = self
            .viewport
            .filter(|rect| finite_rect(*rect) && rect.is_positive())
            .map(|rect| map.rect(rect));
        if let Some(center) = jump {
            self.pending_center = Some(center);
        }
    }
}

fn estimate_size(graph: &CircuitGraph, id: NodeId) -> Vec2 {
    let Some(node) = graph.nodes.get(&id) else {
        return Vec2::splat(100.0);
    };
    let height = 30.0 + node.ports.len() as f32 * 18.0;
    let title = format!("{}  {}", palette::kind_label(node.kind), node.name);
    Vec2::new(
        (title.chars().count() as f32 * 7.0 + 24.0).max(90.0),
        height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping_preserves_aspect_and_round_trips() {
        let world = Rect::from_min_size(Pos2::new(-100.0, 40.0), Vec2::new(1000.0, 200.0));
        let screen = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::new(176.0, 100.0));
        let map = Mapping::new(world, screen).unwrap();
        let point = Pos2::new(150.0, 80.0);
        assert!((map.screen_to_world(map.world_to_screen(point)) - point).length() < 1e-3);
        assert!(map.screen.width() <= screen.width());
        assert!(map.screen.height() <= screen.height());
    }

    #[test]
    fn mapping_rejects_non_finite_and_degenerate_rectangles() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0));
        assert!(Mapping::new(
            Rect::from_min_size(Pos2::new(f32::NAN, 0.0), Vec2::splat(10.0)),
            screen,
        )
        .is_none());
        assert!(Mapping::new(Rect::NOTHING, screen).is_none());
        assert!(Mapping::new(
            Rect::from_min_size(Pos2::ZERO, Vec2::splat(10.0)),
            Rect::NOTHING,
        )
        .is_none());
    }

    #[test]
    fn tiny_canvas_hides_the_minimap() {
        assert!(panel_rect(Rect::from_min_size(Pos2::ZERO, Vec2::splat(80.0))).is_none());
        assert!(panel_rect(Rect::from_min_size(Pos2::ZERO, Vec2::splat(300.0))).is_some());
    }
}
