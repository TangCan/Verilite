## 1. 使用的系统与工具

- **构建/依赖配置**：纯 Cargo workspace（无外部构建脚本、无 `.env` / dotenv / 自定义配置文件）。根 `Cargo.toml` 声明 `[workspace]` + `[workspace.package]` + `[workspace.dependencies]`，各 crate 通过 `{ path = ..., version = }` 引用共享依赖版本。
- **发布优化**：定义在根 `Cargo.toml` 的 `[profile.release]`（`lto = "thin"`、`codegen-units = 1`、`panic = "abort"`、`strip = true`），被所有成员复用。
- **仿真内核参数**：`verilite-sim/src/config.rs` 中的 `SimConfig` struct 通过 `Default` 提供硬编码默认值（`delta_limit: 1000`、`history_capacity: 10000`），并在 crate 内部消费；这是唯一的“模拟运行时配置”入口。
- **GUI 应用启动选项**：`verilite-app/src/main.rs` 使用 `eframe::NativeOptions` + `WgpuConfiguration` 硬编码后端（DX12 | VULKAN）、窗口尺寸（1280×800）与渲染器。无 CLI 参数解析框架（未使用 clap/structopt），仅主函数直接构造。
- **运行期调试/诊断开关**：仅使用标准库 `std::env::var_os("VERILITE_STARTUP_OUTPUT")` 读取可选输出路径（见 `app.rs`），用于写入首次帧等性能打点日志；其余测试/基准代码集中使用 `std::env::temp_dir()` 落盘临时文件。

## 2. 关键文件

- `Cargo.toml` — workspace 根、版本号、共享依赖、`[profile.release]`
- `verilite-sim/src/config.rs` — `SimConfig`（delta limit / history capacity）
- `verilite-sim/Cargo.toml` — `config` module 暴露位置
- `verilite-app/src/main.rs` — eframe/GUI 启动、wgpu 后端选择
- `verilite-app/src/app.rs` — `VERILITE_STARTUP_OUTPUT` 环境变量消费点
- `verilite-tests/examples/runtime_bench.rs` / `verilite-tests/src/bin/fuzz.rs` — 通过 `std::env::args().skip(1)` 处理少量 positional 参数

## 3. 架构与约定

- **层级一（编译期）**：所有跨 crate 的版本与依赖统一收口到根 `Cargo.toml` 的 `[workspace.*]` 段，避免各 crate 自行维护版本号冲突。
- **层级二（发行期）**：`[profile.release]` 以 release 为唯一显式优化目标；debug profile 沿用 Cargo 默认。没有按环境划分 dev/staging/prod profile 的机制。
- **层级三（运行时默认）**：`SimConfig` 是仿真的唯一配置载体，采用 `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` 并实现 `Default`；调用方通过 `SimConfig::default()` 获得确定性基线。
- **层级四（运行时开关）**：除 `SimConfig` 外，仅有 `VERILITE_STARTUP_OUTPUT` 一个命名环境变量，用于把首帧/启动时序写到指定路径；该变量不存在时行为完全回退到默认（不写文件）。
- **层级五（测试/基准临时 IO）**：不使用配置文件或 env var 来切换数据目录，而是统一用 `std::env::temp_dir()` 拼 `/verilite-...` 前缀路径，保证 CI 可隔离。

## 4. 约定与约束（基于实际代码的描述性陈述）

- 新增公共依赖应优先放入根 `Cargo.toml` 的 `[workspace.dependencies]`，再由各 crate 通过 `path` 方式引用；根注释中已记录 `egui-snarl 0.12` 必须匹配 `egui` 同代的具体绑定要求（R-01）。
- 仿真内核的行为参数只能通过 `SimConfig` 传入；当前不提供从文件/env 加载的能力，`delta_limit` 与 `history_capacity` 是硬性默认值，若需要变更需改源码并重新编译。
- GUI 启动相关常量（后端选择、窗口尺寸）直接写在 `main.rs` 的 `WgpuConfiguration` / `ViewportBuilder` 构造中，不在任何外部配置文件中。
- 命名环境变量只使用 `VERILITE_*` 前缀，用于非功能性的调试/诊断输出通道；该前缀约定由 `verilite-app` 的代码实际体现。
- 无 `.env`、`yaml`、`.toml`（除 Cargo）级别的运行时配置文件；测试/基准的“配置”以固定 `fixtures/` 金样本和 golden 文本形式存放在仓库中，不做加载层。
- CI/workflows（`ci.yml`、`nightly-fuzz.yml`、`nightly-performance.yml`）与 `deny.toml`（依赖合规扫描）是质量门禁层面的配置源，不属于应用运行时配置。

置信度：high（workspace 结构明确，`SimConfig` + `VERILITE_STARTUP_OUTPUT` 两个运行时维度均可直接取证）。