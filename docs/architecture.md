# Verilite 架构图

本文件提供两张图：一张 AI 生成的示意图（仅作视觉参考），一张可逐条核对的 Mermaid 架构图。需求、设计与验收判据仍以 `docs/001_requirement.md`、`docs/002_design.md`、`docs/003_tasks.md` 为准，本文件不新增任何判据。

## 示意图（AI 生成，仅作视觉参考）

![Verilite 架构示意图](images/verilite-architecture-illustration.png)

该图由 Flova 生成（模型 `image_gpt_2_6_flare`，2K 16:9，含平台水印），为等距示意风格；图中的模块划分与真实 crate 不逐一对应，不作为设计、验收或门禁依据。

## 架构图（可核对）

图中每个节点、每条边都对应仓库中的具体文件，核对清单见下一节。

```mermaid
flowchart LR
  VSRC["Verilog 源文件 .v"]
  VOUT["结构化 Verilog 文本"]
  WAVE["VCD / CSV 波形"]

  subgraph FE["verilite-frontend"]
    LEX["lex.rs 词法"]
    PARSE["parse.rs + ast.rs 语法树"]
    ELAB["elaborate.rs 展开"]
    IMP["import.rs import()"]
    LEX --> PARSE
    PARSE --> ELAB
    ELAB --> IMP
  end

  subgraph CORE["verilite-core"]
    PROJ["project.rs Project / LoadedProject"]
    GRAPH["graph.rs CircuitGraph / NodeKind"]
    EDIT["editor.rs GraphEditor / CommandHistory"]
    VAL["validate.rs check_all()"]
    LAYOUT["layout.rs auto_layout()"]
    LOWER["lower.rs lower_to_flat()"]
    NET["netlist.rs FlatNetlist / NodeStimulus"]
    STIM["stimulus.rs + stimulus_vector.rs"]
    DIAG["diag.rs Diagnostic / DiagCode"]
    PROJ --> GRAPH
    EDIT --> PROJ
    VAL --> DIAG
    LAYOUT --> PROJ
    PROJ --> LOWER
    STIM --> LOWER
    LOWER --> NET
  end

  subgraph SIM["verilite-sim"]
    SIMU["simulator.rs Simulator"]
    SCHED["scheduler.rs Scheduler"]
    PRIM["prim.rs + eval.rs 原语求值"]
    TIME["time.rs TimeCursor / WaveSlice"]
    SIMU --> SCHED
    SIMU --> PRIM
    SIMU --> TIME
  end

  subgraph EMIT["verilite-emit"]
    EMITF["emit.rs emit()"]
    ENAME["naming.rs 端口命名"]
    EMITF --> ENAME
  end

  subgraph APP["verilite-app"]
    BRIDGE["bridge.rs EditorHandle / SimHandle"]
    UI["ui/ 画布 / 检查器 / 波形 / 诊断面板"]
    WEXP["waveform_export.rs render_vcd / render_csv"]
    MAIN["main.rs 桌面程序"]
    APPT["tests/ 无头 GUI 回归"]
    BRIDGE --> UI
    UI --> MAIN
    BRIDGE --> WEXP
  end

  subgraph TESTS["verilite-tests"]
    FIX["fixtures/ golden 与波形夹具"]
    RT["roundtrip.rs 互逆等价"]
    GOLD["tests/ golden 与行为回归"]
    FUZZ["src/bin/fuzz.rs"]
    BENCH["benches/b2_b3.rs"]
  end

  subgraph TOOLS["tools/ Python 检查器"]
    PY["check_doc / check_doc_evidence / check_ci_evidence / check_reference_evidence / check_release_evidence / check_compliance"]
    IC["check_golden / check_waveform 需 Icarus"]
  end

  subgraph CI["GitHub Actions"]
    J1["ci.yml test / fuzz / golden / doc-check / licenses"]
    J2["nightly-fuzz.yml / nightly-performance.yml"]
  end

  DOCS["docs/ 规范 + evidence/ 归档"]

  VSRC --> IMP
  IMP --> PROJ
  IMP --> VAL
  IMP --> LAYOUT
  NET --> SIMU
  SIMU --> BRIDGE
  BRIDGE --> EDIT
  BRIDGE --> EMITF
  EMITF --> VOUT
  WEXP --> WAVE
  RT --> IMP
  RT --> EMITF
  GOLD --> SIMU
  GOLD --> FIX
  FUZZ --> IMP
  BENCH --> LOWER
  IC --> FIX
  PY --> DOCS
  J1 --> GOLD
  J1 --> APPT
  J1 --> FUZZ
  J1 --> PY
  J1 --> IC
  J2 --> FUZZ
  J2 --> BENCH
  J2 --> MAIN
```

