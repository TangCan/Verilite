#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! 窗口入口与渲染后端选择（设计 §2.3 / §11.4）。

use eframe::egui_wgpu::{WgpuConfiguration, WgpuSetup};
use eframe::wgpu::Backends;

fn main() -> eframe::Result {
    verilite_app::mark_startup();
    // §2.3：DX12 优先，Vulkan 回退；WARP 由 DX12 软件适配器兜底。
    let mut wgpu_options = WgpuConfiguration::default();
    if let WgpuSetup::CreateNew(setup) = &mut wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = Backends::DX12 | Backends::VULKAN;
    }

    let native_options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        wgpu_options,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_title("Verilite"),
        ..Default::default()
    };

    eframe::run_native(
        "Verilite",
        native_options,
        Box::new(|cc| {
            verilite_app::fonts::install(&cc.egui_ctx);
            Ok(Box::new(verilite_app::VeriliteApp::new()))
        }),
    )
}
