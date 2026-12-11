# 合规门禁与 deny.toml 约束

<cite>
**本文引用的文件**
- [deny.toml](file://deny.toml)
- [Cargo.toml](file://Cargo.toml)
- [Cargo.lock](file://Cargo.lock)
- [ci.yml](file://.github/workflows/ci.yml)
- [check_compliance.py](file://tools/check_compliance.py)
- [test_check_compliance.py](file://tools/test_check_compliance.py)
- [cargo-deny-0.22.2-check.txt](file://evidence/compliance/cargo-deny-0.22.2-check.txt)
- [third-party-licenses.tsv](file://evidence/compliance/third-party-licenses.tsv)
- [OFL.txt](file://verilite-app/assets/fonts/OFL.txt)
</cite>

## 目录

1. [文档目标与适用范围](#文档目标与适用范围)
2. [合规门禁整体流程](#合规门禁整体流程)
3. [deny.toml 完整语义解读](#denytoml-完整语义解读)
4. [三项核心约束与诊断信息](#三项核心约束与诊断信息)
5. [许可证白名单、置信度阈值与告警拒绝判定](#许可证白名单置信度阈值与告警拒绝判定)
6. [依赖治理产出位置与证据校验链](#依赖治理产出位置与证据校验链)
7. [版本化命名与证据不变性约定](#版本化命名与证据不变性约定)
8. [扩展点：新增依赖或新许可证时的操作步骤](#扩展点新增依赖或新许可证时的操作步骤)
9. [常见问题与抑制噪音方法](#常见问题与抑制噪音方法)
10. [故障排查速查表](#故障排查速查表)
11. [结论](#结论)

## 文档目标与适用范围

Verilite 将 Rust 工作区的许可证合规检查纳入持续集成流水线，并把每次检查的输入、输出和清单打包为不可变证据。这份文档面向维护者、评审者和审计人员，解释以下内容：

- `deny.toml` 中许可白名单、安全建议和来源白名单的具体含义。
- 多版本、通配符、未知注册源三条约束如何产生诊断信息以及对应的修复方式。
- `cargo d check --workspace`（对应工作区）的运行方式、产出文件位置及其被归档的完整性保障。
- `check_compliance.py` 如何断言四个子检查全部通过，以及如何核对 SHA-256 证据。
- 引入新 crate、升级依赖、接受新许可证时应更新哪些文件，以及应执行哪些验证命令。
- 误报、vendor 包元数据缺失和多版本告警噪音的典型处理方法。

该门禁覆盖以下范围：

- 工作区成员：`verilite-core`、`verilite-sim`、`verilite-frontend`、`verilite-emit`、`verilite-app`、`verilite-tests`。
- 第三方 crate：由 `Cargo.lock` 锁定的依赖树。
- 应用内资源：字体文件及其配套许可声明。

本门禁不替代法律审查；若项目需要引入未在 `deny.toml` 中允许的许可证，应先评估其法律风险，再决定是否扩大白名单。

**章节来源**
- [deny.toml:1-34](file://deny.toml#L1-L34)
- [Cargo.toml:1-39](file://Cargo.toml#L1-L39)
- [ci.yml:1-103](file://.github/workflows/ci.yml#L1-L103)

## 合规门禁整体流程

下图展示了一次完整的许可证与安全门禁运行路径：CI 触发 cargo-deny，工具产生报告及库存清单，GitHub Actions 安装证据核验脚本，最后对输入哈希、输出哈希、SHA-256SUMS 清单和四段检查结果进行断言。

```mermaid
flowchart TD
    A["开发者提交变更"] --> B["GitHub Actions 检出仓库"]
    B --> C["运行 cargo-deny<br/>检查 advisories bans licenses sources"]
    C --> D["生成检查报告"]
    C --> E["生成第三方许可证库存"]
    D --> F["evidence/compliance/ 下的文本报告"]
    E --> G["evidence/compliance/ 下的 TSV 清单"]
    F --> H["check_compliance.py 校验输出哈希"]
    G --> H
    H --> I["校验 manifest.json 中的输入与结果字段"]
    H --> J["校验 SHA256SUMS.txt 覆盖范围与内容"]
    I --> K{"所有子检查均为 ok"}
    J --> K
    K -->|是| L["合规门禁通过"]
    K -->|否| M["失败并输出 FAIL 说明"]
```

关键执行点如下：

- CI 中的 `licenses` 作业安装 EmbarkStudios cargo-deny-action，并传入 `--all-features`、`command-arguments: licenses bans sources advisories`。
- 当前证据快照保存在 `evidence/compliance`。
- 核验脚本在仓库根目录解析 `evidence/compliance/manifest.json`、`SHA256SUMS.txt` 以及两个产物。
- 脚本会强制要求 `advisories ok, bans ok, licenses ok, sources ok` 出现在报告中。

**图示来源**
- [ci.yml:76-103](file://.github/workflows/ci.yml#L76-L103)
- [check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [cargo-deny-0.22.2-check.txt:180-192](file://evidence/compliance/cargo-deny-0.22.2-check.txt#L180-L192)

**章节来源**
- [ci.yml:76-103](file://.github/workflows/ci.yml#L76-L103)
- [check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)

## deny.toml 完整语义解读

### 构建图配置

`[graph]` 中启用 `all-features = true`，表示 cargo-deny 会在构建依赖图时考虑所有 feature。这样做可以捕获不同功能组合带来的额外依赖，但也会放大跨平台、可选功能和重复依赖的诊断输出。这是“宁可更保守”的安全策略，代价是出现多版本警告的概率更高。

### Advisories 配置

`[advisories]` 设置 `version = 2`，并使用 `yanked = "deny"`。这意味着：

- Cargo 已标记为 yanked 的 crate 将直接导致检查失败。
- 即使 crate 尚未被拉取，只要 cargo-deny 能从 RustSec 建议库匹配到已拉取的漏洞建议，相关条目也会被记录。
- 若发现未处理的严重漏洞建议，当前配置不会允许继续提交。

### Licenses 配置

许可证检查位于 `[licenses]`，包含三个要素：

| 配置项 | 值 | 语义 |
|---|---|---|
| `version` | `2` | 使用许可证检查 v2 规则模型。 |
| `confidence-threshold` | `0.93` | 只有置信度达到 93% 及以上的许可证推断才被视为有效。低于阈值的依赖不会被自动归类为已知许可。 |
| `allow` | MIT、Apache-2.0、Apache-2.0 WITH LLVM-exception、BSD-2-Clause、BSD-3-Clause、ISC、Zlib、0BSD、Unicode-3.0、BSL-1.0、OFL-1.1、Ubuntu-font-1.0 | 白名单列表。只有在此列表内的许可证才能通过 license 检查。 |

`Apache-2.0 WITH LLVM-exception` 用于 Apache-2.0 与 LLVM 特定例外的组合形式。如果下游 crate 使用不同的 SPDX 表达式描述同一许可关系，但该表达式不在白名单内，可能无法按预期识别。

### Bans 配置

`[bans]` 定义依赖使用行为：

- `multiple-versions = "warn"`：同一 crate 存在多个版本时仅发出警告，不会使门禁失败。
- `wildcards = "deny"`：禁止在工作区依赖中直接使用通配符版本号。
- `allow-wildcard-paths = true`：允许基于路径的本地 crate 使用通配符版本号。这主要用于工作区内 `path` 依赖的开发便利，但不影响远程 crate 的通配符禁止策略。

### Sources 配置

`[sources]` 限制依赖的来源：

- `unknown-registry = "deny"`：来自未声明 crates.io 索引之外的注册源的 crate 会导致检查失败。
- `unknown-git = "deny"`：来自未声明 git 来源的 crate 也会导致检查失败。
- `allow-registry = ["https://github.com/rust-lang/crates.io-index"]`：仅允许从官方 crates.io 索引获取 crate。私有 registry 或其他镜像需要先显式扩展白名单。

这个设置意味着：任何绕过 crates.io-index 的私有镜像、代理服务器或自定义注册源都会触发阻断。维护者应先确认该 registry 是否在可信范围内，再继续操作。

**章节来源**
- [deny.toml:1-34](file://deny.toml#L1-L34)

## 三项核心约束与诊断信息

### multiple-versions=warn：同一 crate 出现多个版本

当 `Cargo.lock` 中存在同一个 crate 的不同版本时，cargo-deny 会输出重复条目警告。例如，日志中出现 `bitflags`、`block2`、`calloop`、`getrandom`、`hashbrown`、`jni-sys`、`linux-raw-sys`、`miniz_oxide`、`objc2`、`r-efi`、`redox_syscall`、`rustc-hash`、`rustix`、`windows-result`、`windows-sys` 等多个 crate 的 duplicate 警告。

这类情况通常由以下原因引起：

- 某些上层 crate 依赖旧 API，下层 crate 依赖较新 API。
- Windows、macOS、Linux、Android、WASM 等不同 target 需要不同系统绑定 crate 版本。
- egui 生态组件与图形后端、窗口系统之间存在版本差。
- 工作区同时运行 debug 与 release 特征，或者启用了所有 feature。

诊断信息的典型结构为：

- `warning[duplicate]`：表示这是一条警告级别信息。
- `found N duplicate entries for crate 'xxx'`：指出冲突 crate 的名称和版本数量。
- `─ Cargo.lock:N:1`：定位 `Cargo.lock` 中起始行。
- 一段用花括号标出的 lock 条目块，显示具体版本和 source 地址。

由于约束设置为 `warn`，这些警告不会阻止门禁通过，也不会导致 `result.bans` 不等于 `ok`。但在审计视角下，它们应被视为可解释的技术债务。

#### 修复步骤

1. 打开 `Cargo.lock` 中的警告行区域。
2. 根据注释中的 `registry+https://github.com/rust-lang/crates.io-index` 确认来源是否属于官方 crates.io。
3. 判断多个版本是否必要。如果是平台差异或上游 crate 拆分 API，通常需要保留。
4. 若确实可以通过统一上游依赖解决，则修改 `verilite-app/Cargo.toml` 或相应 crate 的 `Cargo.toml` 的依赖声明。
5. 运行工作区级别的检查，确保没有退化为 `deny`。
6. 重新生成 `evidence/compliance` 快照，保证 TSV 清单、报告和 SHA-256SUMS 一致。

### wildcards=deny：禁止使用通配符版本号

如果某个 crate 声明中使用了形如 `"*"`、`">=1"` 等通配符版本，cargo-deny 会将其视为违反 `bans.wildcards = "deny"`。

需要区分两种情况：

- 远程 crate 使用通配符：会被拒绝，门禁失败。
- 本地 path 依赖使用通配符：因 `allow-wildcard-paths = true`，不会触发阻断。

对于工作区内的共享版本，推荐做法是在根 `Cargo.toml` 的 `[workspace.dependencies]` 或具体 crate 的 `dependencies` 中使用确定版本，而不是通配符。这样可以让 `Cargo.lock` 明确锁定构建产物。

#### 修复步骤

1. 读取 cargo-deny 输出的错误位置，定位具体的 crate 引用。
2. 找到 `Cargo.toml` 中的依赖声明行。
3. 将该 crate 替换为固定语义版本，或在 `workspace.dependencies` 中集中管理版本。
4. 再次运行 workspace 检查。
5. 更新合规证据快照。

### unknown-registry=deny：禁止未声明注册源

`[sources]` 中只允许 `https://github.com/rust-lang/crates.io-index`。若某个 crate 的 `source` 指向其他 registry、私有 crate 服务或未配置的 git 仓库，cargo-deny 会记录 sources 阻断项。

常见诱因包括：

- 公司私有 registry 未被加入 `allow-registry`。
- 从 GitHub git url 直接引用 crate，而 `unknown-git` 同样处于 `deny` 状态。
- 镜像站返回不同于官方 registry 的 source 元数据。
- 上游 `Cargo.toml` 中使用了 `registry` 字段指向非官方注册表。

#### 修复步骤

1. 查看 cargo-deny 的 sources 报错段落，找到问题 crate 和 source URL。
2. 判断该 source 是否应被信任。
3. 若为受控私有 registry，先在 `[sources]` 中扩展 `allow-registry`。
4. 若需改为官方 crates.io，则调整上游依赖或向维护者反馈。
5. 再次检查后刷新证据快照。

**章节来源**
- [deny.toml:22-34](file://deny.toml#L22-L34)
- [cargo-deny-0.22.2-check.txt:1-192](file://evidence/compliance/cargo-deny-0.22.2-check.txt#L1-L192)

## 许可证白名单、置信度阈值与告警拒绝判定

### 白名单允许的许可证类型

项目明确接受的许可证如下：

| 许可证 | 主要适用对象 | 备注 |
|---|---|---|
| MIT | 通用小型 crate | 最常用宽松许可证。 |
| Apache-2.0 | 大型依赖 | 项目自身也采用 `MIT OR Apache-2.0`。 |
| Apache-2.0 WITH LLVM-exception | 使用 LLVM 异常条款的项目 | 与纯 Apache-2.0 不同，必须精确匹配。 |
| BSD-2-Clause | 简化 BSD 项目 | |
| BSD-3-Clause | 标准 BSD 项目 | |
| ISC | 极简许可文本 | |
| Zlib | 压缩算法、底层工具 | |
| 0BSD | 公共领域等效许可 | |
| Unicode-3.0 | Unicode 字符数据和规范 | 常用于字符表类依赖。 |
| BSL-1.0 | Boost 软件许可 | |
| OFL-1.1 | 字体资源 | 与 `verilite-app/assets/fonts/OFL.txt` 对应。 |
| Ubuntu-font-1.0 | Ubuntu 字体资源 | |

其中 `OFL-1.1` 和 `Ubuntu-font-1.0` 的主要用途是为字体资源提供许可依据。应用层字体资源位于 `verilite-app/assets/fonts/OFL.txt`，用于说明嵌入字体的授权方式。

### 置信度阈值为 0.93 的影响

`confidence-threshold = 0.93` 是一个相对严格的门槛。cargo-deny 会从 crate metadata 中提取许可证字段，并通过 SPDX 规则进行匹配。若 metadata 不完整、缺失、拼写不一致或使用非 SPDX 标准表达，实际置信度可能降到 0.93 以下，从而表现为：

- 该行依赖未出现在匹配的许可证列。
- `unmatched_license_allowances` 上升。
- `third-party-licenses.tsv` 中对应行的许可证标记仍必须由人类填写。

需要注意的是，`check_compliance.py` 并不完全依赖 cargo-deny 自动分类。它还会对 TSV 清单逐行列强规则，要求每个依赖至少有一列标注 `X`。因此，即使 cargo-deny 的分类置信度不足，人工补充也能让证据合法，但前提是相应的许可证已在 `deny.toml` 的 allow 列表中。

### 告警与拒绝的判定汇总

| 检查维度 | 默认行为 | 本项目配置 | 是否阻断门禁 |
|---|---|---|---|
| yanked crate | 由 advisories 控制 | `yanked = "deny"` | 是 |
| multiple-versions | 默认 warn | `warn` | 否，但会输出重复警告 |
| wildcards | 默认 deny | `deny` | 是 |
| unknown-registry | 默认 warn | `deny` | 是 |
| unknown-git | 默认 warn | `deny` | 是 |
| 未匹配许可证 | 默认允许 | 由阈值与 allow 列表共同决定 | 未达到阈值且不在白名单时会增加未匹配计数；TSV 校验要求每行必须有许可证标记 |
| sources | 默认 warn | `deny` | 是 |

TSV 的校验逻辑会确保：

- 表头必须以 `crate` 开头。
- 至少存在一列许可证标识。
- 第二列起每个单元格只能为空或 `X`。
- 每行至少有一个 `X`。
- `crate` 列不能为空或重复。
- 总行数与 `third_party_package_count` 一致。
- 许可证列数与 `license_expression_column_count` 一致。

因此，许可证检查不仅是“白名单放行”，还有一份经过 SHA-256 保护的 TSV 快照作为长期审计附件。

**章节来源**
- [deny.toml:10-22](file://deny.toml#L10-L22)
- [check_compliance.py:100-170](file://tools/check_compliance.py#L100-L170)
- [third-party-licenses.tsv:1-80](file://evidence/compliance/third-party-licenses.tsv#L1-L80)
- [test_check_compliance.py:20-100](file://tools/test_check_compliance.py#L20-L100)

## 依赖治理产出位置与证据校验链

### cargo-deny 检查的命令形式

CI 使用的是 cargo-deny action 的 `check` 模式，并附加：

- `--all-features`：构建全部 feature 依赖图。
- `command-arguments: licenses bans sources advisories`：依次运行许可证、禁止规则、来源、建议四项检查。

在项目层面等价的核心任务相当于对工作区执行依赖扫描与全特性检查。虽然 CI 通过 action 调用，但其输入仍然是工作区的 `Cargo.toml`、`Cargo.lock` 和 `deny.toml`。

### 产出物位置

| 文件 | 位置 | 作用 |
|---|---|---|
| 文本报告 | `evidence/compliance/cargo-deny-0.22.2-check.txt` | 记录 warnings、errors 及最终的 sub-report 总结。 |
| 许可证清单 | `evidence/compliance/third-party-licenses.tsv` | 逐 crate 列出所识别的许可证标记。 |
| 合规清单 | `evidence/compliance/manifest.json` | 记录 schema、输入 SHA-256、输出 SHA-256、tool 版本及各 sub-report 结果。 |
| 产物清单 | `evidence/compliance/SHA256SUMS.txt` | 为 `manifest.json` 与两个产物提供 LF 换行的 SHA-256 摘要。 |

### check_compliance.py 的执行断言

`validate()` 按固定顺序执行校验：

1. 解析 `manifest.json`，校验 `schema_version`、`project`、`input_hash_normalization`、`source_commit`、`tool.name`、`tool.version`。
2. 校验 `inputs_sha256` 必须恰好包含 `Cargo.toml`、`Cargo.lock`、`deny.toml`。
3. 校验 `outputs_sha256` 必须恰好包含一个 `.txt` 和一个 `.tsv`。
4. 对比当前输入的归一化 SHA-256 与 manifest 记录。
5. 通过 `git show <commit>:<path>` 取得源码提交的原始字节，再比对 SHA-256。
6. 对比当前输出文件的 SHA-256 与 manifest 记录。
7. 校验 `result.advisories`、`result.bans`、`result.licenses`、`result.sources` 都为 `ok`。
8. 校验 `result.unmatched_license_allowances == 0`。
9. 校验 `third_party_package_count` 与 `license_expression_column_count` 为正整数。
10. 校验 TSV 清单的行数、列数、crate 唯一性和许可证标记合法性。
11. 校验文本报告中包含 `advisories ok, bans ok, licenses ok, sources ok`。
12. 校验 `SHA256SUMS.txt` 的条目集合等于 `{manifest.json, .txt report, .tsv inventory}`。
13. 逐个校验 `SHA256SUMS.txt` 中每条记录的 SHA-256。

若任一断言失败，脚本打印 `FAIL:` 开头的消息并以退出码 1 结束。正常时打印 `PASS: compliance manifest, source inputs, outputs, SHA256SUMS and inventory are consistent`。

### 文本报告与 TSV 的角色分工

文本报告是 cargo-deny 的原始诊断输出，包含多版本重复警告和最终四段检查结果。TSV 清单则是项目人工参与后的许可证映射资产，每一行都受 SHA-256 保护，避免历史审计时被悄悄清空许可证标记。

```mermaid
flowchart LR
    A["deny.toml"] --> C["cargo-deny"]
    B["Cargo.toml"] --> C
    D["Cargo.lock"] --> C
    C --> E["cargo-deny-0.22.2-check.txt"]
    C --> F["third-party-licenses.tsv"]
    E --> G["manifest.json"]
    F --> G
    G --> H["check_compliance.py"]
    E --> H
    F --> H
    H --> I["SHA256SUMS.txt"]
    H --> J{"四段结果均为 ok"}
    J -->|是| K["合规门禁通过"]
    J -->|否| L["FAIL 并终止"]
```

**图示来源**
- [check_compliance.py:100-193](file://tools/check_compliance.py#L100-L193)
- [ci.yml:76-103](file://.github/workflows/ci.yml#L76-L103)
- [cargo-deny-0.22.2-check.txt:180-192](file://evidence/compliance/cargo-deny-0.22.2-check.txt#L180-L192)

**章节来源**
- [check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)
- [ci.yml:76-103](file://.github/workflows/ci.yml#L76-L103)
- [test_check_compliance.py:1-156](file://tools/test_check_compliance.py#L1-L156)

## 版本化命名与证据不变性约定

证据文件名中的 `0.22.2` 并非随机后缀，而是对应 `manifest.json` 中的 `tool.version`。当前 `check_compliance.py` 对 `tool.name` 要求为 `cargo-deny`，对 `tool.version` 只要求是非空字符串，但它会把该版本号同步写入校验上下文，并在证据快照中保留。

这种“工具名称加具体小版本号”的命名方式带来以下收益：

- 未来升级 cargo-deny 到 0.22.x 或 0.23.x 时，旧证据不会被新产物的文件名覆盖。
- 若新版本改变了多版本警告格式、TSV 列名或诊断关键词，现有 `SHA256SUMS.txt` 仍可还原历史真实输出。
- 维护者可以根据文件名快速区分哪次提交基于哪个 cargo-deny 版本。

需要注意：如果未来迁移到新 major 版本，应重命名文本报告，同时更新 `manifest.json` 的 `outputs_sha256`、`tool.version` 和 `SHA256SUMS.txt`。`check_compliance.py` 对输出后缀的要求仍是 `.txt` 与 `.tsv` 各一个，因此保持两文件结构仍然满足当前代码契约。

```mermaid
flowchart TD
    A["运行 cargo-deny"] --> B["文件名包含 cargo-deny 主版本"]
    A --> C["manifest.json 中记录 tool.version"]
    C --> D["SHA256SUMS.txt 记录产物摘要"]
    B --> E["证据存档"]
    D --> E
    E --> F["check_compliance.py 校验"]
```

**图示来源**
- [check_compliance.py:80-120](file://tools/check_compliance.py#L80-L120)
- [test_check_compliance.py:25-45](file://tools/test_check_compliance.py#L25-L45)

**章节来源**
- [check_compliance.py:80-120](file://tools/check_compliance.py#L80-L120)
- [cargo-deny-0.22.2-check.txt:1-192](file://evidence/compliance/cargo-deny-0.22.2-check.txt#L1-L192)

## 扩展点：新增依赖或新许可证时的操作步骤

### 新增 crate 的流程

1. 在对应 crate 的 `Cargo.toml` 的 `dependencies` 或 `dev-dependencies` 中添加依赖。
2. 运行 workspaces 构建以生成或更新 `Cargo.lock`。
3. 运行工作区范围的 cargo-deny 检查。
4. 确认没有 `bans`、`sources`、`advisories` 阻断。
5. 确认 `third-party-licenses.tsv` 中出现了新的 crate 行，并至少填入一个 `X`。
6. 如果新依赖的许可证不在 `deny.toml` 的 allow 列表中，则需要先审批后再添加。
7. 删除旧证据，生成新的 `cargo-deny-0.22.2-check.txt`、`third-party-licenses.tsv`、`manifest.json` 和 `SHA256SUMS.txt`。
8. 提交前再次执行 `check_compliance.py`。

### 新增许可证类型的流程

当某个合法第三方依赖使用了项目中尚未接受的新许可证时：

1. 确认该许可证的商业和法律可用性。
2. 在 `deny.toml` 的 `[licenses].allow` 中添加正确的 SPDX 表达式。
3. 检查是否与已有表达式冲突，例如 `Apache-2.0` 与 `Apache-2.0 WITH LLVM-exception` 是两个独立条目。
4. 检查 `OFL-1.1` 或 `Ubuntu-font-1.0` 是否足以覆盖字体资源；字体资源应同时保留 `verilite-app/assets/fonts/OFL.txt` 等许可正文。
5. 重新运行 cargo-deny 和 `check_compliance.py`。
6. 若许可证元数据缺失，还需在 TSV 中标注许可证，确保 `unmatched_license_allowances` 回到 0。

### 推荐命令

| 场景 | 推荐命令 |
|---|---|
| 运行许可证检查 | `cargo d check --all-features --workspace` |
| 只运行指定阶段 | `cargo d check --all-features --workspace licenses bans sources advisories` |
| 验证合规证据 | `python tools/check_compliance.py` |
| 回归测试合规检查器 | `python -m unittest discover -s tools -p test_check_compliance.py` |

CI 中使用的正式命令是 cargo-deny action 的 `check`，参数包含 `--all-features` 和四个子检查名称。本地可用等价形式进行复现，但应保持与 CI 一致的 `--all-features` 和行为边界。

**章节来源**
- [deny.toml:10-22](file://deny.toml#L10-L22)
- [ci.yml:76-103](file://.github/workflows/ci.yml#L76-L103)
- [check_compliance.py:1-193](file://tools/check_compliance.py#L1-L193)

## 常见问题与抑制噪音方法

### 依赖被误判为未许可

症状：

- cargo-deny 报告某 crate 的许可证无法自动匹配。
- `unmatched_license_allowances` 大于 0。
- `third-party-licenses.tsv` 中没有为该行标记任何 `X`。

原因通常是上游 `Cargo.toml` 缺失 `license` 字段、使用非标准写法，或 SPDX 表达式的空格、大小写、连字符不一致。

处理建议：

1. 检查该 crate 的源码 `Cargo.toml` 中的 license 字段。
2. 检查 `deny.toml` 的 allow 列表是否精确覆盖表达式，例如 Apache 系列必须分别列出。
3. 在 `third-party-licenses.tsv` 中为该 crate 标注正确列。
4. 如果该许可证确属项目接受范围，再添加进 allow 列表。
5. 重新生成证据，保证 `unmatched_license_allowances == 0`。

### vendor 包缺少许可证元数据

若项目从 vendor 目录或离线缓存引入 crate，而其中缺少完整的 crate metadata，cargo-deny 可能无法识别许可证。此时应避免直接伪造校验值，而是优先补齐上游 license 字段，或至少在 TSV 清单中如实标注，并把决策记录纳入工程文档。

TSV 的行级规则要求每个依赖至少有一个许可证标记。因此，即使自动化分类失效，人工补充仍能满足 `check_compliance.py` 的结构要求，但这并不能替代许可证的法律审批。

### 多版本导致的 multiple-versions 告警噪音

当前策略是 `multiple-versions = "warn"`，因此它不会阻断门禁。若希望降低噪音而非改变策略，可按优先级考虑：

| 方案 | 影响 | 风险 |
|---|---|---|
| 保留 `warn`，只在文档中解释 | 门禁稳定，告警可见 | 需定期review警告来源 |
| 统一上游依赖版本 | 减少 lock 中重复条目 | 需要评估 breaking change |
| 关闭 feature flag 以减少特性交叉 | 依赖图缩小 | 可能忽略 optional 功能的潜在依赖 |
| 临时改为 `deny` | 强制消除版本分裂 | 会立即阻断大量历史平台绑定依赖 |
| 针对单 crate 建立 ban override | 只抑制单个 crate | 过度使用会降低策略整体价值 |

由于当前项目使用 `all-features = true`，并且 egui、egui-snarl、egui_plot、eframe 等 UI 组件在不同平台上会产生大量系统绑定依赖，多版本警告大概率源于 platform-specific binding crate 的差异，而不是人为误用。

### 通配符引起的 deny

若 CI 报告 `wildcards denied`，说明依赖声明中使用了通配符或范围形式的松散声明。应将依赖改为明确版本，并将共享版本提升至 `Cargo.toml` 的 `[workspace.dependencies]` 或直接写到使用该 crate 的 `Cargo.toml` 上。

### 未知注册源引起的 deny

若提示 `unknown-registry` 或 `unknown-git`，首先不要直接放宽为 allow-all。应先判断该 registry 是否为企业可控通道。若是，则在 `[sources]` 中添加具体 URL；否则应改用官方 crates.io 索引。

### 证据校验失败时常见原因

`check_compliance.py` 会给出非常具体的失败信息，例如：

- 输入 hash 不匹配：当前 `Cargo.toml`、`Cargo.lock` 或 `deny.toml` 内容与 commit 不一致。
- 源码 commit hash 不匹配：manifest 中的 `source_commit` 与实际 `git show` 结果不符。
- 输出 hash 不匹配：快照文件内容被手动编辑过。
- `package count differs from manifest`：TSV 行数和清单数量不一致。
- `has no license expression`：某行没有任一许可证列标注 `X`。
- `unsafe evidence path`：`SHA256SUMS.txt` 中包含路径穿越或不安全路径。
- `does not record four successful cargo-deny checks`：文本报告末尾缺少成功标志串。

这些错误都有明确的定位信息，可作为排错第一步。

**章节来源**
- [deny.toml:22-34](file://deny.toml#L22-L34)
- [check_compliance.py:60-193](file://tools/check_compliance.py#L60-L193)
- [third-party-licenses.tsv:1-80](file://evidence/compliance/third-party-licenses.tsv#L1-L80)
- [cargo-deny-0.22.2-check.txt:1-192](file://evidence/compliance/cargo-deny-0.22.2-check.txt#L1-L192)

## 故障排查速查表

| 现象 | 首要检查位置 | 处理方式 |
|---|---|---|
| 依赖许可证被拒绝 | `[licenses].allow` | 审批后添加确切 SPDX 表达式 |
| 依赖未被识别为已知许可证 | `third-party-licenses.tsv` | 补充许可证列，并保持 `unmatched_license_allowances == 0` |
| 多版本警告过多 | `cargo-deny-0.22.2-check.txt` | 分析 `Cargo.lock` 中重复 crate 的原因，优先统一上游 |
| 通配符被拒绝 | cargo-deny 错误位置 | 将依赖声明改为确定版本 |
| 未知 registry 被拒绝 | cargo-deny sources 部分 | 确认 registry 可信后加入 `allow-registry` |
| 未知 git 来源被拒绝 | cargo-deny sources 部分 | 尽量改用 crates.io；若必须使用 git，须先审批 |
| 合规证据校验失败 | `check_compliance.py` 输出的 `FAIL:` 消息 | 按提示恢复文件或重新生成证据 |
| `third_party_package_count` 不一致 | `third-party-licenses.tsv` | 删除多余行或修正 manifest |
| 字体依赖许可不明确 | `deny.toml` 与 `verilite-app/assets/fonts/OFL.txt` | 使用 `OFL-1.1` 或 `Ubuntu-font-1.0`，并确保资源目录许可声明齐全 |

**章节来源**
- [deny.toml:1-34](file://deny.toml#L1-L34)
- [check_compliance.py:100-193](file://tools/check_compliance.py#L100-L193)
- [test_check_compliance.py:60-156](file://tools/test_check_compliance.py#L60-L156)

## 结论

Verilite 的合规门禁不是单纯的“通过或不通过”开关，而是一组有层次的防御机制：

- `deny.toml` 定义了技术边界：允许哪些许可证、何时拒绝 yanked crate、哪些依赖来源可以进入构建。
- `multiple-versions = "warn"` 将版本分裂视为可解释的技术负债，而不是静默接受。
- `wildcards = "deny"` 和 `unknown-registry = "deny"` 阻止模糊依赖和无源依赖进入生产构建。
- `confidence-threshold = 0.93` 提高了自动化识别门槛，把不确定项暴露给人工审查。
- `check_compliance.py` 通过 `manifest.json`、SHA-256、TSV 结构和文本结果四重断言，把每次合规扫描变成可审计的历史记录。

对于维护者而言，最简单的合规纪律是：每次新增依赖都要回答三个问题——来源是否可信、许可证是否在白名单内、锁文件和证据快照是否已同步生成。只要遵循这三步，`advisories ok, bans ok, licenses ok, sources ok` 就会成为可复现、可追溯的检查结果，而不是偶然的 CI 颜色。