## 核对清单

| 图中元素 | 证据 | 复核方式 |
|---|---|---|
| 六个 workspace 成员 | `Cargo.toml` 的 `members` | `cargo metadata --no-deps --format-version 1` |
| crate 依赖边（app 与 tests 依赖四个库，sim / frontend / emit 只依赖 core） | 各 crate `Cargo.toml` 的 `[dependencies]` 与 `[dev-dependencies]` | `cargo metadata --no-deps --format-version 1` |
| 前端链路 lex → parse → elaborate → import | `verilite-frontend/src/{lex,parse,ast,elaborate,import}.rs` | `grep -n "pub fn import" verilite-frontend/src/import.rs` |
| `import()` 调用 `validate::check_all` 与 `auto_layout` 并返回 `LoadedProject` | `verilite-frontend/src/import.rs` | 同上 |
| 图模型、编辑、校验、降级、网表、激励、诊断 | `verilite-core/src/` 下同名模块与 `lib.rs` 的 `pub use` | `sed -n '1,60p' verilite-core/src/lib.rs` |
| `lower_to_flat()` 产出 `FlatNetlist` | `verilite-core/src/lower.rs`、`verilite-core/src/netlist.rs` | `grep -n "pub fn lower_to_flat" verilite-core/src/lower.rs` |
| 仿真内核唯一输入是 `FlatNetlist` | `verilite-sim/src/lib.rs` 模块注释、`Simulator::new` | `grep -n "pub fn new" verilite-sim/src/simulator.rs` |
| app 只经 `bridge.rs` 访问内核 | `verilite-app/src/bridge.rs` | `grep -rn "use verilite_" verilite-app/src` |
| 波形导出 `render_vcd` / `render_csv` | `verilite-app/src/waveform_export.rs` | `grep -n "pub fn render" verilite-app/src/waveform_export.rs` |
| 结构化 Verilog 发射 `emit()` | `verilite-emit/src/emit.rs` | `grep -n "pub fn emit" verilite-emit/src/emit.rs` |
| golden 与波形夹具 | `verilite-tests/fixtures/{verilog,waveform}` | `python tools/check_golden.py`、`python tools/check_waveform.py` |
| 互逆（round-trip）等价回归 | `verilite-tests/src/roundtrip.rs`、`verilite-tests/tests/t3_20_roundtrip_suite.rs` | `cargo test -p verilite-tests --test t3_20_roundtrip_suite` |
| fuzz 驱动 | `verilite-tests/src/bin/fuzz.rs` | `cargo build --release -p verilite-tests --bin fuzz` |
| Criterion 基准 | `verilite-tests/benches/b2_b3.rs` | `cargo bench -p verilite-tests --bench b2_b3 --no-run` |
| Python 检查器与归档校验 | `tools/check_*.py`、`evidence/` | `python -m unittest discover -s tools -p "test_*.py"` |
| CI 五作业 | `.github/workflows/ci.yml` | `grep -n "^  [a-z-]*:" .github/workflows/ci.yml` |
| nightly fuzz 与性能基线 | `.github/workflows/nightly-fuzz.yml`、`.github/workflows/nightly-performance.yml` | 同上 |

## 复核命令

```text
cargo metadata --no-deps --format-version 1
python -m unittest discover -s tools -p "test_*.py"
python tools/check_doc.py
python tools/check_doc_evidence.py
```

图与仓库不一致时，以仓库为准并修正本文件；本文件不参与任何门禁断言。
