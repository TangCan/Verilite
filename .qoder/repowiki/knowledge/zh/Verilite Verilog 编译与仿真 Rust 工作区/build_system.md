## 构建系统概述

Verilite 是一个 Rust 项目，构建完全基于 **Cargo workspace**，没有 Makefile、`build.sh` 或 Dockerfile。根 `Cargo.toml` 通过 `[workspace]` + `[workspace.dependencies]` + `[workspace.package]` 集中管理六个子 crate 的版本、edition 与公共依赖，并在 `[profile.release]` 中统一设定 LTO/panic=abort/strip 等发布优化。

## 工作区成员与依赖约定

- workspace members: `verilite-core`, `verilite-sim`, `verilite-frontend`, `verilite-emit`, `verilite-app`, `verilite-tests`
- 共享库版本统一由根 `Cargo.toml` 的 `version = "0.1.0"` 定义，各子 crate 使用 `{ path = "...", version = "0.1.0" }` 引用，版本号变更只需改一处
- egui 相关版本锁定在 `eframe = 0.36` / `egui = 0.36` / `egui-snarl = 0.12` / `egui_plot = 0.37`（注释标注 R-01）

## CI 流水线 (`.github/workflows/ci.yml`)

在 push 到 `master` 和所有 PR 上触发，运行于 `windows-latest` 与 `ubuntu-latest`：

| Job | OS | 主要步骤 |
| --- | --- | --- |
| `test` | windows-latest | `cargo fmt --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo build --workspace` → `cargo test --workspace` |
| `fuzz` | ubuntu-latest | `cargo build --release -p verilite-tests --bin fuzz` → 以 `timeout` 跑 60 秒模糊测试，失败时上传 `target/fuzz-current.txt` |
| `golden` | ubuntu-latest | 安装 `iverilog`，跑 Python unittest `tools/test_*.py`、`check_golden.py`、`check_waveform.py`，再对 golden 相关测试用例执行 cargo test |
| `doc-check` | ubuntu-latest | 用 Python 3.12 运行 `check_doc.py`、`check_ci_evidence.py`、`check_reference_evidence.py`、`check_release_evidence.py` |
| `licenses` | ubuntu-latest | 通过 `EmbarkStudios/cargo-deny-action@v2` 执行 `licenses bans sources advisories`，再用 `check_compliance.py` 校验归档证据 |

## Nightly 作业

- `nightly-fuzz.yml`: 每日 UTC 19:00 定时触发，在 ubuntu-latest 上持续模糊 3600 秒，上传 `nightly-fuzz-current-case` 产物；关闭并发取消。
- `nightly-performance.yml`: 每日 UTC 20:00 触发，在 windows-latest 上记录 rustc/cargo/CPU/内存信息，构建 release + runtime benchmarks + criterion bench，分别测量 B1/B2/B3/B4/B5 性能并上传 `nightly-performance-baselines`。该 job 设置 `continue-on-error: true`，不阻塞 CI。

## 依赖合规 (deny.toml)

- `advisories.yanked = "deny"`
- 许可白名单仅允许 MIT / Apache-2.0(+LLVM) / BSD-2/3 / ISC / Zlib / 0BSD / Unicode-3.0 / BSL-1.0 / OFL-1.1 / Ubuntu-font-1.0，`confidence-threshold = 0.93`
- `bans.wildcards = "deny"`，`multiple-versions = "warn"`
- `sources.unknown-registry = "deny"`，只允许 crates.io-index

## 版本与发行

- 单一语义版本号 `0.1.0`，位于 `Cargo.toml [workspace.package]`，并由 `RELEASE-NOTES.md` 配合 `evidence/release/v0.1.0/SHA256SUMS.txt` 作为预发布校验证据。
- 发布产物清单由 `tools/check_release_evidence.py` 与 `check_reference_evidence.py` 进行回归断言，见 `deny.toml` 与 `ci.yml` 的 licenses/doc-check 作业。

## 约束

- `clippy` 以 `-D warnings` 编译，任何 warning 都会让 CI 失败。
- `deny.toml` 与 `ci.yml` 的 `cargo-deny-action` 共同约束禁止通配符依赖、未知 registry/git 源以及未列入许可白名单的依赖。
- Golden/waveform/doc/compliance/reference/release 检查依赖 `python -m unittest discover -s tools -p "test_*.py"` 这一固定包路径，工具脚本必须遵循 `test_*` 命名约定才能被自动发现。