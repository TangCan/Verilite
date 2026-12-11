## 1. 采用的系统/方案

Verilite 是一个纯 Rust 工程，依赖管理完全基于 **Cargo workspace**：
- 顶层 `Cargo.toml` 通过 `[workspace]` 聚合 6 个子包（`verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit`、`verilite-app`、`verilite-tests`），并使用 `resolver = "2"` 启用新的版本解析器。
- 所有跨 crate 的依赖在 `[workspace.dependencies]` 中统一声明，子 crate 通过 `foo.workspace = true` 引用；同时 workspace 成员间使用 `path = "verilite-xxx"` + `version = "0.1.0"` 以 workspace dependency 形式交叉引用，避免分散版本号。
- 根 `Cargo.lock` 固化所有第三方 crate 的精确版本与哈希，保证可重复构建（CI 也运行在锁文件已就位的前提下）。
- 第三方 crate 全部来自 crates.io-index（`deny.toml` 的 `allow-registry` 仅白名单 `https://github.com/rust-lang/crates.io-index`），未配置私有仓库或 `source` 覆盖。
- 依赖许可证/漏洞/来源治理通过 **cargo-deny**（`.deny.toml` + CI `EmbarkStudios/cargo-deny-action@v2`）强制执行。

## 2. 关键文件

- `Cargo.toml` — workspace 根清单、`[workspace.dependencies]` 版本对齐点、`[profile.release]`（LTO thin / codegen-units=1 / panic="abort" / strip=true）。
- `Cargo.lock` — 全量第三方依赖锁定。
- `.deny.toml` — cargo-deny 规则（license allow-list、advisories yanked=deny、bans multiple-versions/wildcards/unknown-registry、sources 白名单）。
- `verilite-app/Cargo.toml` — GUI 层显式引入 `eframe`/`egui`/`egui-snarl`/`egui_plot`，并通过 `[target.'cfg(target_os = "linux")'.dependencies]` 做平台相关特性开关。
- `verilite-sim/Cargo.toml`、`verilite-core/Cargo.toml` — 最小依赖声明示例（仅 `thiserror`、`serde*`、`smallvec`、`ahash` 等）。
- `.github/workflows/ci.yml` — 调用 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets`、`cargo test --workspace` 以及 cargo-deny 的 licenses/bans/sources/advisories 检查。
- `tools/check_compliance.py` — 校验 `evidence/compliance/third-party-licenses.tsv` 是否与 cargo-deny 产物一致（发布合规证据）。  
- `evidence/compliance/manifest.json` 与 `third-party-licenses.tsv` — 历史 compliance 快照。  

## 3. 架构与约定

- **版本对齐约定**：所有 workspace 成员的 `version`、`edition`、`license` 一律用 `= .workspace = true` 继承，禁止各子包各自声明版本。
- **依赖集中声明约定**：跨 crate 共享的第三方依赖必须写进根 `[workspace.dependencies]`，子 crate 通过 `*.workspace = true` 引用，从而一次性控制升级范围（如 `thiserror = "2"`、`anyhow = "1"`、`serde`、`serde_json`、`smallvec`、`egui*` 系列）。
- **Workspace 内部 crate 依赖**：`verilite-core/sim/frontend/emit` 互相依赖通过 `verilite-xxx = { path = ..., version = "0.1.0" }` 声明在 workspace 根，而非每个子包单独 `path` 重写。
- **平台相关依赖**：`verilite-app` 中对 Linux 平台额外打开 eframe 的 `x11, wayland` feature，体现按 target cfg 细粒度开关。
- **egui 生态版本绑定约束**：根 `Cargo.toml` 注释明确记录 “egui-snarl 0.12 依赖 egui 0.36，eframe/egui_plot 必须同代（R-01）”，因此三个 crate 被约束在同一 major.minor 上（`eframe = "0.36"`、`egui = "0.36"`、`egui-snarl = "0.12"`、`egui_plot = "0.37"`）。
- **Release profile 优化**：根 `[profile.release]` 全局开启 `lto = "thin"`、`codegen-units = 1`、`panic = "abort"`、`strip = true`，所有 crate 统一生效。
- **无 vendor/私有 registry**：未见 `Cargo.toml` 中的 `[patch]`/`[replace]`、`.cargo/config.toml` 或 `CARGO_REGISTRIES` 配置；所有未知 source 由 deny.toml 直接拒绝。

## 4. 约定的约束与检查点

- **许可证白名单**（`.deny.toml` `licenses.allow`）：仅允许 MIT、Apache-2.0 (+LLVM-exception)、BSD-2/3-Clause、ISC、Zlib、0BSD、Unicode-3.0、BSL-1.0、OFL-1.1、Ubuntu-font-1.0；其余许可证会在 `cargo deny check` 中失败。
- **yanked crate 即禁**（`advisories.yanked = "deny"`）：上游标记 yanked 的 crate 不允许出现在依赖图中。
- **Bans 策略**：`multiple-versions = "warn"`（同一 crate 多个版本仅告警）、`wildcards = "deny"`（禁止 wildcard 版本段）、`allow-wildcard-paths = true`（本地 workspace path 例外）、`unknown-registry = "deny"`、`unknown-git = "deny"`（来源非已知源则失败）、`allow-registry = ["https://github.com/rust-lang/crates.io-index"]`（仅允许 crates.io-index）。
- **许可证置信度阈值**：`confidence-threshold = 0.93`，低于此值会触发告警。
- **CI 强制门禁**：`.github/workflows/ci.yml` 中 `licenses` job 执行 `cargo deny check --all-features` 并传入 `licenses bans sources advisories`；同时 `format`（`cargo fmt --all --check`）、`clippy`（`-- -D warnings`）、`build`、`test`、`golden`、`doc-check` 均作为 PR/Push gate 运行。此外 `tools/check_compliance.py` 用于验证 `evidence/compliance` 下的归档证据与实际依赖快照一致，属于 release gate。
- **Lockfile 约束**：根 `Cargo.lock` 随源码提交，是依赖确定性的一部分；CI 步骤中未执行 `cargo update`，只使用已锁定的图，确保可重现构建。