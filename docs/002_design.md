# Verilite 设计文档

**版本**：v1.56（与需求文档 v0.5.13 配套）
**绑定需求版本**：v0.5.13
**状态**：架构基线。对应阶段 0—3 已交付设计、阶段 4 已实现能力、桌面端当前图 Verilog 导出入口、TX-03 自动性能基准与 T4-05 golden / BRAM / DSP / VCD / CSV 对照基础设施。本机已用 Icarus Verilog 14.0 实跑七例文本 golden 与 T4-05 VCD 对照并全部通过；最新公共 CI Run `49189631562` / `f94b46d` 五作业全绿，Windows 54 个测试套件 **799 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **205/205** 并独立完成 Icarus 文本与 VCD 三源对照（当前代码基线 `f94b46d`）。PO 已批准当前机器作为正式参考机（DEC-06），干净 `5ac3f81` 基线的 B1—B5 自动代理全部达标；B4 新增 ShellExecute 到 Win32 主窗口可见补测，5 次最坏 **308.090ms**。Python 回归 **205/205**。B1 的 GPU 真实呈现帧时延与 B4 物理 Explorer 双击手势无法自动测量，已登记为已接受限制 CO-06 / CO-07；B1—B5 人工签收按 DEC-09 取消，T4-05 / M4 已关闭。v1.14 已修复 GUI 中文显示：应用入口注册内嵌 Noto Sans SC（OFL-1.1）作为回退字体，新增 1 条字形覆盖回归；本机 Rust **776/776**，物理窗口抓图确认中文标签正常，发布 EXE 新 SHA-256 `9e1cde06…`。B4 补测已按新二进制重测：5 次最坏 **388.947ms**、均值 287.714ms，证据归档至 `evidence/reference/466c399/b4-windows/`；新验收候选包已按 `7c0a306` 重生（`Verilite-0.1.0-windows-x86_64-7c0a306-acceptance-candidate.zip`）。v1.17 修正 B1 物理读数口径：生产 `FrameMeter` 增加 `F9` 复位，物理窗口每相位复位后读 `peak`/`掉帧` 并以 `peak` ≤16ms 判定，取代 60fps 录屏相邻帧差（采样下限 16.67ms 不可判定，180Hz 显示另有混叠）；无头 bench 口径与 001 阈值不变，本机 Rust **777/777**。v1.18 归档第十三轮公共 CI Run `46560336526` / `cc273b7`：Windows **777 passed / 0 failed / 0 ignored**（与本机一致）、Ubuntu `golden` Python **144/144**、`doc-check` 23/23，十三轮元数据、日志包、统一摘要与 **40** 项 SHA-256 已固化到 `evidence/ci/`；发布 EXE 新 SHA-256 `086d12a6…`（22,965,760 字节），B4 自动补测按 `cc273b7` 重测 5 次最坏 **598.029ms**、均值 **310.019ms**，验收候选包已重生为 `Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip`。v1.19 登记 **DEC-09**：PO 于 2026-12-01 决定取消上机会话与人工签字，把 B1—B5 达标判定改为 DEC-06 参考机上的自动化工装测量与证据归档。按 `6962f4c`（代码基线 `cc273b7`）重跑的全量自动验收五项全部在阈值内：B1 mean / peak **1.409 / 4.994ms**、B2 中位数 **822.260ms**、B3 GUI 首帧 **105.840ms**、B4 入口代理 **379.961ms**、B5 RSS **302.13MiB**，掉帧 0；证据 70 个文件与 69 项 SHA-256 归档于 `evidence/reference/cc273b7/acceptance/`。无法自动测量的 B1 GPU 真实呈现帧时延与 B4 物理 Explorer 双击手势登记为已接受限制 CO-06 / CO-07。DEC-09 取代 DEC-04，并作为 001 v0.5.13 OQ-97「阶段 4 人工验收」字面口径的已登记验收方法偏差留痕，001 保持逐字冻结。v1.19 同时归档第十四轮公共 CI Run `46564275274` / `6962f4c`（代码基线仍为 `cc273b7`）：Windows **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python **144/144**、`doc-check` **23/23 + A5b** 全绿，`evidence/ci/` manifest 13 → **14** 轮、SHA-256 清单 **40 → 43** 项。**T4-05 / M4 已按该判据关闭**，Python 回归 144 → **145**。v1.20 归档第十五轮公共 CI Run `46573743762` / `7ff2742`（代码基线仍为 `cc273b7`）：Windows **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b** 全绿，`evidence/ci/` manifest 14 → **15** 轮、SHA-256 清单 **43 → 46** 项，`tools/check_ci_evidence.py` 通过。v1.21 归档 **v0.1.0 发布**：2026-12-01 按 PO 授权执行 BG-04，annotated Tag `v0.1.0` 指向发布提交（SHA 以 `git rev-parse v0.1.0` 解析）；程序包 `Verilite-0.1.0-windows-x86_64.zip`（EXE `086d12a6…`，22,965,760 字节，含 `RELEASE-NOTES.md`、文档与 `evidence/{ci,compliance,reference}`）与源码包 `Verilite-0.1.0-src.zip`（`git archive`）已生成，外层 SHA-256 清单归档为 `evidence/release/v0.1.0/SHA256SUMS.txt`；closeout/08 的归档前置条件、发布记录、验收结论与介质归档已回填，签字按 DEC-09 不填写，培训与维保登记为不适用（未约定）；同日归档第十六轮公共 CI Run `46589210237` / `067537b`（Windows **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**，manifest 15 → **16** 轮、SHA-256 清单 46 → **49** 项）。**BG-04 关闭，项目正式结项**。v1.22 归档 **第十七轮 CI**：`v0.1.0` 发布推送（`5a27f5f`）触发公共 CI Run `46795665466` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`，发布 EXE 不变）；`evidence/ci/` manifest 16 → **17** 轮、`SHA256SUMS.txt` 49 → **52** 项，`tools/check_ci_evidence.py` 通过。v1.23 归档 **第十八轮 CI**：推送 `73ed8a4`（第十七轮证据与文档级联提交）触发公共 CI Run `46798762513`（#22）五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`，发布 EXE 不变）；`evidence/ci/` manifest 17 → **18** 轮、`SHA256SUMS.txt` 52 → **55** 项，`tools/check_ci_evidence.py` 通过。v1.24 关闭 **D-09**：非 primary Clock 不再空转，`Simulator::clocks` 为每个 Clock 激励各排一条计划，所有运行中 Clock 从 tick 0（rebuild 从当前 tick）同相上升、半周期 = `period_cycles` tick；同一 tick 按「主时钟在前、其余按实例路径」定序，主时钟上升沿提交排队 Input 并推进周期数，其余沿只驱动各自 net；运行时激励按路径原位更新计划并以代际作废已具象化的旧沿（§7.2「多时钟排产」）。`verilite-sim` 新增 **5** 条多时钟回归，本机 Rust **777 → 782 passed / 0 failed / 0 ignored**，Python **145/145**、`doc-check` **23/23 + A5b**、fmt / 严格 Clippy / release build 通过；历史结项材料的 DEC-08 接受记录逐字保留。v1.25 归档 **第十九轮 CI**：D-09 落码与合规刷新推送 `9e837dd` 触发公共 CI Run `47019169181`（#26）五作业全绿，Windows **782 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照、`doc-check` **23/23 + A5b**、`licenses` 四项检查与合规校验通过；本轮前两次失败已定位修复——Run `47018248515` 的 `licenses` 因 `pin-project-lite 0.2.17` 被 yank 失败（同轮 Windows `test` 已为 **782 passed**），`b7a206d` 升至 0.2.19；Run `47018727792` 的 `golden` / `licenses` 因 `Cargo.lock` 变更使合规输入哈希失配失败，`9e837dd` 重生成合规证据后通过；`evidence/ci/` manifest 18 → **19** 轮、`SHA256SUMS.txt` 55 → **58** 项，`tools/check_ci_evidence.py` 通过。v1.26 修正多时钟沿的同 tick 次序：`BucketEvent::ClockEdge` 携带 `primary`，调度键在 `(delta, priority)` 后加入 `rank`（主时钟上升沿 **1**、其它沿 **2**、组合变化 **3**），运行时把某条 Clock 提升为 primary 或追加 primary 计划后，其上升沿仍在同 tick 的非 primary 沿之前提交排队 Input；scheduler 的插入序测试改写为「主时钟优先」，simulator 新增 1 条运行时提升 primary 的回归，本机 Rust **782 → 783 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过；公共 CI 第二十轮已复跑并归档（见 v1.27）。 v1.27 修正运行时重启高电平时钟的相位：`update_clock_stimulus` 在 `running` 重新置真时经 `drive_source` 立即把时钟 net 拉回低电平（此前只改内部驱动值，net 会保留旧高电平到下一沿），与 `rebuild` 的低电平播种同口径；新增 1 条回归，本机 Rust **783 → 784 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过。同时归档第二十轮公共 CI Run `47023096651`（#28，`dae935e`）：Windows **783 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过；`evidence/ci/` manifest 19 → **20** 轮、SHA-256 清单 58 → **61** 项，`tools/check_ci_evidence.py` 通过。 v1.28 归档第二十一轮公共 CI Run `47025127206`（#29，`3b1076b`）：Windows **784 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过；`evidence/ci/` manifest 20 → **21** 轮、SHA-256 清单 61 → **64** 项，`tools/check_ci_evidence.py` 通过。 v1.29 加固多 primary 时钟计划：`clock_plans` 排序后仅保留第一条 primary，其余降为普通时钟，避免非法或异常网表中第二个 primary 按自己的周期改写 `time.cycle`；新增 1 条回归，本机 Rust **784 → 785 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过；第二十二轮公共 CI Run `47032349909`（#31，`7efddc8`）五作业全绿：Windows **785 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过；`evidence/ci/` manifest 21 → **22** 轮、SHA-256 清单 64 → **67** 项，第二十二轮已归档。v1.31 加固复位释放与主时钟沿的同 tick 次序：`BucketEvent::ResetRelease` 与 Reset 激励的非有效电平写入改排到所有时钟沿与组合变化之后，置位仍先于主时钟上升沿，低有效 / 高有效同口径；新增 scheduler 1 条与 simulator 1 条回归，本机 Rust **785 → 787 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 通过；第二十三轮公共 CI Run `47036619340`（#33，`e597323`）五作业全绿：Windows **787 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过；`evidence/ci/` manifest 22 → **23** 轮、SHA-256 清单 67 → **70** 项，第二十三轮已归档。v1.33 让复位判定跟随运行时 Reset 激励的 `active_low`：`Simulator` 维护各 Reset 源当前极性，`is_reset_asserted` 与复位序列不再读取建网表时的静态激励；新增 3 条回归，本机 Rust **787 → 790 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 **23/23 + A5b** 通过。v1.34 归档第二十四轮公共 CI Run `47039512272` / `3a65609`：Windows **790 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十四轮证据与 73 项 SHA-256 已归档。v1.35 明确仅改写 `active_low`、Reset 电平不变不构成复位事件（异步 DFF 等下一时钟沿或复位序列才动作，DEC-10），并让复位序列的置位步在电平已有效时也重新置位异步 DFF，使无主时钟图能把步骤 1 的 `init` 覆盖为 `reset_value`；新增 1 条回归，本机 Rust **790 → 791 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.36 归档第二十五轮公共 CI Run `47044098117` / `95d5480`：Windows **791 passed / 0 failed / 0 ignored**、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十五轮证据与 76 项 SHA-256 已归档。v1.37 补齐 delta cycle 段的 rank 表：登记复位释放 4（`ResetRelease` 锚点与释放方向的 Reset 激励写入），与「释放晚于所有时钟沿与组合变化」及 `scheduler.rs::rank()` 一致；scheduler 新增 1 条调度键取值表回归，本机 Rust **791 → 792 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.38 归档第二十六轮公共 CI Run `47048697134` / `fab474e`：Windows **792 passed / 0 failed / 0 ignored**（调度键取值表回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十六轮证据与 79 项 SHA-256 已归档。v1.39 加固复位序列步骤 1 的写入次序：`write_dff_init` 的目标改由 `dff_init_targets` 按 `FlatNodeId` 升序返回，避免 `AHashMap` 的迭代顺序进入事件流（§7.2 确定性排序）；新增 1 条回归，本机 Rust **792 → 793 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.40 归档第二十七轮公共 CI Run `47054987995` / `0777325`：Windows **793 passed / 0 failed / 0 ignored**（DFF 初值次序回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十七轮证据与 82 项 SHA-256 已归档。v1.41 修正 `step_delta` 的文档表述：原 §6.3 写「推进一个 delta」，与实现「消费当前 tick 剩余的 delta 层（含锚点，不推进 tick）」及需求 §4.6.5「`step_delta` 收敛」不一致；现同步接口语义与 `run_cycles` 的计步说明。新增 1 条三级反相链回归，一次 `step_delta` 跨 delta 1/2/3 收敛且 tick 不变，本机 Rust **793 → 794 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.42 归档第二十八轮公共 CI Run `47058868719` / `0637e86`：Windows **794 passed / 0 failed / 0 ignored**（`step_delta` 多 delta 收敛回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十八轮证据与 85 项 SHA-256 已归档。v1.43 明确复位网络默认极性边界：无 Reset 源直接驱动的复位网络（组合逻辑或子图边界输入）按高有效处理，低有效信号需先经反相器再接入 DFF 复位端（PO 决策 A，DEC-11）；新增 1 条守护回归钉住该边界，本机 Rust **794 → 795 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.44 归档第二十九轮公共 CI Run `47061407188` / `05109f6`：Windows **795 passed / 0 failed / 0 ignored**（复位网络默认高有效守护回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，二十九轮证据与 88 项 SHA-256 已归档。v1.45 加固初始化「求值未交付」诊断次序：按节点 ID 升序发警告，避免 `AHashMap` 迭代顺序进入诊断流；新增 1 条回归，本机 Rust **795 → 796 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.46 归档第三十轮公共 CI Run `47064267805` / `ff5bbd1`：Windows **796 passed / 0 failed / 0 ignored**（初始化诊断次序回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，三十轮证据与 91 项 SHA-256 已归档。v1.47 加固初始化结构自检的重复驱动信号次序：`init_check` 先按信号 ID 升序再查重复驱动，多个信号同时违规时固定报最小 ID，避免 `AHashMap` 迭代顺序决定 `SimInitError::DuplicateSignal`；新增 1 条回归，本机 Rust **796 → 797 passed / 0 failed / 0 ignored**，fmt / 严格 Clippy / release build 与文档 23/23 + A5b 通过。v1.48 归档第三十一轮公共 CI Run `47067606553` / `18b365f`：Windows **797 passed / 0 failed / 0 ignored**（重复驱动信号次序回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，三十一轮证据与 94 项 SHA-256 已归档。v1.49 加固 `rebuild` 换网表后的「求值未交付」诊断可见性：旧网表的原语类别去重集合随旧网表一并清空，新网表里同类的未交付原语会重新发一条 `DiagCode::Other` Warning，不被旧会话的去重状态吞掉；新增 1 条回归，本机 Rust **797 → 798 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。v1.50 归档第三十二轮公共 CI Run `47077110007` / `278385d`：Windows **798 passed / 0 failed / 0 ignored**（`rebuild` 未交付诊断重报回归首次进入公共 CI）、Ubuntu `golden` Python 145/145、`doc-check` 23/23 + A5b、`licenses` 通过，三十二轮证据与 97 项 SHA-256 已归档。v1.51 加固向量写入的调度优先级判定：`BucketEvent::priority` 现要求 `sequence_id: Some` 与 `before_anchors: true` 同时成立才取 0，单独 `before_anchors` 回到 1，与 §7.2 的文字定义一致；scheduler 新增 1 条调度键回归，本机 Rust **798 → 799 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、release build 与文档 23/23 + A5b 通过。v1.52 校正当前态声明：状态行原写「第十二轮 / 776 / 144/144 / 代码基线仍为 `7c0a306` / T4-05 与 M4 保持开放」，与本行后段的 DEC-09 关闭记录及 `evidence/ci/` 的 47 场 / 142 项归档矛盾，现同步为公共 CI Run `47083356432` / `f581950`（Windows 799 / 0 / 0）、Python 回归 153/153；closeout 01 / 02 / 03 / 04 / 06 中停留在十九轮 / 十三轮 / 二十四轮的「最新 Run」、58 / 40 / 73 项 SHA-256、当前代码基线 `cc273b7` 与 K7 509 同步为四十七场 / 142 项 / `f581950` / K7 514，README 的设计 / 任务基线与本机 Python 计数同步为 v1.52 / v1.42 / 153/153；新增 `tools/check_doc_evidence.py` 与 8 条回归，任何文档声明的「最新 Run」落后于归档即判 FAIL。v1.53 归档第四十八轮公共 CI Run `48222398876` / `8953ec0`（依赖升级与合规证据重生成轮）：Windows **799 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **195/195**、`doc-check` **23/23 + A5b**、`licenses` 四项检查通过；`evidence/ci/` manifest 47 → **48** 场、SHA-256 清单 142 → **145** 项，closeout 01 / 02 / 03 / 04 / 05 / 06 / 08、closeout README、README 与本文件当前态声明同步为四十八场 / 145 项 / `48222398876` / `8953ec0`，归档 CI 的 Python 计数首次追平本机（该轮均为 195/195）；003 同步为 v1.43。v1.54 归档第四十九轮公共 CI Run `48722077681` / `e40e5b7`（行尾属性与结项清单入库后的推送轮）：Windows **799 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **198/198**、`doc-check` **23/23 + A5b**、`licenses` 四项检查通过；`evidence/ci/` manifest 48 → **49** 场、SHA-256 清单 145 → **148** 项，closeout 01 / 02 / 03 / 04 / 05 / 06 / 08、closeout README、README 与本文件当前态声明同步为四十九场 / 148 项 / `48722077681` / `e40e5b7`，归档 CI 的 Python 计数再次与当时本机一致（均为 198/198）；003 同步为 v1.44。本轮（002 / 003 不升版本）把 `tools/check_ci_evidence.py` 扩展为同时解析 `.github/workflows/ci.yml` 顶层 `jobs:` 块的作业键，并要求与归档 manifest 的五作业集合完全一致（新增 3 项回归，该轮本机 Python 198 → 201，CI 证据模块 18 → 21）；第四十九轮归档 CI 的读数仍为 198/198。本轮（002 / 003 不升版本）进一步把每个作业的步骤命令绑定到文档记载的门禁命令：`ci.yml` 各作业块必须包含 `EXPECTED_COMMANDS` 列出的 `run:` / `uses:` / `command-arguments:` 片段，整行注释不计入（新增 2 项回归，该轮本机 Python 201 → 203，CI 证据模块 21 → 23）。本轮（002 / 003 不升版本）把同一解析器扩展到 `.github/workflows/` 下的全部工作流：每份工作流必须有 `on:` 触发器与 `jobs:` 块，且每个作业必须声明 `runs-on:` 与 `steps:`，作业块内缩进 1 格或 3 格一律判 FAIL（新增 2 项回归，本机 Python 203 → **205**，CI 证据模块 23 → 25）；`ci.yml` 仍单独要求五作业集合与门禁命令。v1.55 归档第五十轮公共 CI Run `48748207414` / `b9cbdba`（工作流结构校验入库后的推送轮）：Windows **799 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **205/205**（`Ran 205 tests` 且 `OK (skipped=4)`，与本机计数一致）、`doc-check` **23/23 + A5b**、`licenses` 四项检查通过；`evidence/ci/` manifest 49 → **50** 场、SHA-256 清单 148 → **151** 项，closeout 01 / 02 / 03 / 04 / 05 / 06 / 08、closeout README、README 与本文件当前态声明同步为五十场 / 151 项 / `48748207414` / `b9cbdba`；003 同步为 v1.45。v1.56 归档第五十一轮公共 CI Run `49189631562` / `f94b46d`（第五十场归档与当前态声明入库后的推送轮）：Windows **799 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **205/205**（`Ran 205 tests` 且 `OK (skipped=4)`，与本机计数一致）、`doc-check` **23/23 + A5b**、`licenses` 四项检查通过；`evidence/ci/` manifest 50 → **51** 场、SHA-256 清单 151 → **154** 项、`archived_date` 2026-12-11 → 2026-12-14，closeout 01 / 02 / 03 / 04 / 05 / 06 / 08、closeout README、README 与本文件当前态声明同步为五十一场 / 154 项 / `49189631562` / `f94b46d`；003 同步为 v1.46。
**上游依据**：`docs/001_requirement.md` v0.5.13；`docs/CHANGELOG.md`。

---

## 1. 概览

### 1.1 文档目的

本文档把 `001_requirement.md` 中的功能需求与约束，落到可实施的技术架构、数据结构、接口与数据流上。凡本文档与需求文档冲突，以需求文档为准；本文档只回答「怎么做」，不重新回答「做什么」。

### 1.2 设计原则

| 原则 | 含义 | 需求依据 / 设计侧依据 |
|---|---|---|
| **单一真相源** | `CircuitGraph` 是电路结构的唯一真相 | 需求 §6.3 |
| **内核零 GUI 依赖** | `verilite-core`、`verilite-sim` 不依赖 GUI 库 | NFR-02 |
| **导出与降级互逆** | 导出器不合并/优化节点 | FR-CG-06、需求 §6.3 |
| **校验入口唯一** | 编辑、加载、导入走同一套不变量校验 | OQ-58、FR-PRJ-01、FR-VF-01 |
| **激励与结构分离** | `StimulusConfig` 承载激励 | OQ-17 |
| **失败保留旧状态** | rebuild 失败保留旧网表；加载失败拒绝 | FR-SIM-11、FR-PRJ-01 |
| **成功也回传诊断** | 校验通过的路径同样需要把 Warning/Info 送回 app | OQ-50、FR-GUI-16、FR-GUI-24 |
| **验收阶段可行** | 每阶段验收项引用的 `DiagCode`/类型/接口，必须在该节交付表中**字面出现** | 设计侧自检规则（§9.2「阶段可行性约束」） |
| **可机械校验** | 可脚本化自检项由 `check_doc.py` 强制执行 | FR-TEST-01 |

### 1.3 § 与断言引用约定

- **裸 `§x.y`** 指本文档；**`需求 §x.y`** 指 `001_requirement.md`。
- 引用需求条款、FR/NFR/OQ 编号时必须写「需求」前缀。
- **断言编号定义处**：**A 系列**只在需求 §9.5 与 CHANGELOG 附录 A 定义（现役强制集逐字见需求 FR-TEST-01）；**K 系列（K1—K7）唯一定义处为 `003_tasks.md` §18**，CHANGELOG 附录 A 只登记指针（需求 §10 OQ-96）。本文档引用时写「需求的 Ax」或「任务的 Kx」，不引入新编号，**不使用 `A1—An` 区间记法**，也不把评审清单的条目号当断言号。**断言集共 23 条 = A 系列 16 条机械项 + K 系列 7 条**；「A1—A8、A9a、A10、A4c」只是家族简写，**不得用作计数**（它把 A4c 重复计入 A4，且漏计 A1 附 / A4a / A4b / A6 前置 / A7 反向）。
- 本文档不重定义需求侧「唯一定义处」的类型与枚举；设计侧仅补充「使用形态与差异说明」。
- **文末产物**：本文档必须以「一句话总结」段收尾，含本版改动、勘误与提交前断言；文件末尾必须有换行符。二者由 `check_doc.py` 校验。

### 1.4 与需求文档的关系

- 需求文档定义「是什么」与「验收标准」；本文档定义「用什么结构、什么接口、什么流程实现」。
- 设计变更若影响验收标准，必须先改需求文档；若只影响内部实现，在本文件记录即可。
- 本文档版本必须绑定需求文档当前版本；绑定关系见 §16.2。

---

## 2. 技术栈与运行时

### 2.1 语言与工具链

| 项 | 选择 | 理由 |
|---|---|---|
| 语言 | Rust（stable，edition 2021） | 内存安全、零成本抽象 |
| 构建 | Cargo workspace | 多 crate 单仓库 |
| 异步运行时 | **不引入** | P0 全部同步 |
| 错误处理 | `thiserror`（库）+ `anyhow`（仅 app 内部） | 结构化错误 + 人读诊断 |
| 序列化 | `serde` + `serde_json` | 项目文件 JSON（OQ-01） |
| 小向量 | `smallvec` | `LogicVec`、端口列表 |
| 基准 | `criterion`（B2/B3）+ app 内建计时（B1/B4/B5） | 见 §11.5、§12.5 |

### 2.2 GUI 框架

| 项 | 选择 | 依据 |
|---|---|---|
| 窗口/渲染 | `eframe` + `egui` | OQ-05 |
| 节点画布 | `egui-snarl` | OQ-05；**R-01 spike（阶段 0 前 0.5 周）** |
| 波形绘制 | `egui_plot`（阶梯线） | OQ-02（D-01） |
| 国际化 | `rust-embed` 内嵌文案 | NFR-09 |
| 主题 | egui 内置明/暗 | NFR-10 |

### 2.3 渲染后端

- 优先 `wgpu` → DX12；回退 Vulkan；再回退 WARP adapter。
- **启动与回退策略见 §11.4；阶段 0 spike 验证（R-08）**。

### 2.4 平台与打包

- 目标：Windows 10/11 x64，单 exe；CRT 静态链接。
- 发布物：单 exe + 校验和；GitHub Releases（NFR-13）。
- 验收：`dumpbin /dependents` 无 VC++ 运行时 DLL（NFR-01）。

---

## 3. 系统架构

### 3.1 分层视图

```mermaid
graph TB
    subgraph App["verilite-app (egui/eframe)"]
        Canvas[积木画布]
        Wave[波形视图]
        Diag[诊断面板]
        Stim[StimulusConfig 面板]
        SubMgr[子图管理]
        Removed[已删除实例键面板]
    end

    subgraph Front["verilite-frontend"]
        Parser[Verilog 解析]
        Mapper[映射为 CircuitGraph]
        Infer[端口 PortKind 推断]
    end

    subgraph Core["verilite-core"]
        CG[CircuitGraph]
        Proj[Project / StimulusConfig]
        Editor[GraphEditor]
        Validate[validate]
        Lower[lower_to_flat]
        Layout[LayoutData]
        L4[Logic4 / LogicVec]
    end

    subgraph Sim["verilite-sim"]
        Sched[事件调度器]
        Eval[原语求值]
        Hist[波形历史环形缓冲]
    end

    subgraph Emit["verilite-emit"]
        Mapper2[NodeKind → Verilog]
        Name[端口名/顺序规则]
    end

    App --> Front
    App --> Sim
    App --> Emit
    Front --> Core
    Sim --> Core
    Emit --> Core
```

### 3.2 Crate 依赖图

```
verilite-app ──▶ verilite-frontend ──▶ verilite-core
     │                  │
     ├──▶ verilite-sim ─┘
     │
     └──▶ verilite-emit ──▶ verilite-core

verilite-tests ──▶ 全部
tools/check_doc.py ──▶ 仅 Python 标准库
```

**禁止的依赖**（CI 校验）：core 依赖 GUI 或内部 crate；sim 依赖 frontend；emit 依赖 sim/frontend；`check_doc.py` 依赖 Rust 工具链。

### 3.3 层次职责

| 层 | 职责 | 不做什么 |
|---|---|---|
| `verilite-core` | 数据模型、图编辑 API、不变量校验、降级、LayoutData、Logic4/LogicVec、Project 持久化 | 不解析 Verilog、不仿真、不渲染、不导出 Verilog、不访问 `DiagnosticSink` |
| `verilite-sim` | 事件驱动仿真、原语求值、波形历史 | 不读 `CircuitGraph`（只吃 `FlatNetlist`）、不依赖 GUI、不持久化 |
| `verilite-frontend` | Verilog 解析、映射、端口 PortKind 推断、导入校验入口 | 不仿真、不导出、不渲染、不访问 `DiagnosticSink` |
| `verilite-emit` | `CircuitGraph` → Verilog、端口名与导出顺序 | 不仿真、不解析 |
| `verilite-app` | GUI、交互、翻译用户操作；持有 `pending` 推导、`applied_snapshot`、`DiagnosticSink` | 不实现仿真、不实现图编辑规则 |
| `verilite-tests` | golden、fixture、等价断言、互逆测试 | 不承载产品逻辑 |
| `tools/check_doc.py` | 文档机械校验 | 不构建、不运行 Rust |

### 3.4 核心不变量落点

| 不变量 | 落点 |
|---|---|
| `CircuitGraph` 是唯一真相 | 所有修改走 `GraphEditor`；`FlatNetlist` 是派生 |
| 导出/降级互逆 | `verilite-emit` 与 `verilite-core::lower` 共享端口名规则（§7.4） |
| 校验入口唯一 | `verilite-core::validate`，被编辑、加载、导入共同调用 |
| 激励与结构分离 | `StimulusConfig` 在 Project 级；`lower` 时按 `InstancePath` 填入 |
| 主时钟唯一 | `GraphEditor` 运行时校验 + `validate` 复检 |
| root 边界恒 Data | `GraphEditor` 拒绝非 Data；`validate` 复检 |
| Submodule 命名连接 | `verilite-emit` 固定 `.port(wire)` |
| 端口名三套规则 | 需求 §7.7 规则一/二/三；实现落点 §7.4 |
| 成功路径也回传诊断 | `from_json`/`import` 返回 `LoadedProject { project, diagnostics }`（§6.2.4、§6.4）；编辑路径经 `EditorHandle::take_diagnostics`（§6.6）；仿真路径经 `SimHandle::take_diagnostics`（§6.6） |
| **失败路径也回传诊断** | 自带 `Vec<Diagnostic>` 的 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 直接汇入；不自带 `Vec<Diagnostic>` 的 `LoadError::Json` / `LoadError::VersionMismatch` / `ImportError::Io` 由 app 转诊断；全部由 app 汇入 Sink（§5.2、§5.6、§9.3） |

---

## 4. 数据模型

### 4.0 ID 类型别名

> **设计侧定义**。需求侧尚未定义 ID 别名；待需求 §7.8 补入后本节改为引用。在此之前，本节即唯一定义处。

```rust
pub type GraphId    = u64;
pub type NodeId     = u64;
pub type WireId     = u64;
pub type PortId     = u64;
pub type FlatNodeId = u32;
pub type SignalId   = u32;
```

**JSON 形态**（详见 §10.1.1）：作为 JSON 值时 `number`；作为 map 键时十进制字符串。

### 4.1 类型总览

| 类型 | 所属 crate | 角色 |
|---|---|---|
| `Logic4` / `LogicVec` | core | 四态值 / 位向量 |
| `Project` / `CircuitGraph` | core | 多图容器 / 单张电路 |
| `LoadedProject` | core | 加载/导入成功的载体：`Project` + 诊断全量（定义见 §6.2.4） |
| `Node` / `NodeKind` / `PrimitiveParams` | core | 节点与原语参数（定义见需求 §7.8） |
| `Port` / `Wire` / `LayoutData` | core | 端口 / 连线 / 布局 |
| `StimulusConfig` / `InstancePath` / `RemovedInstanceKey` | core | 激励配置 |
| `FlatNetlist` / `NodeStimulus` | core | 降级产物 |
| `SimEvent` / `Diagnostic` / `DiagCode` | core | 事件与诊断（DiagCode 见需求 §7.8） |
| `PortKind` / `Direction` / `Edge` / `ResetKind` / `ResizeMode` | core | 枚举（见需求 §7.8） |
| `EditError` / `LoadError` / `LowerError` | core | core 层错误 |
| `Simulator` / `SimConfig` / `StepOutcome` / `StepError` / `SimInitError` / `RebuildError` / `WaveSlice` / `TimeCursor` | sim | 仿真内核 |
| `ImportError` | frontend | 导入错误 |
| `EmitError` | emit | 导出错误 |
| `ApplyError` | app | 应用修改错误 |

### 4.2 Project 与 CircuitGraph

```rust
pub struct Project {
    pub graphs: HashMap<GraphId, CircuitGraph>,
    pub root: GraphId,
    pub stimulus: StimulusConfig,
    pub version: u32,
    pub next_graph_id: u64,
}

pub struct CircuitGraph {
    pub id: GraphId,
    pub name: String,
    pub nodes: HashMap<NodeId, Node>,
    pub wires: HashMap<WireId, Wire>,
    pub ports: HashMap<PortId, Port>,
    pub layout: LayoutData,
    #[serde(skip)]
    pub name_index: HashMap<String, NodeId>,   // 派生，加载时一次性重建
    pub next_node_id: u64,
    pub next_wire_id: u64,
    pub next_port_id: u64,
}
```

**约束**：ID 均为 `u64` 单调递增永不复用（FR-CG-11）；`name_index` 不序列化，加载后一次性重建（O(节点数)，计入 B3 预算）；`CircuitGraph.name` Project 内唯一（FR-CG-14）；`Node.name` 同图内唯一。

### 4.3 Node / Port / Wire

```rust
pub struct Node {
    pub kind: NodeKind,
    pub name: String,
    pub ports: SmallVec<[PortId; 8]>,
    pub params: PrimitiveParams,
}

pub struct Port {
    pub node: NodeId,
    pub name: String,          // 节点端口名，见需求 §7.7 规则一（实现：§7.4）
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

pub struct Wire {
    pub from: (NodeId, PortId),
    pub to: (NodeId, PortId),
    pub width: u32,
}
```

### 4.4 NodeKind 与 PrimitiveParams

> **定义见需求 §7.8（唯一定义处）**。本文档不重复声明。

设计侧补充：

- `NodeKind` 31 变体；P0 核心 20 种由需求 §7.9 唯一清单定义。
- `PrimitiveParams::Boundary{port_kind}` 是**所有层级** Input/Output 的唯一载体；子图默认 Data、可配置；root 强制 Data（OQ-82）。
- **`Dff.init` 与 `reset_value` 位宽必须等于 DFF 数据位宽**；否则 `DffParamsInvalid`（FR-SIM-07）。
- `Dff` 归一化：`reset_value == init ⇒ None`（OQ-42）。
- **`reset: None` 时 `reset_value` 必须为 `None`**；否则 `DffParamsInvalid`。
- 激励参数（`period_cycles`、`primary`、`active_low`、`value`）**不在** `PrimitiveParams`，在 `StimulusConfig`（OQ-17）。

### 4.5 StimulusConfig 与 InstancePath

```rust
pub struct StimulusConfig {
    pub clock: HashMap<InstancePath, ClockStimulus>,
    pub reset: HashMap<InstancePath, ResetStimulus>,
    pub enable: HashMap<InstancePath, EnableStimulus>,
    pub inputs: HashMap<InstancePath, LogicVec>,
    pub removed_instance_keys: Vec<RemovedInstanceKey>,
}

pub struct InstancePath(pub Vec<String>);
// 顶层为 [name]；子图内为 [outer, inner, ..., node]

pub struct ClockStimulus { pub period_cycles: u64, pub primary: bool, pub running: bool }
pub struct ResetStimulus { pub active_low: bool, pub value: Logic4 }
pub struct EnableStimulus { pub value: Logic4 }

pub struct RemovedInstanceKey {
    pub path: InstancePath,
    pub graph: GraphId,
}
```

**约束**：

- 键为 `InstancePath`，按实例独立（OQ-29）。
- 分隔符 `/`；节点名不得含 `/`、`[`、`]`，由 `validate` 拒绝（`ParamInvalid`）。
- **`RemovedInstanceKey` 无时间戳**；加载时对无匹配实例条目立即诊断 `StimulusKeyOrphaned`（OQ-50）；编辑期删除实例后经工程级复检同样发出，恢复 / 清理条目后复检不再发出（§7.8）。
- **同一子图被父图多次实例化时，各 `InstancePath` 独立激励**（SC-10，需求 §4.6.9）。
- 序列化形态见 §10.1.1。

### 4.6 FlatNetlist

```rust
pub struct FlatNetlist {
    pub nodes: HashMap<FlatNodeId, FlatNode>,
    pub signals: HashMap<SignalId, Signal>,
    pub drivers: HashMap<SignalId, Vec<FlatNodeId>>,
    pub loads: HashMap<SignalId, Vec<FlatEndpoint>>,
    pub ends: HashMap<FlatEndpoint, SignalId>,
    pub instance_paths: HashMap<FlatNodeId, InstancePath>,
    pub stimulus: HashMap<InstancePath, NodeStimulus>,
}

/// 端口限定的连线端点：`port` 是 `FlatNode.ports` 的下标。
pub struct FlatEndpoint { pub node: FlatNodeId, pub port: u8 }

pub enum NodeStimulus {
    Clock { period_cycles: u64, primary: bool, running: bool },
    Reset { active_low: bool, value: Logic4 },
    Enable { value: Logic4 },
    Input(LogicVec),
}

pub struct Signal { pub width: u32 }
```

**约束**：`FlatNetlist` 是仿真内核唯一输入；降级时解析 `Project.stimulus` 按 `InstancePath` 填入；已删除实例键不填入，除非重新实例化匹配；`FlatNodeId`/`SignalId` 是降级分配的 `u32`，与 `NodeId` 不同域。 **连接索引（设计侧补充，需求 §7.3 只列最小字段）**：`drivers` 只登记 net 的驱动侧节点，够 §7.5 判多驱动，但**不够传播**——`propagate_downstream(signal, delta)` 要知道「哪些节点的哪个端口接在这根 net 上」，而 `FlatNode.ports` 只有端口元数据、不含 net，`Signal` 又按 OQ-34 不得带 `driver` 字段。故降级同趟再产出两张互逆索引：`loads[net] = [被驱动端口]` 是传播的唯一入口，`ends[(node, port)] = net` 是端点到 net 的正查表（求值取输入、写回找输出都靠它）。两者都可由降级期的连线还原，不新增真相源（`CircuitGraph` 仍是电路结构的唯一真相，需求 §6.3）。需求 §7 是「数据模型要点」，仅 §7.8 / §7.9 声明唯一定义处，故本补充按 §1.4「只影响内部实现即在本文记录」处理：不改需求文档、不改验收标准。

### 4.7 SimEvent 与 Diagnostic

> **`DiagCode` 定义见需求 §7.8**。本文档仅补充各变体的生产者与严重级（§9.2）。

```rust
pub struct SimEvent {
    pub time: u64,                 // tick
    pub cycle: Option<u64>,
    pub delta: u32,
    pub phase: Phase,
    pub signal: SignalId,
    pub old: LogicVec,
    pub new: LogicVec,
    pub kind: EventKind,
    pub path: Option<InstancePath>,
}

pub struct Diagnostic {
    pub severity: Severity,
    pub code: DiagCode,
    pub message: String,
    pub source: Option<SourceLoc>,
    pub path: Option<InstancePath>,
}
```

### 4.8 LayoutData

```rust
pub struct LayoutData {
    pub positions: HashMap<NodeId, [f32; 2]>,
    pub collapsed: HashSet<NodeId>,
    pub viewport: Viewport,
    pub bookmarks: Vec<Bookmark>,
}
```

**约束**：不参与仿真语义；`Node` 不含位置字段（FR-CG-04）；完整序列化。

### 4.9 类型关系图

```mermaid
classDiagram
    Project "1" --> "N" CircuitGraph
    Project --> StimulusConfig
    CircuitGraph --> Node
    CircuitGraph --> Port
    CircuitGraph --> Wire
    CircuitGraph --> LayoutData
    Node --> PrimitiveParams
    Node --> NodeKind
    NodeKind --> SubmoduleRef
    SubmoduleRef --> CircuitGraph : graph
    StimulusConfig --> InstancePath
    StimulusConfig --> RemovedInstanceKey
    FlatNetlist --> FlatNode
    FlatNetlist --> Signal
    FlatNetlist --> NodeStimulus
    FlatNetlist --> InstancePath
    LoadedProject --> Project
    LoadedProject --> Diagnostic
```

### 4.10 错误类型

```rust
// verilite-core/src/error.rs
pub enum EditError {
    Diagnostic(Diagnostic),   // 只作失败信号；携带 check_incremental_all 结果中的首条 Severity::Error
    UnknownGraph(GraphId),
    UnknownNode(NodeId),
    UnknownWire(WireId),
    HistoryEmpty,
}

pub enum LoadError {
    Json(serde_json::Error),                              // app 转诊断
    VersionMismatch { found: u32, expected: u32 },        // app 转诊断
    InvalidProject(Vec<Diagnostic>),                      // 仅当含 Severity::Error 时返回；全量诊断
}

pub enum LowerError {
    UnknownGraph(GraphId),
    CycleDetected(Vec<GraphId>),
    InvalidGraph(Diagnostic),
}

// verilite-sim/src/error.rs
pub enum SimInitError {
    NoNodes,
    DuplicateSignal(SignalId),
}

pub enum StepError {
    NoPrimaryClock,
    DeltaLimitExceeded { tick: u64 },
    RunCyclesLimitExceeded { requested: u64, max: u64 },
}

pub enum RebuildError {
    IncompatibleNetlist(String),
}

pub enum StimulusVectorError {
    NoEvents,
    TickOverflow { tick: u64 },
    InvalidTarget { path: InstancePath, reason: String },
    DuplicateEvent { path: InstancePath, tick: u64 },
}

// verilite-app/src/error.rs
pub enum ApplyError {
    Lower(LowerError),
    Rebuild(RebuildError),
}
```

**约定**：校验类失败一律通过 `Diagnostic` 携带原 `DiagCode`；`StepError` 由 app 转 `Diagnostic` 并**暂停仿真**。

---

## 5. 数据流图

### 5.1 总览

```mermaid
flowchart LR
    V["Verilog 源"] -->|解析| FE["verilite-frontend"]
    FE -->|映射| CG["CircuitGraph"]
    CG -->|编辑| EDIT["GraphEditor"]
    EDIT -->|校验| VAL["validate"]
    VAL -->|通过| CG
    VAL -->|失败| DIAG["Diagnostic"]
    CG -->|降级| LOWER["lower_to_flat"]
    LOWER -->|FlatNetlist| SIM["Simulator"]
    LOWER -->|降级后查询| W["clock_boundary_warnings"]
    W -->|Warning| DIAG
    SIM -->|SimEvent / 状态查询| GUI["egui"]
    CG -->|导出| EMIT["verilite-emit"]
    EMIT -->|Verilog| OUT["结构化 Verilog"]
    CG <-->|保存/加载| JSON["Project JSON"]
    SIM -->|波形历史| GUI
```

### 5.2 导入路径（Verilog → CircuitGraph）

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant FE as verilite-frontend
    participant P as Parser
    participant M as Mapper
    participant V as validate
    participant Sink as DiagnosticSink(app)

    U->>App: 打开 .v
    App->>FE: import(path)
    FE->>P: parse(source) → Ast
    P-->>FE: Ast / ParseError
    FE->>M: elaborate(Ast) → Project
    M->>M: 单模块即 root；多模块顶层为 root
    M->>M: 识别 root 端口名 → Clock/Reset/Enable
    M->>M: 子模块端口按用法推断 PortKind
    M->>M: DFF 归一化；Resize 插入
    M-->>FE: Project
    FE->>V: check_all(&Project)
    V-->>FE: Vec<Diagnostic>
    alt 无 Error
        FE-->>App: Ok(LoadedProject { project, diagnostics })
        App->>Sink: push 全部 diagnostics（含 Warning/Info）
        App->>App: 切换当前视图到新 Project
    else 含 Error
        FE-->>App: ImportError::Validate(diagnostics)
        App->>Sink: push 全部 diagnostics
    end
```

**关键决策**：导入必须经过 `validate`，未通过不改动当前 `Project`（FR-VF-01）；单模块 `.v` 即 root；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary（OQ-52、OQ-61）；**root 端口名识别集见需求 FR-VF-11**；子模块端口按用法推断，不可唯一推断时报 `ParamInvalid`（需求 §4.6.11）；**成功路径通过 `LoadedProject.diagnostics` 回传诊断，失败路径通过 `ImportError::Validate(diagnostics)` 携带诊断；两者都由 app 汇入 Sink**（core/frontend 不直接访问 Sink）。

### 5.3 拼接编辑路径

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant EH as EditorHandle
    participant E as GraphEditor
    participant V as validate
    participant Sink as DiagnosticSink(app)

    U->>App: 拖入节点 / 连线 / 改参数 / 改名 / 删除
    App->>EH: editor()
    EH-->>E: GraphEditor（借用 project/history/revision/diagnostics）
    App->>E: 调用对应方法
    E->>E: 构造 Change（轻量）
    E->>V: check_incremental_all(&Project, &change)
    V-->>E: Vec<Diagnostic>
    E->>E: 追加到借用的 diagnostics（EditorHandle 所有）
    alt 无 Error
        E->>E: 构造 Command 并 apply + push（清 redo 栈）
        E->>E: *revision += 1
        E-->>App: Ok(返回值)
    else 含 Error
        E-->>App: Err(EditError::Diagnostic)（仅作失败信号，不 apply）
    end
    App->>EH: take_diagnostics()（每帧）
    EH-->>App: Vec<Diagnostic>（含 Error + Warning/Info）
    App->>Sink: push_many
```

**关键决策**：所有 GUI 修改走 `GraphEditor`（FR-CG-02）；`check_incremental_all(&Project, &Change)` 需要跨图查引用，参数必须是 `&Project`；撤销/重做基于 Command 逆操作，携带被删除对象完整快照，保证严格等价（FR-CG-07、需求 §9.2.2）；**`revision` 由 `EditorHandle` 唯一拥有，`GraphEditor` 只借用自增**；**编辑期全部诊断（含 Error）经 `GraphEditor` 的 `diagnostics` 借用暂存，由 `EditorHandle::take_diagnostics` 每帧取走汇入 Sink**；`EditError::Diagnostic` 只作失败信号与即时 UI 反馈，**app 不再单独 push `EditError::Diagnostic`**，避免与暂存重复。

### 5.4 仿真路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Lower as lower_to_flat
    participant W as clock_boundary_warnings
    participant Sim as Simulator
    participant GUI as egui

    App->>Lower: (&Project, root)
    Lower-->>App: FlatNetlist / LowerError
    alt 成功
        App->>W: clock_boundary_warnings(&netlist)
        W-->>App: Vec<Diagnostic>（可能为空）
        App->>App: 汇入 DiagnosticSink
        App->>Sim: Simulator::new(netlist, config)
        loop 每帧或用户操作
            App->>Sim: step_event / step_delta / step_cycle
            Sim-->>App: Result<StepOutcome, StepError>
            App->>Sim: query_signal / query_waveform
            Sim-->>App: &LogicVec / WaveSlice
            App->>GUI: 绘制
        end
    else 失败
        App->>App: 诊断面板
    end
```

**关键决策**：降级成功但 Clock 边界未连接时，**降级成功**，Warning 由 `clock_boundary_warnings` 产生并汇入诊断（FR-SIM-12、OQ-59）；无主时钟图 `step_cycle` 返回 `Err(NoPrimaryClock)`；`rebuild` 失败保留旧网表（FR-SIM-11）。

### 5.5 导出路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant Emit as verilite-emit
    participant N as naming
    participant M as Mapper

    App->>Emit: emit(&Project, graph_id)
    Emit->>N: 端口名规则二/三 + 导出顺序
    N-->>Emit: 端口名映射
    Emit->>M: 逐 NodeKind 映射（需求 §4.6.10）
    alt 全部可推断且导入能力已交付
        M-->>Emit: Verilog 文本
        Emit-->>App: Ok
    else 不可推断 PortKind / Enable 边界导入未交付
        M-->>Emit: Err(EmitError::ParamInvalid / EnableBoundaryUnsupported)
        Emit-->>App: Err
    end
```

### 5.6 保存/加载路径

```mermaid
sequenceDiagram
    participant App as verilite-app
    participant P as Project
    participant V as validate
    participant Sink as DiagnosticSink(app)

    App->>P: to_json(&self)
    P-->>App: String（pretty + 键排序，见 §10.1.1）
    App->>P: from_json(&str) → Result<LoadedProject, LoadError>
    alt JSON 解析失败
        P-->>App: Err(LoadError::Json)
        App->>Sink: push 转换后的诊断
    else JSON 解析成功
        P->>P: 检查 version
        alt 版本不匹配
            P-->>App: Err(LoadError::VersionMismatch)
            App->>Sink: push 转换后的诊断
        else 版本匹配
            P->>P: 一次性重建 name_index
            P->>V: check_all(&Project)
            V-->>P: Vec<Diagnostic>
            alt 无 Error
                P-->>App: Ok(LoadedProject { project, diagnostics })
                App->>Sink: push 全部 diagnostics（含 Warning/Info）
            else 含 Error
                P-->>App: Err(LoadError::InvalidProject(diagnostics))
                App->>Sink: push 全部 diagnostics
            end
        end
    end
```

**关键决策**：加载后执行与编辑 API 同一套校验（OQ-58）；`version` 不匹配 P0 = 拒绝加载 + `VersionMismatch`；`name_index` 加载后一次性重建；**仅当诊断含 `Severity::Error` 时拒绝加载**；**成功路径通过 `LoadedProject.diagnostics` 回传诊断，失败路径通过 `LoadError::InvalidProject(diagnostics)` 携带诊断；`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断——三者都由 app 汇入 Sink**。

### 5.7 rebuild 路径

```mermaid
sequenceDiagram
    participant U as 用户
    participant App as verilite-app
    participant EH as EditorHandle
    participant L as lower_to_flat
    participant S as Simulator

    U->>App: 修改图（仿真运行中）
    App->>EH: editor().xxx()
    EH->>EH: revision += 1
    App->>App: is_pending() == true
    App->>App: 暂停仿真
    U->>App: 点击「应用修改」
    App->>L: (&Project, root)
    alt 降级失败
        L-->>App: LowerError
        App->>App: 保留旧网表与 pending，诊断面板报错
    else 降级成功（只降级，不提交）
        L-->>App: FlatNetlist
        App->>S: rebuild(netlist)（无句柄则 Simulator::new）
        S->>S: init_check 在任何改动之前
        alt 延续成功
            S->>S: 按 InstancePath 匹配旧状态；历史与事件桶整块作废
            S-->>App: Ok
            App->>EH: mark_applied()：applied_snapshot = project.clone(); applied_revision = revision
            App->>App: break_at = 当前 tick；forget_run()；复位标记清除
        else 延续失败
            S-->>App: Err(RebuildError::IncompatibleNetlist)
            App->>App: 旧句柄原样放回；不提交，pending 保留，诊断面板报错
        end
    end
```

**关键决策**：

- `pending` 唯一归属 app `EditorHandle`；判定 `revision != applied_revision`。**GUI 每帧顶部先判 `is_pending()` 即暂停**，不等「应用修改」：pending 期间画布上是新图、句柄跑的是旧网表，再推进就把两者错开。
- **匹配键：`InstancePath`（末段即节点名；`FlatNode` 无 name 字段）**。
- **匹配上的 DFF 保留状态；匹配不上（改名、位宽变了）初始化为 X 而不是 `init`**——`init` 是上电初值，「新网表里没有这个实例」不等于「它从没上过电」。**运算/LUT/Const 保持参数；BRAM 仅按实例路径延续 depth / width 完全相同的稀疏内存，否则该实例从全 X 开始（§7.10）**（由新网表重算或重播种）；**Clock/Reset/Enable 从 `FlatNetlist.stimulus` 恢复**（需求 §4.6.2）。
- **Input 的待生效值不携带旧内核队列**：排队值是激励的派生态（`eval::seed` 按 `NodeStimulus::Input` 现算，排队期间该 net 取 Z），而面板写的正是 `Project.stimulus`。携带旧队列会把用户刚写入的目标值盖掉，故「保留待生效值」在实现上等于**按新网表的激励重新排队**（D-11）。
- **波形历史 P0 清空并标记断点**：断点是 app 侧的 tick 标记（与 §7.7 的复位竖线同一机制、颜色相异），内核不为此新增接口；首次建句柄没有「被清空的历史」，不标。
- **事件桶整块作废后重锚**：桶里排的是旧 net 的 delta 事件与旧激励写入，换网表后一条都不该再落地；重排以当前 tick 为**上升沿**，与 `new()` 的 tick 0 上升沿同一口径（`eval::seed` 把运行中的主时钟播种为低）。
- **结构校验在任何改动之前**：`rebuild` 与 `Simulator::new` 共用同一组 `init_check`；不合法即整次拒绝，失败后旧状态一字未动（§9.3「rebuild 失败保留旧网表」）。
- **降级与提交分两步**：`EditorHandle::apply()` 只降级出网表，`mark_applied()` 才推进 `applied_revision`。合一的话，rebuild 被拒时 pending 已被清、用户改动无处可退（§6.6）。
- 撤销/rebuild **不回滚仿真时间**：`tick` 与 `cycle` 都沿用；周期变了之后新的 `cycle` 增量按新周期计，本版不重算历史周期号。

---

## 6. 接口设计

### 6.1 公共 API 概览

| crate | 公共模块 | 主要类型/函数 |
|---|---|---|
| `verilite-core` | `logic`、`graph`、`project`、`editor`、`validate`、`netlist`、`stimulus`、`layout`、`diag`、`naming`、`error` | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`LoadedProject`、`GraphEditor`、`validate::check`、`validate::check_all`、`validate::check_incremental`、`validate::check_incremental_all`、`FlatNetlist`、`lower_to_flat`、`clock_boundary_warnings`、`InstancePath`、`LayoutData`、`Diagnostic`、`naming`、`port_specs`、`bram_address_width`、`PortSpec`、`EditError`、`LoadError`、`LowerError` |
| `verilite-sim` | `sim`、`eval`、`schedule`、`history`、`error` | `Simulator`、`SimConfig`、`StepOutcome`、`StepError`、`SimInitError`、`RebuildError`、`WaveSlice`、`TimeCursor` |
| `verilite-frontend` | —（自 T2-07 收口：`ast`、`lex`、`parse`、`span`、`elaborate`、`import` 六个模块全部降为 crate 内可见，口径见 §6.4「收口时点」条；端口推断与 Resize 插入落在 `elaborate` 内，不另设 `infer`） | `import`、`ImportError`、`LoadedProject`（`pub use verilite_core::LoadedProject;` 再导出） |
| `verilite-emit` | `emit`、`naming` | `emit`、`EmitError` |
| `verilite-app` | `app`、`ui`、`bridge`、`error`、`diag` | `VeriliteApp`、`SimHandle`、`EditorHandle`、`ApplyError`、`DiagnosticSink` |
| `tools/check_doc.py` | — | CLI（**检查对象 001/002/003 三份**；**A 系列 16 条机械项 + K 系列 7 条 = 23 条**，口径见 CHANGELOG 附录 A 与 `003_tasks.md` §18；A5b 待源码、A9b 人工、A11/A12/A13 待需求定义，均不计入；额外项 FAIL 仍阻塞退出码，SKIP 不阻塞） |

### 6.2 `verilite-core`

#### 6.2.1 图编辑 API（`GraphEditor`）

```rust
pub struct GraphEditor<'a> {
    project: &'a mut Project,
    history: &'a mut CommandHistory,
    revision: &'a mut u64,                       // 唯一计数器在 EditorHandle，此处只借用自增
    diagnostics: &'a mut Vec<Diagnostic>,        // 编辑期全部诊断（含 Error）暂存；由 EditorHandle::take_diagnostics 取走
}

impl<'a> GraphEditor<'a> {
    pub fn add_node(&mut self, graph: GraphId, kind: NodeKind, name: &str, params: PrimitiveParams) -> Result<NodeId, EditError>;
    pub fn remove_node(&mut self, graph: GraphId, id: NodeId) -> Result<(), EditError>;
    pub fn rename_node(&mut self, graph: GraphId, id: NodeId, new_name: &str) -> Result<(), EditError>;
    pub fn set_params(&mut self, graph: GraphId, id: NodeId, params: PrimitiveParams) -> Result<(), EditError>;
    pub fn update_node(&mut self, graph: GraphId, id: NodeId, new_name: &str, params: PrimitiveParams) -> Result<(), EditError>;
    pub fn move_node(&mut self, graph: GraphId, id: NodeId, pos: [f32; 2]) -> Result<(), EditError>;

    pub fn connect(&mut self, graph: GraphId, from: (NodeId, PortId), to: (NodeId, PortId)) -> Result<WireId, EditError>;
    pub fn disconnect(&mut self, graph: GraphId, wire: WireId) -> Result<(), EditError>;

    pub fn create_subgraph(&mut self, name: &str) -> Result<GraphId, EditError>;
    pub fn delete_subgraph(&mut self, graph: GraphId) -> Result<(), EditError>;
    pub fn instantiate_submodule(&mut self, parent: GraphId, child: GraphId, name: &str) -> Result<NodeId, EditError>;
    pub fn encapsulate(&mut self, parent: GraphId, ids: &[NodeId], name: &str) -> Result<(GraphId, NodeId), EditError>;

    pub fn set_clock(&mut self, path: InstancePath, s: ClockStimulus) -> Result<(), EditError>;
    pub fn set_reset(&mut self, path: InstancePath, s: ResetStimulus) -> Result<(), EditError>;
    pub fn set_enable(&mut self, path: InstancePath, s: EnableStimulus) -> Result<(), EditError>;
    pub fn set_input(&mut self, path: InstancePath, value: LogicVec) -> Result<(), EditError>;

    pub fn recover_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError>;
    pub fn clear_removed_key(&mut self, key: &RemovedInstanceKey) -> Result<(), EditError>;

    pub fn undo(&mut self) -> Result<(), EditError>;
    pub fn redo(&mut self) -> Result<(), EditError>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
}
```

**语义**：

- 每个方法先构造 `Change`（轻量），调用 `validate::check_incremental_all(&Project, &Change)`，把**全部诊断（含 Error）**追加到 `self.diagnostics`；无 Error 时构造 `Command`、`apply`、`push`、`*revision += 1`；含 Error 时返回 `EditError::Diagnostic`（只作失败信号，**不 apply**；携带 `check_incremental_all` 结果中的**首条** `Severity::Error`；全量诊断在 `EditorHandle.diagnostics`）。
- **`undo`/`redo` 同样 `*revision += 1`**（否则撤销后 pending 不更新）。
- `rename_node` 触发 `StimulusConfig` 键迁移（FR-CG-16）；Submodule 改名是前缀递归迁移。
- `remove_node` 触发级联删除；对 Submodule 实例不删子图（OQ-15）；同时将该实例的 `InstancePath` 加入 `removed_instance_keys`（见 §7.1 `RemoveNode.added_removed_key`）。
- `set_params` 对 `Dff` 执行归一化与位宽校验；不合法报 `DffParamsInvalid`。对 `Lut` 检查真值表是否含 X；含 X 报 `LutXTableUnsupported`。对 `Bram` 要求 depth / width 均非零，对 `Dsp` 要求 width 非零；参数类别必须与节点类别匹配，并按 §7.10 的完整端口契约重建与校验，非法参数或端口报 `ParamInvalid`。
- **`update_node` 是名称与参数的原子编辑入口**：先完成重名 / 激励迁移冲突检查与参数准备，再以单个 `UpdateNode` 命令提交；增量校验出现 Error 时整条回滚，包括名称、参数、端口、被移除连线、`next_port_id` 与 `StimulusConfig` 键迁移，且不推进 revision、不进入历史。名字未变时退化为 `set_params`，单独 `rename_node` / `set_params` 的公开语义不变。属性面板的一次「应用」只调用此入口。
- `add_node` 对 `Clock/Reset/Enable` 在子图报 `SourceNodeNotRoot`；root 第二个 primary 报 `PrimaryClockConflict`；root 边界非 Data 或保留名报 `ParamInvalid`。
- `recover_removed_key` 与 `clear_removed_key` 是 FR-GUI-24「恢复」/「清理」的唯一内核入口：两者都**只丢弃 `removed_instance_keys` 条目，不回填激励值**（值在删除时已随快照移除，§7.1 `RemoveNode.removed_stimulus_keys`）。「恢复」的准入 = 路径当前解析到的节点是 `NodeKind::Submodule` 且其 `SubmoduleRef.graph == key.graph`（§7.8 匹配口径），不满足报 `ParamInvalid` 并返回 `EditError::Diagnostic`；「清理」不做该前置。**不新增 `Change` 变体**：两者复用 `Change::StimulusSet { path }`，其 `incremental_scope` 是工程级、回落到全量 `check_project`，故条目移除后该路径不再出 `StimulusKeyOrphaned`（§9.2）。二者都是 `Command::DropRemovedKey { index, key }`：记 `Vec` 下标，undo 原位插回。
- `encapsulate` 将选中节点封装为子图（FR-GUI-18，阶段 2 的 T2-10 已交付）：选中的节点整体迁入新建子图 `child`，父图原位生成一个 `Submodule` 实例 `inst`（图名 / 实例名由调用方给，空名回落口径见 §7.7 多选与封装条）。**完全落在组内的连线随节点迁入且 `WireId` 不变**；穿越边界的连线保留在父图（同样 `WireId` 不变），只把组内那一端重写到 `inst` 的新端口，子图内自边界节点到原节点补一条连线。子图按需合成边界 `Input`/`Output`：命名取远端对应节点名（需求 §7.7 规则三 `boundary_port_name(node) = node.name`，撞名加 `_2`/`_3` 后缀），`PortKind` 继承被它接管的组内端口而不是重新推断（`Clock` 边界封装后仍是 `Clock`）。拒收三类：`ids` 为空、含未知 `NodeId`、含 `Input`/`Output`/`Clock`/`Reset`/`Enable`——封走边界或 root 源节点会留下悬空端口与漂移的 `StimulusConfig` 键。命令与快照见 §7.1 `Encapsulate`，GUI 侧的成组与入口见 §7.7，交付判据见 §13.4。
- **无 `commit` 方法**：pending 由 `EditorHandle` 通过 `revision` 与 `applied_revision` 比较推导。

**端口形状表（`port_specs` / `PortSpec`，T2-03 起公开）**：

```rust
pub struct PortSpec {
    pub name: String,
    pub direction: Direction,
    pub width: u32,
    pub kind: PortKind,
}

pub fn port_specs(
    graphs: &HashMap<GraphId, CircuitGraph>,
    kind: NodeKind,
    params: &PrimitiveParams,
) -> Vec<PortSpec>;
```

- **唯一定义处**：节点的端口名、方向、槽位顺序与默认位宽只由本函数给出，`add_node` / `set_params` / `instantiate_submodule` 与 `verilite-frontend` 的 `elaborate` 共用同一份；端口名仍按 §6.2.5 `naming::node_port_name` 生成，本函数不另立命名规则。这是 §6.2.2 `check_submodule_port` 能逐项比对的前提——两侧若各写一份形状表，校验就退化成自说自话。
- **取图集而非 `&Project`**：`Submodule` 的端口形状要看子图边界，而 `elaborate` 建图期间子图尚未并入 `Project`，故入参是**已完成子图**的图集。建图顺序因此是「先建子图、再建父图」，父图读到的图集不含半成品。
- **默认位宽可被调用方改写**：返回的是默认形状（如 `Slice` 的输入默认 `msb + 1` 位、`Dff` 的数据端口默认 1 位），调用方按实际信号位宽改写 `width` 字段；**名字、方向与槽位顺序不得改写**，否则 §6.2.5 的命名规则与 §6.2.2 的校验口径就断了。`elaborate` 只改 `width`。

#### 6.2.2 不变量校验（`validate`）

```rust
pub mod validate {
    // 全部诊断，不判定成败
    pub fn check_all(project: &Project) -> Vec<Diagnostic>;

    // 当且仅当存在 Severity::Error 时返回 Err；Err 的 Vec 携带本次全部诊断（含 Warning/Info）
    pub fn check(project: &Project) -> Result<(), Vec<Diagnostic>>;

    // 单次变更的全部诊断，不判定成败
    pub fn check_incremental_all(project: &Project, change: &Change) -> Vec<Diagnostic>;

    // 仅 Severity::Error 构成 Err；Warning/Info 不构成失败
    pub fn check_incremental(project: &Project, change: &Change) -> Result<(), Diagnostic>;

    // 画布高亮与 MultiDriver Warning 共用的冲突目的端口集合，按 (NodeId, PortId) 升序
    pub fn multi_driven_ports(graph: &CircuitGraph) -> Vec<(NodeId, PortId)>;

    pub fn check_root_boundary(project: &Project, graph: GraphId, node: &Node) -> Result<(), Diagnostic>;
    pub fn check_submodule_port(project: &Project, parent: GraphId, node: &Node) -> Result<(), Diagnostic>;
}
```

| 校验项 | `DiagCode` | 严重级 | 处置 |
|---|---|---|---|
| 源节点位置（Clock/Reset/Enable 只在 root） | `SourceNodeNotRoot` | Error | 拒绝 |
| root primary 唯一 | `PrimaryClockConflict` | Error | 拒绝 |
| root 边界 `port_kind` 必须为 Data | `ParamInvalid` | Error | 拒绝 |
| root 边界名不得使用保留名集 | `ParamInvalid` | Error | 拒绝 |
| Submodule 端口 PortKind 与子图边界一致（算法见需求 §4.6.11） | `ParamInvalid` | Error | 拒绝 |
| 子图被引用时删除 | `SubgraphReferenced` | Error | 拒绝；诊断含引用位置 |
| LUT 真值表含 X | `LutXTableUnsupported` | Error | 拒绝 |
| DFF 参数归一化（init/reset_value/edge/enable） | `DffParamsInvalid` | Error | 拒绝 |
| DFF init/reset_value 位宽 ≠ 数据位宽 | `DffParamsInvalid` | Error | 拒绝 |
| DFF `enable=true` 但无 Enable 源驱动（阶段 1a） | `ParamInvalid` | Error | 拒绝 |
| Bram / DSP 参数与节点类别错配，或 depth / width 为零 | `ParamInvalid` | Error | 拒绝 |
| Bram / DSP 端口数量、顺序、归属、名称、方向、位宽或 PortKind 不符合行为契约 | `ParamInvalid` | Error | 拒绝 |
| 连线位宽不匹配 | `WidthMismatch` | Error | 拒绝 |
| `InstancePath` 含禁用字符或键冲突 | `ParamInvalid` | Error | 拒绝 |
| `next_*_id` 单调递增 | `Other` | Error | 拒绝 |
| `name` 图内唯一、`CircuitGraph.name` Project 内唯一 | `Other` | Error | 拒绝 |
| 多驱动（编辑期，P1/阶段 2） | `MultiDriver` | Warning | 不阻止连接；GUI 高亮 |
| `InstancePath` 与 `StimulusConfig` 一致性 | `StimulusKeyOrphaned` | Info | 不拒绝；加载与编辑期提示 |

**语义**：

- `check_all` 返回全部诊断（含 Warning/Info），**不判定成败**；加载与导入路径调它，结果随 `LoadedProject.diagnostics` 返回（成功）或 `LoadError::InvalidProject` / `ImportError::Validate` 携带（失败），由 **app** 汇入 `DiagnosticSink`；core/frontend 不直接访问 Sink。
- `check` = `check_all` 的 Error 过滤包装：**当且仅当存在 `Severity::Error` 时返回 `Err`**，`Err` 的 `Vec` 携带本次全部诊断（含 Warning/Info）；只有 Warning/Info 时返回 `Ok(())`。
- `check_incremental_all` 返回单次变更的全部诊断，**不判定成败**；编辑路径调它，结果由 `GraphEditor` 暂存到 `diagnostics`，最终由 `EditorHandle::take_diagnostics` 取走汇入 Sink。
- `check_incremental` 是 `check_incremental_all` 的 Error 过滤包装：仅 `Severity::Error` 构成 `Err`。
- `multi_driven_ports` 按每条 `Wire.to` 的目的端口计数，同一 `(NodeId, PortId)` 收到多于一根线即进入冲突集合，结果按元组升序；它不判方向、不判端口是否存在，畸形端点仍由 `check_wire` 另报 Error。`check_graph` 对集合中的每个端口恰发一条 `MultiDriver` Warning，画布每帧用同一集合决定高亮，故模型诊断与视觉判定不会漂移。连线变化触发受影响图的全图复检，因此一次编辑会重报该图当前已有的全部冲突端口，而不是只报本次新增的端口。
- 表中「处置」列**以「拒绝」开头**当且仅当严重级为 `Error`；「不阻止连接」「不拒绝」均不以「拒绝」开头，只产生 Warning/Info，**不得进入 `Err` 判定**。

#### 6.2.3 降级（`lower_to_flat` + `clock_boundary_warnings`）

```rust
pub fn lower_to_flat(project: &Project, root: GraphId) -> Result<FlatNetlist, LowerError>;

// Clock 边界未连接不作为 LowerError；改为纯查询
pub fn clock_boundary_warnings(netlist: &FlatNetlist) -> Vec<Diagnostic>;
```

**语义**：

- 深度优先展开，生成 `FlatNode`、`Signal`、`drivers`。
- 解析 `Project.stimulus` 按 `InstancePath` 填入；`removed_instance_keys` 中无匹配实例条目不填入。
- **Clock 边界未连接：降级成功**；`clock_boundary_warnings` 返回 `ClockBoundaryUnconnected` Warning 列表；sim 层对该实例 DFF 按「clk 恒 Z→X，DFF 保持」处理（FR-SIM-12、OQ-59）。
- 层次成环：`LowerError::CycleDetected`。

#### 6.2.4 `Project` 加载/保存

```rust
pub struct LoadedProject {
    pub project: Project,
    pub diagnostics: Vec<Diagnostic>,   // check_all 全量结果，含 Warning/Info
}

impl Project {
    pub fn to_json(&self) -> Result<String, serde_json::Error>;
    pub fn from_json(s: &str) -> Result<LoadedProject, LoadError>;
    pub fn current_version() -> u32;
}
```

序列化约定见 §10.1.1。

**语义**：

- `from_json` 成功时返回 `LoadedProject`：`diagnostics` 是 `check_all` 全量结果，**必须由调用方（app）汇入 `DiagnosticSink`**；core 不直接访问 Sink。
- 仅当 `diagnostics` 中含 `Severity::Error` 时返回 `Err(LoadError::InvalidProject(diagnostics))`；**`Err` 分支的诊断同样由 app 汇入 Sink**。
- `from_json` 的 `LoadError::Json` / `LoadError::VersionMismatch` 变体**不自带 `Vec<Diagnostic>`**，由 app 按 §9.3「app 转换」条转为 `Diagnostic` 后 push。
- `to_json` 不做校验，只序列化。

#### 6.2.5 端口命名（`naming`）

```rust
pub mod naming {
    pub fn node_port_name(kind: NodeKind, direction: Direction, index: u8) -> String;
    pub fn root_source_port_name(node: &Node, nth: u32) -> String;
    pub fn boundary_port_name(node: &Node) -> &str;
    pub fn is_reserved(name: &str) -> bool;
    pub fn emission_order(project: &Project, graph: GraphId) -> Vec<NodeId>;
}
```

实现与三套规则对应见 §7.4。

#### 6.2.6 `CommandHistory`

```rust
pub struct CommandHistory {
    undo: VecDeque<Box<dyn Command>>,
    redo: VecDeque<Box<dyn Command>>,
    max_depth: usize,   // 100
}

impl CommandHistory {
    pub fn new(max_depth: usize) -> Self;
    pub fn push(&mut self, cmd: Box<dyn Command>);
    pub fn undo(&mut self, project: &mut Project) -> Result<(), EditError>;
    pub fn redo(&mut self, project: &mut Project) -> Result<(), EditError>;
    pub fn can_undo(&self) -> bool;
    pub fn can_redo(&self) -> bool;
    pub fn clear(&mut self);
    pub fn len(&self) -> usize;
}
```

**语义**：

- `push`：入 undo 队尾，**并清空 redo 栈**（新编辑使旧 redo 分支失效）；超 `max_depth` 时丢弃 **undo 队首**（最旧），不拒绝 push。
- `undo`：弹 undo 队尾 → `cmd.undo(project)` → 压入 redo 队尾；空栈返回 `Err(EditError::HistoryEmpty)`。
- `redo`：弹 redo 队尾 → `cmd.apply(project)` → 压回 undo 队尾；空栈返回 `Err(EditError::HistoryEmpty)`。
- `len()`：返回 **undo 栈深度**（不含 redo）；`can_undo`/`can_redo` 即对应栈非空。
- `clear()`：两栈皆清；由 `EditorHandle::discard` 调用。
- `revision` 自增不在本类型内：由 `GraphEditor::undo/redo` 执行（§6.2.1）。

#### 6.2.7 自动布局（`auto_layout`）

```rust
pub const LAYOUT_COLUMN_SPACING: f32 = 320.0;
pub const LAYOUT_ROW_SPACING: f32 = 160.0;

pub fn auto_layout(graph: &CircuitGraph) -> Vec<(NodeId, [f32; 2])>;
```

**语义**（需求 FR-CG-08；唯一调用点是 §6.4「`import` 的产物位置」条）：

- **纯函数、只读图**：入参 `&CircuitGraph`，返回按 `NodeId` 升序的位置表，**不写 `graph.layout`**——写入由调用方做。布局是呈现层数据、不参与仿真语义（§4.8），故**不进 `CommandHistory`**（§6.2.6）：导入走 `EditorHandle::open_project`，那里本就重建历史，导入产物没有「撤销到导入前」的语义。
- **槽位不是像素**：列 = `层号 × LAYOUT_COLUMN_SPACING`，行 = `(行序 − 该列中心) × LAYOUT_ROW_SPACING`，每列绕 `y = 0` 对称排开。间距按 snarl 默认节点盒的最宽情形留白；节点真实包围盒要到绘制帧才存在，无头判据量的是**槽位序号**而非渲染像素（无头验收方式与其局限见 §14.1 末段）。
- **分层三档退让，只在真出了环才多断一刀**：① 只断指向边界 `Input` 的入边——合法图里不该有，出现即按源节点处理，否则「`Input` 最左」立不住；② 再断指向 `Dff` 的入边，计数器与移位器的反馈环就长在这上面（§12.3 的 V3 `Dff.q → Add → Dff.d`、V4 `Dff.q → Concat → Slice → Dff.d`）；③ 断完仍有环（画布手画的组合环：展开不拒收、`check_all` 也不出 Error，仿真期由 §7.2 的 `delta_limit` 收口）时按节点号最小者先断，保证收敛。**走 ① 就够的图拿到完整拓扑层号，`Dff` 不会被强拉到源节点那一列**——实测 V5 的 `v5_reg_slice` 停在第 ① 档，其 `Dff` 落在第 1 列而非第 0 列。
- **`Output` 一律焊在最右列**：直通到边界的节点按拓扑只会落在很靠左的列，需求 FR-CG-08 要的是「最右」，故其层号取 `max(非 Output 层号) + 1`。`Input` 的入边恒不入分层表，故恒在第 0 列。
- **确定性**：待排集合按 `NodeId` 升序推进，同列内按前驱行号重心排序、重心相同再退回节点号，故同图两次调用逐条相同（判据 `importing_twice_gives_the_same_layout`）。自环与指向 `Input` 的边恒不入分层表。
- **无重叠**：列号由层号给出、同列行序互不相同，故返回表内每条位置互异。判据按位比 `f32::to_bits()`——`f32` 只有 `PartialEq`，不为测尺寸再造一层包装。
- **本版不动的东西**：`LayoutData` 的结构与 `collapsed` / `viewport` / `bookmarks` 三个字段（§4.8）、画布读位置的三处 `[0.0, 0.0]` 回落（§7.7「坐标系统」条）全部未改——本任务只新增一个纯函数与 `import` 里的一处调用。

### 6.3 `verilite-sim`

```rust
pub struct SimConfig {
    pub delta_limit: u32,        // 默认 1000
    pub history_capacity: usize, // 默认 10000 每信号
}

pub struct Simulator { /* ... */ }

impl Simulator {
    pub fn new(netlist: FlatNetlist, config: SimConfig) -> Result<Self, SimInitError>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;
    pub fn schedule_stimulus(&mut self, path: InstancePath, value: NodeStimulus);
    pub fn load_stimulus_vector(&mut self, vector: StimulusVector) -> Result<(), StimulusVectorError>;
    pub fn stimulus_vector_status(&self) -> Option<StimulusVectorStatus>;

    // 三个方法统一 Result；都可能返回 StepError
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;

    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn drain_events(&mut self) -> Vec<SimEvent>;
    pub fn drain_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError>;

    pub fn has_primary_clock(&self) -> bool;
    pub fn time(&self) -> TimeCursor;
}

pub struct StepOutcome {
    pub events: Vec<SimEvent>,
    pub diagnostics: Vec<Diagnostic>,
}

pub struct TimeCursor {
    pub tick: u64,
    pub cycle: Option<u64>,
    pub phase: Phase,
    pub delta: u32,
}

pub struct WaveSlice<'a> {
    pub changes: &'a [(u64, LogicVec)],
}

pub struct StimulusVectorStatus {
    pub base_tick: u64,
    pub end_tick: u64,
    pub total: usize,
    pub remaining: usize,
}
```

**语义**：

- `step_event`：推进一个事件；空队列是正常静止态，返回 `StepOutcome::empty()`（**不报 `DeltaLimitExceeded`**）；`DeltaLimitExceeded` 只在 delta 计数达上限时返回。
- `step_delta`：消费当前 tick 内剩余的 delta 层（含同 tick 的锚点，不推进 tick），直到当前 tick 不再有事件；同样 `Result`。
- `step_cycle`：推进一个主时钟周期（2 tick）；无主时钟 `Err(NoPrimaryClock)`。
- `rebuild`：按 `InstancePath` 匹配旧状态；**匹配上的 DFF 保留状态；匹配不上初始化为 X（不是 `init`）；运算/LUT/Const 保持参数；Input 的待生效值按新网表 `FlatNetlist.stimulus` 重新排队（排队值是激励的派生态，不携带旧内核队列）；Clock/Reset/Enable 从 `FlatNetlist.stimulus` 恢复**（需求 §4.6.2）。**结构校验（`init_check`）在任何改动之前**，与 `new` 同一组检查；失败 = `Err(RebuildError::IncompatibleNetlist)` 且旧状态一字未动。成功则**时间游标一格不回滚、波形历史整块清空、事件桶整块作废后以当前 tick 为重锚上升沿**——断点标记归 app（§5.7、§7.7）。
- `schedule_stimulus`：把 Input / Clock / Reset / Enable 激励排到下一个 tick，由既有事件循环按 §7.2 规则生效；它是手工激励的内核公开调度入口，`SimHandle` 尚无对应包装，也未接新的 GUI 操作。向量文件走 `load_stimulus_vector`，不复用它逐条排产。
- `load_stimulus_vector`：以当前 tick 为相对零点原子替换整份向量，旧序列及其未来事件一并删除；任何校验失败均不改变旧序列、调度队列与时间。`stimulus_vector_status` 返回加载基点、最后事件的绝对 tick、总条数与剩余事件数，未加载时为 `None`；完整语义见 §7.12。
- `run_reset_sequence`：按需求 §4.6.6 五步执行；返回 `Result<StepOutcome, StepError>`，步骤 3/5 的推进**走带 delta_limit 计数的内部推进**，超限立即 `Err(DeltaLimitExceeded)` 并保留状态。
- **`run_cycles` 不在内核接口**：由 app `SimHandle` 组合 `step_cycle`/`step_delta` 实现（FR-SIM-05）。
- **`run_reset_sequence` 是设计侧对 FR-SIM-05 接口枚举的扩展**：复位序列第 1 步 `write_init` 是内核私有操作，公共 `step_*` 无法组合，故必须留在内核（与 `run_cycles` 相反）。需求 FR-SIM-05 描述列尚未列入该方法，**待需求侧登记**；在此之前以本节 + 需求 §4.6.6 五步为实现依据。
- **`StepOutcome.diagnostics` 是本次步进的诊断副本（只读视图）；累积队列由 `drain_diagnostics` 取走。app 只 push `SimHandle::take_diagnostics` 的结果，不重复 push `StepOutcome.diagnostics`。**

### 6.4 `verilite-frontend`

```rust
pub fn import(path: &Path) -> Result<LoadedProject, ImportError>;

pub enum ImportError {
    Io(std::io::Error),
    Parse(Vec<Diagnostic>),
    Elaborate(Vec<Diagnostic>),
    Validate(Vec<Diagnostic>),   // 仅当含 Severity::Error 时返回
}
```

**`import` 的产物位置（T2-08 已交付）**：`check_all` 通过后、返回之前，`import` 逐图调 §6.2.7 `auto_layout` 并把结果写入 `graph.layout.positions`（需求 FR-CG-08 的落点即在此）。**失败侧不写**：含 `Severity::Error` 时整次拒收、调用方的 `Project` 一字不改（FR-VF-01），布局因此只随成功产物产生。每张图各自从第 0 列起算——子图不是父图的一部分，跨图对齐不在本任务口径内。

**P0 公共接口只有 `import`**（对外承诺不变）。原计划由 `infer` 模块承载的 `InferredPort`/`infer_*` **不再单设**：T2-05 的端口推断落在 `elaborate` 内（口径见 §7.6「子图边界 PortKind 推断」条）。**理由**：推断要读建图期的线网驱动表（Output 纯直通判定）与 `always` 映射时收集的用法证据，两者都是 `elaborate` 的私有中间态；抽成独立模块要么把这些中间态公开、要么在 `Project` 上二次重建证据，两条都比就地推断更脆。`InferredPort`/`infer_*` 在需求与本文件里**从未给出签名或字段定义**，只是占位名，且本条原文即写明「P0 签名不引用」，故取消它不改任何对外承诺。

**阶段 2 的在途接口（T2-02 交付，T2-07 已收口）**：`parse` 与其配套类型曾在阶段 2 公开，供 §5.2 的 `elaborate` 与集成测试使用；`import` 交付后已收口——不改变上一条对外承诺。

```rust
pub fn parse(source: &Source) -> Result<Ast, Vec<Diagnostic>>;
```

- **模块划分**：`ast`（语法树：只有形状，不含推断结论）、`lex`（词法）、`span`（`Source` 与 `Span`）、`parse`（`lex` + 递归下降）、`elaborate`（`Ast` → `Project`，T2-03 / T2-04 / T2-05 / T2-06 已交付，端口推断与 Resize 插入含在内）。`Ast` 落点是 `ast`：语法树先于端口推断存在。**不设 `infer` 模块**，理由见上「P0 公共接口只有 `import`」条。
- **收口时点（T2-07 已交付）**：`parse` / `elaborate` / `instance_paths` 与上述五个模块已降为 crate 内可见，对外只剩 `import`、`ImportError` 与 `pub use verilite_core::LoadedProject;` 的再导出（调用方取返回类型不必再直接依赖 core）。**收口抽掉的隐含前提不是可见性而是测试布局**——「集成测试能用 `verilite_frontend::parse`」随之不成立，故 `verilite-frontend/tests/parse.rs` 与 `tests/elaborate.rs` 两份判据测试内移为 `src/parse_tests.rs`、`src/elaborate_tests.rs`（宿主文件里 `#[cfg(test)] #[path = "…"] mod tests;`），文件名与内容逐字保留（git 认成 rename）、只改 crate 内路径前缀；frontend 的判据由此从「集成」变「单元」、套件数净减 2。收口同时逼出一次死代码清理：`Ident::new` / `Span::join` 全仓零引用即删除，`Dir::Inout` 永不被构造故删变体，`instance_paths` 与其私有 `walk` 只被内移的层次判据使用故降 `#[cfg(test)]`——留着 `pub` 就等于没收口。
- **P0 一次只报第一条**：解析在首个失败点停止，不做错误恢复、不跳过续扫，故失败时诊断向量的长度恒为 1。
- **定位必填**：`Diagnostic.source` 一律填 `SourceLoc`，`message` 内嵌「（文件:行:列）」并在其后附该偏移所在行的原文。解析期只携带字节偏移，偏移→行 / 列由 `Source` 构造时一次算好的行首偏移表现算，避免每条诊断重扫全文。
- **两个 `DiagCode` 的划分口径**：**不是合法 Verilog**（期望 token 不匹配、缺 `;`、非法字符、注释未闭合、空文件）才是 `ParseError`；**合法 Verilog 但不在导入子集内**一律 `UnsupportedSyntax`。两者同为 Error、生产者同为 frontend::parse，与 §9.2 一致。
- **拒收即报错，不静默降级**：子集外的构造一律出一条诊断并写明需求出处，不映射为近似节点（需求 FR-VF-01 的「零新增 IR」反向保证边界与样例集一对一）。

**阶段 2 的在途接口（T2-03 交付，T2-04 / T2-05 / T2-06 续写，T2-07 已收口）**：`elaborate` 与 `instance_paths` 同 `parse` 一样曾在阶段 2 公开，供 `import` 与集成测试使用，收口情况见上一条。

```rust
pub fn elaborate(ast: &Ast, source: &Source) -> Result<Project, Vec<Diagnostic>>;
pub fn instance_paths(project: &Project) -> Vec<(InstancePath, GraphId)>;
```

- **失败只带第一条**：与 `parse` 同口径——展开在首个失败点停止，不做错误恢复、不跳过续扫，故 `Err` 的诊断向量长度恒为 1。`ImportError::Elaborate(Vec<Diagnostic>)` 因此在本阶段只装一条，`import` 落地后也不改这个长度口径。
- **`source` 只用于定位**：`Ast` 的 `Span` 只带字节偏移，`elaborate` 自身不读文件；`Source` 提供偏移→行 / 列与该行原文，诊断的 `source` 字段与 message 内嵌格式与 `parse` 逐字相同（见上「定位必填」条）。
- **`instance_paths` 的路径口径**：从 `project.root` 深度优先遍历，只列 `NodeKind::Submodule` 节点，路径是各级 `Node.name` 链（root 层节点即单段路径），与 §6.2.3 `lower_to_flat` 的 `InstancePath` 同源；同层按 `NodeId` 升序，遇已在栈上的子图即跳过（不报环，环在展开期已拒收）。**实例路径是降级后叶子路径的前缀**：`lower_to_flat` 给每个非 Submodule 叶子节点的路径是「实例路径 + 该节点名」，故两者可直接按前缀对齐。
- **本阶段不产出的东西**：**自动布局自 T2-08 起已交付**（口径见 §6.2.7，`import` 侧的调用点见本节「`import` 的产物位置」条），布局仍不进撤销栈。**`Resize` 自 T2-06 起插入**（口径见 §7.6「宽度适配与 Resize 插入」条）。**边界 `PortKind` 自 T2-05 起不再一律 `Data`**：root 边界仍恒 `Data`（三类源已是源节点、不再是边界），子图边界按用法推断（口径见 §7.6「子图边界 PortKind 推断」条），父图 `Submodule` 端口随子图边界同步。子图边界推断出的 Clock/Reset **不写激励**——其值来自父图连线（需求 §4.6.9 的「纯连接」语义），`stimulus` 仍只含 root 源节点。**`Project.stimulus` 自 T2-04 起不再为空**：root 的保留名输入端口已识别为源节点并写入激励默认值（口径见 §7.6「root 端口名识别与 primary 置位」条），但 `inputs` 仍为空——Input 的待生效值属需求 §4.6.1 的编辑期语义，导入侧不猜初值。详见 §7.6「展开口径」末条。

**语义**：

- 成功时返回 `LoadedProject`：`diagnostics` 是 `check_all` 全量结果，**必须由调用方（app）汇入 `DiagnosticSink`**；frontend 不直接访问 Sink。
- 仅当 `diagnostics` 中含 `Severity::Error` 时返回 `Err(ImportError::Validate(diagnostics))`；**`Err` 分支的诊断同样由 app 汇入 Sink**。
- `ImportError::Io` 变体**不自带 `Vec<Diagnostic>`**，由 app 按 §9.3「app 转换」条转为 `Diagnostic` 后 push；`ImportError::Parse` / `ImportError::Elaborate` / `ImportError::Validate` 自带 `Vec<Diagnostic>`，由 app 直接汇入 Sink，不重复转换。

### 6.5 `verilite-emit`

```rust
pub fn emit(project: &Project, graph: GraphId) -> Result<String, EmitError>;

pub enum EmitError {
    UnknownGraph(GraphId),
    ParamInvalid { node: NodeId, reason: String },
    EnableBoundaryUnsupported { path: InstancePath },
    LutXTableUnsupported { node: NodeId },
}
```

**桌面导出入口（已交付）**：`verilite_app::bridge::export_verilog_file(&Project, GraphId, &str, &mut DiagnosticSink) -> bool` 以调用方传入的当前图为目标调用 `emit`，顶栏提供独立路径框与「导出 Verilog」按钮。空路径与写文件失败报 `Other`；`EmitError` 按 §6.7 映射，不写目标文件。该入口不要求先「应用修改」，不访问 `SimHandle`，不修改 `Project`、revision、applied snapshot 或仿真状态。

**Async-Reset Dff 边界**：导出可读、回读报错（由 frontend 产生 `ImportError::Validate` 携带 `ParamInvalid`，**不产生 `EmitError`**）；**不计入 FR-CG-06 互逆范围**（OQ-83）。该规则与 §7.4 一致。

### 6.6 `verilite-app` 与内核交互契约

```rust
pub const DEFAULT_RUN_CYCLES_MAX: u64 = 1_000_000;  // 需求 FR-GUI-09「运行 N」上限
pub const DEFAULT_FRAME_BUDGET: u32 = 256;          // §7.7 的每帧预算 M

pub struct SimHandle {
    sim: Simulator,
    run_cycles_max: u64,   // 默认取 DEFAULT_RUN_CYCLES_MAX（app 配置，等于需求 FR-GUI-09 的「运行 N」上限 10^6）
    frame_budget: u32,     // 默认取 DEFAULT_FRAME_BUDGET（§7.7 的每帧预算 M，单位 = 一次 `step_*` 调用）
    pending_remaining: Option<u64>,  // 分片续跑剩余步数
}

impl SimHandle {
    pub fn new(netlist: FlatNetlist, config: SimConfig, run_cycles_max: u64, frame_budget: u32) -> Result<Self, SimInitError>;
    pub fn step_event(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError>;
    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError>;
    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError>;
    pub fn advance_run(&mut self) -> Result<StepOutcome, StepError>;
    pub fn pending_cycles(&self) -> Option<u64>;
    pub fn query_signal(&self, id: SignalId) -> &LogicVec;
    pub fn query_waveform(&self, id: SignalId) -> WaveSlice<'_>;
    pub fn take_events(&mut self) -> Vec<SimEvent>;
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;
    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError>;   // 转内核 `Simulator::rebuild`：换网表但保留状态；失败时句柄不变（§5.7）
    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError>;
    pub fn load_stimulus_vector(&mut self, vector: StimulusVector) -> Result<(), StimulusVectorError>;
    pub fn stimulus_vector_status(&self) -> Option<StimulusVectorStatus>;
    pub fn has_primary_clock(&self) -> bool;
    pub fn time(&self) -> TimeCursor;
}

/// §6.7 的 `StepError` → `DiagCode` 映射在 app 侧的落地入口。
pub fn step_error_diagnostic(e: &StepError) -> Diagnostic;

pub struct EditorHandle {
    project: Project,
    history: CommandHistory,
    revision: u64,
    applied_revision: u64,
    applied_snapshot: Project,   // mark_applied() 时保存；discard() 恢复
    diagnostics: Vec<Diagnostic>, // GraphEditor 暂存（含 Error）；take_diagnostics 取走
}

impl EditorHandle {
    pub fn new(project: Project) -> Self;   // revision = applied_revision = 0；applied_snapshot = project.clone()；history = CommandHistory::new(100)；diagnostics = vec![]
    pub fn editor(&mut self) -> GraphEditor<'_>;
    pub fn project(&self) -> &Project;
    pub fn is_pending(&self) -> bool;            // revision != applied_revision
    pub fn revision(&self) -> u64;
    pub fn applied_revision(&self) -> u64;
    pub fn apply(&mut self) -> Result<FlatNetlist, ApplyError>;   // 只降级出网表，不提交；提交动作是 `mark_applied()`，由 app 在 rebuild 成功后调用
    pub fn mark_applied(&mut self);       // applied_snapshot = project.clone(); applied_revision = revision
    pub fn discard(&mut self);             // 恢复 applied_snapshot + 清 history + revision = applied_revision + 清 diagnostics
    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic>;   // 每帧由 app 取走，汇入 DiagnosticSink
}
```

**约束**：

- GUI 只通过 `SimHandle`/`EditorHandle` 与内核交互。
- **`run_cycles` 只在 `SimHandle`**（app 层组合语义）；准入、分片与剩余计数的完整契约见本节末「`run_cycles` 的准入与分片契约」，帧预算 M 的 UI 侧描述在 §7.7。
- **`pending` 唯一归属 `EditorHandle`**：`revision != applied_revision`。
- **`discard` 语义**：恢复 `applied_snapshot` + 清空 history + `revision = applied_revision` + 清空 `diagnostics`；内存代价是每次提交一份 `Project` 克隆，计入 B5。**UI 入口是控制栏的「丢弃修改」**，只在 pending 时可用（§7.7）；它只回退编辑这一侧——句柄、仿真时间与波形标记都不归它动。
- **「应用修改」= 降级 → 延续 → 提交三步**：`apply()` 只降级，`SimHandle::rebuild` 成功才 `mark_applied()`；任一步失败都不提交，旧句柄继续跑旧网表、`pending` 留在顶栏（§5.7、§9.3）。
- **启动即非 pending**：`new` 后 `is_pending() == false`；`applied_snapshot` 初值必须是传入 `project` 的克隆，否则首次 `discard()` 会清空已加载项目。
- **编辑期诊断回传通道**：`GraphEditor` 借用 `EditorHandle.diagnostics`，把每次 `check_incremental_all` 的结果（含 Error）追加；app 每帧调 `take_diagnostics()` 取走并汇入 `DiagnosticSink`；**app 不再单独 push `EditError::Diagnostic`**。
- **仿真诊断回传通道**：app 每帧调 `SimHandle::take_diagnostics()` 汇入 Sink；**不重复 push `StepOutcome.diagnostics`**。
- `EditorHandle` 不转发 `StepError`；`StepError` 由 app 转 `Diagnostic` 并暂停仿真。

**`run_cycles` 的准入与分片契约**：

- **计量单位是步数**：`n` 与 `pending_remaining` 计的都是**步**，一步 = 一次 `step_*` 调用——有主时钟时一步 = 一个周期（`step_cycle`），无主时钟时一步 = 一次 `step_delta`（消费当前 tick 剩余 delta 层，需求 FR-GUI-09「运行 N = N 次 `step_delta`」）。`frame_budget`（M）同为此单位，故 `min(M, remaining)` 两侧可直接比较。
- **准入判定先于任何推进**：`run_cycles(n)` 第一步比 `n > run_cycles_max`；判定只在 `SimHandle`，内核无此概念（§6.3）。`run_cycles_max` 即需求 FR-GUI-09 的「运行 N」上限 10^6，**UI 输入框之外还须有这层机械 enforcement**，否则程序化调用可绕过输入约束。
- **超上限 → 整次请求拒绝**：`Err(StepError::RunCyclesLimitExceeded { requested: n, max: run_cycles_max })`。**不钳制**——把 n 悄悄改成 max 会使 GUI 显示的「运行 N」与实际推进步数不符。口径与 `DeltaLimitExceeded` 同构：超限即 `Err`，不把超限的那一步落到网上（§6.3、§7.2）。
- **拒绝是无副作用的**：不推进任何一步、不改 `tick` 与网表状态、不产生 `StepOutcome`，且**不改 `pending_remaining`**——已在续跑中的分片不会因一次被拒的请求被打断或清零。错误按 §6.7 转 `Other` / Error 诊断，汇入路径同 §9.3 的 `StepError` 条。
- **上限不累计**：判定只看**本次请求**的 n，历史已推进步数与既有 `pending_remaining` 都不参与；因准入先于置位，`pending_remaining` 恒 ≤ `run_cycles_max`。
- **通过准入后**：按 `has_primary_clock()` 选定 `step_cycle` / `step_delta`（选线本身不会撞上 `NoPrimaryClock`——无主时钟走 `step_delta`；该错只可能由 `step_cycle` 产生，故**主时钟存在但被激励停着**时，分片第一步仍会撞上它并按下条终止本次运行，需求 §4.6.5 的空转不算周期口径由此保持），把 `pending_remaining` 置为 `Some(n)`——**取代**上一次未跑完的剩余，不与其相加——再推进本帧的 `min(frame_budget, n)` 步并返回其 `StepOutcome`；剩余步数由 `pending_cycles()` 只读暴露。
- **跨帧续跑入口是 `advance_run()`**：app 每帧调用一次，内部推进 `min(frame_budget, remaining)` 步；`remaining` 归零时把 `pending_remaining` 置 `None`；**没有进行中的运行（`pending_remaining == None`）时返回 `Ok(StepOutcome::empty())` 且不报错**——「暂停即停」即 GUI 停止调用即停止推进，无需取消接口。
- **`n == 0`**：不进入分片，`pending_remaining` 置 `None`，返回 `StepOutcome::empty()`（静止态口径同 §6.3 的 `step_event`）。
- **运行中出错即终止本次运行**：`run_cycles` 或 `advance_run` 内某一步返回 `StepError`（`NoPrimaryClock` / `DeltaLimitExceeded`）时立即上抛该错误，并把 `pending_remaining` 置 `None`；**已推进的步与网表状态保留**（§9.4），不自动续跑。

**落地补充（T1a-06）**：

- 一帧内多步的 `StepOutcome` **按步序合并**——`events` 与 `diagnostics` 逐串 append，步序即 §7.2 的确定性顺序，合并段不重排。
- `take_events` / `take_diagnostics` 转发内核两个队列的 drain 语义（取走即清空）；`query_signal` 对未登记 ID 返回空向量而不 panic，`query_waveform` 同理由内核侧兜底。
- §6.7 的 `StepError` → `DiagCode` 映射由 `step_error_diagnostic` 单点实现，`DeltaLimitExceeded` 取 `DeltaLimit`、其余两变体取 `Other`，均为 Error；调用方据此暂停仿真，无需自己匹配变体。
- `run_cycles_max` / `frame_budget` 的默认值以 `DEFAULT_RUN_CYCLES_MAX` / `DEFAULT_FRAME_BUDGET` 两个常量给出，GUI 的 N 输入上限与控制栏预算都取它们，不在 UI 侧另写字面量。

### 6.7 错误类型与 `DiagCode` 映射

本表**必须覆盖所有错误枚举的全部变体**。

| 错误类型 | 变体 | 触发点 | `DiagCode` | 严重级 |
|---|---|---|---|---|
| `EditError` | `Diagnostic` | 编辑 API 校验失败（只作失败信号，携带**首条** `Severity::Error`；全量诊断在 `EditorHandle.diagnostics`） | 携带原 `DiagCode` | Error |
| `EditError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `EditError` | `UnknownNode` | 引用不存在节点 | `Other` | Error |
| `EditError` | `UnknownWire` | 引用不存在连线 | `Other` | Error |
| `EditError` | `HistoryEmpty` | undo/redo 边界 | `Other` | Info |
| `LoadError` | `Json` | JSON 解析失败 | `ParseError` | Error |
| `LoadError` | `VersionMismatch` | 版本不匹配 | `VersionMismatch` | Error |
| `LoadError` | `InvalidProject` | 加载校验失败（含 Error） | 携带原 `DiagCode` | Error |
| `LowerError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `LowerError` | `CycleDetected` | 层次成环 | `Other` | Error |
| `LowerError` | `InvalidGraph` | 降级校验失败 | 携带原 `DiagCode` | Error |
| `SimInitError` | `NoNodes` | 空网表 | `Other` | Error |
| `SimInitError` | `DuplicateSignal` | 信号 ID 冲突 | `Other` | Error |
| `StepError` | `NoPrimaryClock` | 无主时钟调 `step_cycle` | `Other` | Error（GUI 提示改用 `step_event`） |
| `StepError` | `DeltaLimitExceeded` | delta 超限 | `DeltaLimit` | Error；**暂停仿真** |
| `StepError` | `RunCyclesLimitExceeded` | app `SimHandle::run_cycles` 准入判定 `n > run_cycles_max`（整次请求拒绝，§6.6） | `Other` | Error；**暂停仿真** |
| `RebuildError` | `IncompatibleNetlist` | 新网表不兼容（含向量目标不兼容） | `Other` | Error |
| `StimulusVectorError` | `NoEvents` | 空向量 | `ParamInvalid` | Error |
| `StimulusVectorError` | `TickOverflow` | 相对 tick 加到当前 tick 后溢出 `u64` | `ParamInvalid` | Error |
| `StimulusVectorError` | `InvalidTarget` | 路径不可解析、目标不是 Input 或位宽不匹配 | `ParamInvalid` | Error |
| `StimulusVectorError` | `DuplicateEvent` | 同一 tick 重复写同一路径 | `ParamInvalid` | Error |
| `ApplyError` | `Lower` | `lower_to_flat` 失败 | 同 `LowerError` | Error |
| `ApplyError` | `Rebuild` | `rebuild` 失败 | 同 `RebuildError` | Error |
| `ImportError` | `Io` | 文件读取失败 | `Other` | Error |
| `ImportError` | `Parse` | 解析失败 | `ParseError` / `UnsupportedSyntax` | Error |
| `ImportError` | `Elaborate` | 展开失败 | 携带原 `DiagCode`（`elaborate` 自带诊断，按 §6.4「三类自带」由 app 直接汇入、不规定 code；实测给出的是 `ParamInvalid`） | Error |
| `ImportError` | `Validate` | 导入校验失败（含 Error）/ Async-Reset Dff 回读 | 携带原 `DiagCode`（Async-Reset 回读为 `ParamInvalid`） | Error |
| `EmitError` | `UnknownGraph` | 引用不存在图 | `Other` | Error |
| `EmitError` | `ParamInvalid` | PortKind 不可推断 | `ParamInvalid` | Error |
| `EmitError` | `EnableBoundaryUnsupported` | Enable 边界导入未交付 | `ParamInvalid` | Error |
| `EmitError` | `LutXTableUnsupported` | Lut 表含 X | `LutXTableUnsupported` | Error |

**约定**：

- `StepError` 一律由 app 转 `Diagnostic` 并暂停仿真。
- `LowerError` **不含** `ClockBoundaryUnconnected`。
- `UnknownPortKind` 为保留变体，P0 无生产者；PortKind 非法一律 `ParamInvalid`。
- `Other` 的严重级**按产生点定级**（本表逐行给出），不进入 §9.2 一致性校验。

### 6.8 Traits 与辅助类型

```rust
// verilite-core::netlist
pub trait Primitive {
    fn eval(&self, inputs: &[LogicVec]) -> Vec<LogicVec>;
    fn port_kinds(&self) -> (Vec<PortKind>, Vec<PortKind>);
}

// verilite-sim::eval
pub trait Evaluator {
    fn eval_node(&self, node: &FlatNode, inputs: &[LogicVec]) -> Vec<LogicVec>;
}

// verilite-core::editor
pub trait Command {
    fn apply(&self, project: &mut Project);
    fn undo(&self, project: &mut Project);
    fn changed_ids(&self) -> Vec<EntityRef>;
}

pub enum EntityRef { Node(NodeId), Wire(WireId), Port(PortId), Graph(GraphId) }

pub enum Change {
    NodeAdded { graph: GraphId, id: NodeId },
    NodeRemoved { graph: GraphId, id: NodeId },
    NodeRenamed { graph: GraphId, id: NodeId, new_name: String },
    ParamsSet { graph: GraphId, id: NodeId },
    NodeMoved { graph: GraphId, id: NodeId },
    WireAdded { graph: GraphId, id: WireId },
    WireRemoved { graph: GraphId, id: WireId },
    SubgraphCreated { graph: GraphId },
    SubgraphDeleted { graph: GraphId },
    SubmoduleInstantiated { parent: GraphId, id: NodeId },
    StimulusSet { path: InstancePath },
}

// verilite-app::diag
pub struct DiagnosticSink {
    capacity: usize,        // 10000
    items: VecDeque<Diagnostic>,
    dropped: u64,
}
impl DiagnosticSink {
    pub fn push(&mut self, d: Diagnostic);
    pub fn push_many(&mut self, ds: impl IntoIterator<Item = Diagnostic>);
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic>;
    pub fn dropped_count(&self) -> u64;
    pub fn clear(&mut self);
}
```

**约束**：

- `Primitive` 用于原语求值，新增原语不改调度循环（NFR-07）。
- `Evaluator` 由 sim 实现，core 不依赖 sim。
- `Command::undo` 必须保证严格等价。
- **`Change` 是 `Command` 去掉 undo 快照的轻量描述，只用于 `check_incremental_all` / `check_incremental`；`Command` 才携带快照。**

---

## 7. 关键子系统设计

### 7.1 图编辑与撤销/重做

**Command 变体**：`AddNode`、`RemoveNode`、`RenameNode`、`SetParams`、`UpdateNode`、`MoveNode`、`Connect`、`Disconnect`、`CreateSubgraph`、`DeleteSubgraph`、`InstantiateSubmodule`、`Encapsulate`、`SetStimulus`、`DropRemovedKey`。

三个载重变体的字段形态（散文，不是可直接编译的 Rust）：

```text
RemoveNode { graph, id, node_snapshot, removed_wires, removed_ports, removed_layout, removed_stimulus_keys, added_removed_key: Option<RemovedInstanceKey> }
DeleteSubgraph { graph, graph_snapshot, removed_instance_keys }
Encapsulate { parent, child, prev_parent, next_parent, next_child, prev_next_graph, migrated }
```

其余变体保持散文，实现时按需补字段。`Encapsulate` 的三份图快照**装箱**（`Box<CircuitGraph>`）：不装箱时 `EditCommand` 的最大变体按整图尺寸计，每条 `AddNode` 也跟着分配那么多（clippy `large_enum_variant`）。`migrated` 记激励键从父图旧实例路径到新实例路径的迁移，`prev_next_graph` 记 `Project::next_graph_id` 的原值——apply 后它恰等于 `child + 1`。

**历史**：`CommandHistory { undo, redo, max_depth: 100 }`（§6.2.6）。

**严格等价保证**：

- undo 时按原 ID 插回。
- 被删除对象（节点、连线、端口、LayoutData、StimulusConfig 键、`removed_instance_keys` 条目）保存完整快照。
- `RenameNode` 的 undo 反向迁移名称。
- **`UpdateNode` 的 undo 先恢复参数 / 端口 / 连线与 `next_port_id`，再恢复名称并反向迁移激励键**；redo 按同一快照恢复两侧。成功提交只占一个历史条目，失败提交不得留下任何部分状态。
- `DeleteSubgraph` 的 undo 恢复被级联清理的 `removed_instance_keys`（FR-CG-13）。
- **`RemoveNode` 删除 Submodule 实例时新增的 `removed_instance_keys` 条目必须记录在 `added_removed_key`，undo 时移除（§7.8）；删除非 Submodule 节点时为 `None`。**
- **`DropRemovedKey { index, key }`（§6.2.1 的「恢复」/「清理」）记 `Vec` 下标而非仅记 key**：undo 时 `insert(index, key)` 原位放回，否则同一路径多条不同 graph 的条目会因 push 到末尾而改变顺序，破坏严格等价。
- **`Encapsulate` 的正反两向都是「整图换入」而不是逐字段还原**：apply 插入 `next_child`、用 `next_parent` 覆盖父图、`next_graph_id` 置 `child + 1`、按 `migrated` 正向改写激励键；undo 摘掉 `child` 那张图、用 `prev_parent` 覆盖父图、`next_graph_id` 回 `prev_next_graph`、`migrated` 逆向回迁。两侧都是构造期算好的完整快照，故撤销一次封装后 `Project` 与封装前**全等**，判据断的是整份工程相等而不是「节点数看着对」；封装产物被 `Ctrl+Y` 重做回来时新子图仍拿回同一个 `GraphId`（计数器一起回退）。

**校验顺序**：构造 `Change` → `check_incremental_all(&Project, &Change)` → **全部诊断（含 Error）追加到 `diagnostics` 暂存** → 无 Error 时构造 `Command`、`apply`、`push`（清 redo 栈）、`*revision += 1`；含 Error 时返回 `EditError::Diagnostic` 作失败信号，不 apply。

### 7.2 事件驱动仿真内核

**调度器**：

```rust
struct Scheduler {
    buckets: BTreeMap<u64, Vec<BucketEvent>>,
}

enum BucketEvent {
    SignalChange { delta: u32, signal: SignalId, new: LogicVec },
    StimulusApply {
        path: InstancePath,
        value: NodeStimulus,
        sequence_id: Option<u64>,
        before_anchors: bool,
    },
    ClockEdge { clock: usize, generation: u64, phase: Phase },
    ResetAssert,
    ResetRelease,
}
```

**主循环骨架**：

```rust
fn step_event(&mut self) -> Result<StepOutcome, StepError> {
    let Some(ev) = self.scheduler.pop_earliest() else {
        // 空队列 = 正常静止态
        return Ok(StepOutcome::empty());
    };
    match ev {
        BucketEvent::SignalChange { delta, signal, .. } => {
            let new = self.resolve_net(signal);
            if let Some(old) = self.apply_signal_change(signal, new, EventKind::SignalChange) {
                self.propagate_downstream(signal, &old, delta);
            }
        }
        BucketEvent::StimulusApply { path, value, sequence_id, .. } => {
            if sequence_id.is_some() {
                self.consumed_vector_events.insert((self.time.tick, path.clone()));
            }
            self.apply_stimulus(path, value)
        }
        BucketEvent::ClockEdge { clock, generation, phase } => {
            self.apply_clock_edge(clock, generation, phase)?;
        }
        BucketEvent::ResetAssert  => self.on_reset_assert(),
        BucketEvent::ResetRelease => self.on_reset_release(),
    }
    self.drain_outcome()
}
```

**delta cycle**：同 tick 内按 `(delta, priority, rank, 插入序)` 升序；组合传播产生 `delta + 1`；`delta >= delta_limit` 返回 `DeltaLimitExceeded`。向量写入（`sequence_id: Some`、`before_anchors: true`）priority 为 0（两者须同时成立，单独 `before_anchors` 不构成向量写入），ClockEdge / ResetAssert / ResetRelease 与普通 `StimulusApply` 为 1，因此同一 tick 内向量先于所有锚点；同优先级再按 `rank`（主时钟上升沿 1、其它时钟沿 2、`SignalChange` 3、复位释放 4——`ResetRelease` 锚点与释放方向的 Reset 激励写入，其余锚点 0）与插入序确定。

**信号事件落地时重解析（T4-05 已交付）**：`SignalChange` 的 `new` 只是入队时的快照，不构成落地权威值；同 tick 的后续 Input 写入可能已改变该 net 的驱动，过期中间值还可能沿不同 delta 的组合链再次到达。因此每个信号事件弹出时都按当前驱动重新 `resolve_net(signal)`，只有与当前生效值不同才记变化并向下游传播。调度器仍按 `(delta, priority, rank, 插入序)` 确定性排序，不按 `(signal, delta)` 淘汰事件，也不为重排时钟或激励锚点。

**多时钟排产（D-09 已关闭，v1.24）**：`Simulator::clocks` 为每个 Clock 激励登记一条计划（实例路径、`node`、`half_ticks = period_cycles`、`running`、`primary`、下一条待排沿、代际）。所有 `running: true` 的计划都排产：`Simulator::new` 从 tick 0、`rebuild` 从当前 tick 令各时钟同相上升（重建时时钟重新播种为低电平，故恢复点后的第一条沿同样是上升沿），之后按各自 `half_ticks` 翻转。同一 tick 的多条沿按「主时钟在前、其余按实例路径字典序」入桶，并由调度键的 `rank` 保证主时钟上升沿先于同 tick 的其它沿（不依赖入桶先后）；主时钟上升沿先把当前 tick 的排队 Input 按节点 ID 升序提交并收敛组合逻辑，再驱动自己的 net，其余 Clock 的沿只驱动各自 net，不改 `time.cycle`。`time.cycle` 只在主时钟上升沿按 `tick / (2 * period_cycles)` 改写，无主时钟时保持 `None`。网表或运行时激励带多个 `primary`（非法输入）时，排序后只承认第一条，其余计划降为普通时钟：仍按各自周期翻转 net，但不提交排队 Input、不改 `time.cycle`，避免第二条计划按自己的周期改写周期计数。运行时改激励按实例路径原位更新计划并递增代际，桶里已具象化的旧沿按 `generation` 作废（不驱动 net、不改相位）；`running` 重新置真时，时钟 net 立即回到低电平（与 `rebuild` 播种同口径），再按新半周期起算第一条上升沿，停止时立即回 Z。`step_cycle` 仅按主时钟周期推进，窗口内其它 Clock 的沿照常消费；无运行中的主时钟仍报 `Err(NoPrimaryClock)`。

**主时钟推进**：`step_cycle` 按主时钟计划推进 `2 * period_cycles` tick；无主时钟 `Err(NoPrimaryClock)`。**同沿 Input 收敛（T2-12 已交付）**：上升沿先按节点 ID 升序提交当前 tick 的排队 Input，再用只弹 `SignalChange` 的调度口把**当前 tick** 的组合变化收敛到静止，最后才驱动时钟 net；因此 DFF 采样的是同沿输入经组合逻辑后的值，而不是提交前的 X。未来 tick 与 `ClockEdge` / `ResetAssert` / `ResetRelease` / `StimulusApply` 锚点保持原顺序；收敛超 `delta_limit` 时错误向上返回，不得吞掉。

**波形历史**：每信号 `VecDeque<(u64, LogicVec)>`，容量 `history_capacity`；`query_waveform` 返回切片视图。

**内核落地补充（T1a-02 已交付，阶段 1a）**：以下是 §7.2 骨架的可实施口径，实现见 `verilite-sim/src/simulator.rs` / `scheduler.rs` / `eval.rs`。

- **静止态判据**：`buckets` 与全部 Clock 计划的待排沿都为空才算静止；该状态下 `step_event` 返回 `Ok(StepOutcome::empty())`，不报 `DeltaLimitExceeded`（需求 §4.6.4）。
- **每个运行中 Clock 都排沿**：计划按「主时钟在前、其余按实例路径字典序」排序，`materialize_edges` 把不晚于最近待办时刻的沿逐条落成 `ClockEdge { clock, generation, phase }`；主时钟上升沿先提交排队 Input 并收敛当前 tick 的组合变化，其余沿只驱动自己的 net（§7.2「多时钟排产」）。停止的时钟不排沿，其 clk 恒 Z。
- **停止的主时钟不排沿**：`running: false` 时既不进初始化也不进 `step_cycle`（后者报 `NoPrimaryClock`）——需求 §4.6.5 规定 tick 由事件推进，无沿即无周期可推进。
- **delta 上限在弹出时判定**：弹出事件的 `delta >= delta_limit` 立即 `Err(DeltaLimitExceeded { tick })`，故超限事件不会被应用到 net 值上。
- **组合收敛判据**：源写入（时钟沿 / 激励 / 复位）立即落地并记事件；`propagate_downstream` 只把「解析结果 ≠ 当前生效值」的下游 net 以 `delta + 1` 排进同 tick 的桶，**同值即停**——这是 delta 不无限增长的原因，也是 `delta_limit` 只在真组合环上才触发的前提。
- **同沿 Input 只收敛信号事件**：`Scheduler::pop_signal_until(tick)` 在同一桶内按 `(delta, 插入序)` 找 `SignalChange`，锚点原样留桶；若没有信号事件也原样还回该桶，不能因一次空查删掉时钟沿。该口只服务上升沿提交 Input 后的当前 tick 窗口，不替代普通 `pop_until`。
- **初始化不发事件**：`Simulator::new` 只解析 net、写波形历史与诊断；事件语义是「一次变化」，初值是仿真的起点而非跳变（需求 §7.4）。
- **未交付原语必须可见**：求值未交付的驱动节点，其输出 net 按 X 解析，并按 `NodeKind` 各发一条 `DiagCode::Other` Warning，不得静默降级成 Z 或某个确定值；多驱动冲突按 net 各发一条 `DiagCode::MultiDriver` Warning，消息带驱动节点 ID 列表，`path` 取首个驱动节点的实例路径。按类别去重只覆盖一次初始化：`rebuild` 换网表后去重集合随旧网表清空，新网表里仍有同类未交付原语时重新各报一条，旧会话的告警不得掩盖新网表的可见性。
- **确定性排序**：`loads` 传播、`commit_pending_inputs` 的排队 Input、`reset_sources` 的复位源、复位序列步骤 1 的 DFF 初值写入（`dff_init_targets`）、初始化结构自检（`init_check`）的重复驱动信号、初始化「求值未交付」诊断的发出（`bootstrap`）均按 ID 升序处理；同一 tick 的时钟沿按「主时钟在前、其余按实例路径字典序」定序，出现多个 primary Clock 时按实例路径字典序取第一个作为周期计数与排队 Input 的主时钟——HashMap 的迭代顺序不得进入事件流（与 R-04 同源）。同 tick 的复位锚点按「置位先于主时钟上升沿、释放晚于所有时钟沿与组合变化」定序：释放所在 tick 的沿仍按复位有效处理，异步复位 `q` 保持复位值到下一个上升沿；该规则同时覆盖 `ResetAssert` / `ResetRelease` 锚点与面板写入的 Reset 激励，低有效与高有效按 `active_low` 同一口径判定。复位有效电平只认**直接驱动该 net 的 `Reset` 源**：`is_reset_asserted` 从该 net 的直接 drivers 中找首个 `Reset` 源并按运行时极性判定；组合逻辑或子图边界输入驱动的复位网络没有源极性可查，一律按**高有效**处理——低有效信号需先经反相器（如 `Not`）再接入 DFF 复位端，反相后的高电平才会被当作复位有效（PO 决策 A，DEC-11）。运行时 Reset 激励可改写 `active_low`：`Simulator` 维护各 Reset 源当前极性（建表时取自 `stimulus`，运行时由 `apply_stimulus` 更新），`is_reset_asserted` 与复位序列按当前极性判定，不回落建网表时的静态配置。仅改写 `active_low` 而 Reset 电平不变不是一次复位事件：异步 DFF 保持原状态，直到下一个时钟沿或复位序列按新极性动作（PO 决策 A，DEC-10）；复位序列的置位步在电平已处于有效值时也会刷新源负载、重新置位异步 DFF，使无主时钟图同样能把 `q` 拉回 `reset_value`（需求 §4.6.6）。
- **`StepOutcome` 是副本**：本次步进的 `events` / `diagnostics` 以复制方式返回，累积队列仍由 `drain_events` / `drain_diagnostics` 一次取走（§6.3 语义条），app 不得把两者叠加喂给 Sink。

**P1 运算落地补充（T1b-01 已交付，阶段 1b）**：9 种 P1 运算的求值口径按需求 §4.6.4 的位宽规则表，实现见 `verilite-sim/src/prim.rs`。

- **两操作数按较宽者对齐，缺口补 X**：位宽不匹配不静默截断，而是让「没对齐」留在读数上（与 §7.5 的 X 传播同一口径）。
- **`Mul` 只取目标位宽的低 N 位**：乘积高位不进输出 net；任一操作数含 X/Z 时输出全 X，不做位级部分求值。
- **移位量是任意位宽的数据端口**：`Shl` / `Shr` 的数据位宽 = 输出位宽；移位量含 X/Z 时输出全 X；移位量不小于目标位宽即全部移出，输出全 0；空出的位补 0，符号扩展不在本版范围。
- **比较类输出恒 1 bit**：`Eq` / `Neq` / `Lt` / `Le` / `Gt` / `Ge` 从高位扫到低位定序，任一操作数含 X/Z 即为未知；输出 net 若宽于 1 bit，只有最低位是确定值，其余补 X，不伪装成 0。
- **未交付仍然必须可见**：`ResizeMode::SignExtend` 排 P1（需求 §4.6.4）而本版不实现，与 `Submodule` 同样走上一条的「输出按 X 解析 + 按原语类别各发一条 Warning」口径，不得降级成确定值。BRAM / DSP 已由 T4-01 交付，按 §7.10 求值，不再走该分支。

**Clock 边界未连接**：由 `clock_boundary_warnings` 在降级后产出；sim 层对该实例 DFF 按「clk 恒 Z→X，DFF 保持」处理。

**复位序列**（按需求 §4.6.6 五步）：

```rust
fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError> {
    // 步骤 1：写入所有 DFF init
    for node in self.dff_nodes() { self.write_init(node); }
    // 步骤 2：置所有 Reset 源为有效电平
    for r in self.reset_sources() {
        let active = if r.active_low { Logic4::Zero } else { Logic4::One };
        self.drive_signal(r.signal, active);
    }
    // 步骤 3：有主时钟时推进 2 tick（带 delta_limit）
    if self.has_primary_clock() {
        self.advance_ticks_with_limit(2)?;
    }
    // 步骤 4：释放 Reset 源
    for r in self.reset_sources() {
        let inactive = if r.active_low { Logic4::One } else { Logic4::Zero };
        self.drive_signal(r.signal, inactive);
    }
    // 步骤 5：delta 收敛（带 delta_limit；超限立即 Err）
    self.converge_with_limit()?;
    Ok(self.drain_outcome())
}
```

**补充**：无主时钟时执行 1、2、4、5，跳过 3；异步复位立即生效，同步复位不生效；「复位」不重置 tick 计数；波形标记复位时刻为垂直参考线（app 层绘制）；**复位中 delta 超限 → `Err(DeltaLimitExceeded)` + 暂停仿真 + 诊断**。

### 7.3 图→网表降级

```
fn lower(project, root) -> Result<FlatNetlist, LowerError>:
    flat = FlatNetlist::new()
    visited = HashSet<GraphId>
    expand(project, root, [], flat, visited)?
    fill_stimulus(project, flat)
    return Ok(flat)

fn expand(project, graph_id, path, flat, visited) -> Result<(), LowerError>:
    if graph_id in visited: return Err(CycleDetected)
    visited.insert(graph_id)
    graph = project.graphs[graph_id]
    for node in graph.nodes:
        match node.kind:
            Submodule(ref) =>
                instance_path = path + [node.name]
                expand(project, ref.graph, instance_path, flat, visited)?
            _ =>
                flat_node = make_flat_node(node, graph, path)
                flat.nodes.insert(flat_node.id, flat_node)
                flat.instance_paths.insert(flat_node.id, path + [node.name])
    for wire in graph.wires:
        net = unify_net(flat, graph, wire, path)   // 同一段电气连接合成一个 SignalId
        flat.drivers[net].push(from_node)          // 驱动侧节点，§7.5 多驱动判据
        flat.loads[net].push(to_endpoint)          // 被驱动端口，传播入口
        flat.ends[from_endpoint] = net             // 驱动端点所在 net
        flat.ends[to_endpoint] = net             // 被驱动端点所在 net
    visited.remove(graph_id)
    Ok(())

fn fill_stimulus(project, flat):
    for (path, s) in project.stimulus.clock:
        if matches_instance(flat, path): flat.stimulus.insert(path, Clock(s))
    // 同 reset/enable/inputs
    for key in project.stimulus.removed_instance_keys:
        // 不填入；由 app 在加载时诊断
```

**关键决策**：子图实例化路径由 `Node.name` 链构成（`SubmoduleRef` 不含 `instance_name`）；`FlatNodeId`/`SignalId` 是降级分配的 `u32`；`Signal` 由 Wire 隐式生成，**同一段电气连接（一个源端口到多个宿端口）合并为一个 net**，否则 `drivers[net].len()` 恒为 1、多驱动永不成立；`drivers` 收集多驱动，`loads` / `ends` 收集传播入口与端点正查表（§4.6 连接索引）；**Clock 边界未连接不阻止降级**，由 `clock_boundary_warnings` 在降级后查询。

### 7.4 端口名与导出

**三套规则**（需求 §7.7 为规范）：

| 规则 | 用途 | 实现位置 |
|---|---|---|
| 规则一：节点端口名 | 图等价比较 | `core::naming::node_port_name` |
| 规则二：root 源节点模块端口名 | 导出 Verilog 顶层 `input` | `core::naming::root_source_port_name` + `emit::naming` |
| 规则三：边界模块端口名 | 导出 Verilog 顶层 `input`/`output` | `core::naming::boundary_port_name` + `emit::naming` |

**规则三细节**（OQ-67）：边界 Input/Output 模块端口名 = 该节点的 `Node.name`；必须为合法 Verilog 标识符 `[A-Za-z_][A-Za-z0-9_$]*`；编辑 API 校验；root 图全部边界不得使用保留名集。

**规则二细节**（OQ-54）：primary Clock → `clk`；非 primary Clock → `clk_<n>`（n 从 1 起，按 NodeId 升序）；Reset → `rst`/`rst_<n>`；Enable → `en`/`en_<n>`。

**导出顺序**（OQ-75）：① 源节点（仅 root）按规则二；② 非 Data 边界（仅子图）按 PortKind（Clock→Reset→Enable）再 NodeId 升序；③ Data 边界按 NodeId 升序。

**Submodule 实例化形式**（OQ-72）：一律 `.port(wire)` 命名连接，不用位置连接；端口名按规则三。

**不可推断 PortKind 的处理**：导出前检查子图边界 PortKind 是否可由需求 §4.6.11 算法唯一确定；不确定则 `EmitError::ParamInvalid`。

**Enable 边界导入未交付**：`EmitError::EnableBoundaryUnsupported`（OQ-83 收窄为 Enable only）。

**Async-Reset Dff 边界**：导出可读、回读报错（由 frontend 产生 `ImportError::Validate` 携带 `ParamInvalid`，**不产生 `EmitError`**）；**不计入 FR-CG-06 互逆范围**（OQ-83）。该规则与 §6.5 一致。

### 7.5 多驱动求值规则

**数据**：`FlatNetlist.drivers: HashMap<SignalId, Vec<FlatNodeId>>`。

**求值规则**：

- `drivers[signal].len() == 0`：信号取 Z（FR-SIM-09）。
- `drivers[signal].len() == 1`：取驱动值。
- `drivers[signal].len() > 1`：
  - 所有驱动值逐位相同 → 取该值。
  - 否则 → 输出 X；产 `MultiDriver` Warning；诊断携带冲突源 `Vec<FlatNodeId>`（FR-SIM-08）。
- 编辑期（P1/阶段 2，T2-11 已交付）：**每个冲突目的端口发一条 `MultiDriver` Warning，连接全部保留**（FR-SIM-13）。画布每帧从当前图调 §6.2.2 的 `multi_driven_ports`，与 `check_graph` 使用同一判定：按 `Wire.to` 计数，同一目的端口多于一根线即冲突；不按驱动源去重，也不把多个冲突端口合并成一条。中 / 近 LOD 把冲突引脚染橙并在端口名后加 ` ⚠`，远 LOD 只染引脚、不画文本标记。高亮**只染引脚、不染连线**：`PinInfo` 未显式给 `wire_color` 时会回退到填充色，故冲突引脚显式沿用默认引脚色作为连线色。编辑期 Warning 与 Error 一起经 `GraphEditor.diagnostics` 暂存，由 `EditorHandle::take_diagnostics` 汇入 Sink（§6.6）；诊断与高亮均在编辑后的下一帧可读。

### 7.6 Verilog 前端与映射

**解析器选型**：**已定——自写最简子集解析**（T2-01 spike 结论见 §14.2，D-02 随之关闭，见 §15），不引第三方 Verilog parser：`sverilogparse` 的模块 AST 只有 `ports / defs / assigns / cells` 四个字段，装不下 FR-VF-02 的 `always @(posedge clk)`，且其依赖链在本机不可构建（§14.2 证据一、证据二）。本节以下「映射流程」与「关键决策」两条口径不变，只是 `parse(source) → Ast` 这一步的实现由外部 crate 换为自写解析器。

**映射流程**：`parse(source) → Ast`；`elaborate(Ast) → Project`（单模块即 root；端口识别；子模块推断；DFF 归一化；Resize 插入）；`validate`。

**关键决策**：单模块 `.v` 即 root；**root 端口名识别集见需求 FR-VF-11**；root 尚无 primary 时按声明顺序置第一个 Clock 为 primary；子模块端口按用法推断（**算法见需求 §4.6.11**），不可唯一推断报 `ParamInvalid`；DFF 归一化 `reset_value == init ⇒ None`；Resize 插入按位宽判 mode。

**解析面（T2-02 已交付）**：`lex` + 递归下降，接受形状限于需求 §9.1.2 与需求 §4.6.4 的闭集——module 头（ANSI 与非 ANSI 两种端口风格，`#(parameter ...)` 块）、8 种门级原语（需求 §9.1.1）、模块实例化（位置式与命名式连接，`#(...)` 参数覆盖与端口连接同形）、net 声明（`wire`/`reg` + `[msb:lsb]` + `reg` 初值）、`assign`、`always @(posedge|negedge <sig>)` 的两种体（`Plain`：`q <= d;`；`Cond`：`if (c) q <= <常量>; else q <= <表达式>;`）。二元运算优先级由低到高为 `|`、`^`、`&`、`== !=`、`< <= > >=`、`<< >>`、`+ -`、`*`（左结合），一元 `~ !` 高于全部二元，三元 `?:` 最低且右结合；位选 `a[i]`、切片 `a[msb:lsb]`、一级拼接 `{a, b}`。

**`begin` / `end` 的等价口径**：只包住**恰好一条**语句时按等价拼写接受，多于一条即 `UnsupportedSyntax`。这不是放宽需求 FR-VF-02 的两种 `always` 形状——`begin`/`end` 在形状判定上不留痕迹，解析结果与不写它时逐字相同。

**解析不做推断**：参数求值、位宽推断与 Resize 插入、PortKind 推断、DFF 归一化、多驱动与唯一性校验一律留给 §5.2 的 `elaborate` 与 `validate`。AST 因此只记形状——`if` / `else` 两支各写了哪条赋值分开存（`taken` / `update`），复位还是使能由 elaborate 按需求 FR-VF-11 判。**解析器不猜的理由**：需求 §4.6.10 的归一化规则（复位常量 == 声明初值 ⇒ `reset_value` 取 `None`）要求同时看到声明与 `always` 体，解析阶段手里只有一半信息。

**展开口径（T2-03 已交付，T2-04 / T2-05 / T2-06 续写）**：`elaborate` 把 `Ast` 变成 `Project`，以下十二条是它的实施口径。上面「映射流程」与「关键决策」两条的**目标**不变，其中尚未交付的部分在末条显式列出，不冒充已完成。

- **顶层判定**：顶层 = **从未被任何模块实例化过的模块**。恰好一个即 root；零个（全部模块都被实例化，说明有环）或多于一个（多顶层）都出 `DiagCode::Other` 并列出候选模块名。模块名重复定义同样出 `Other`——`Ast` 允许同名模块并存，展开期必须拒收，否则后定义的会静默盖掉先定义的。
- **root 端口名识别与 primary 置位（T2-04 已交付）**：识别只作用于 **root 图的 `input` 端口**，按需求 FR-VF-11 的识别集分类——`clk`/`clock`/`clk_<n>` → `Clock`，`rst`/`reset`/`nrst`/`resetn`/`rst_<n>` → `Reset`，`en`/`enable`/`ce`/`en_<n>` → `Enable`。识别集与 §6.2.5 `naming::is_reserved` 的保留名集是同一批名字（需求 §7.7 规则三），故实现先用它做门禁再分类，不另写一份名单。**命中者建源节点而不是边界节点**：需求 §4.6.11 规定 root 边界恒 `Data`、子图内不得有 `Clock`/`Reset`/`Enable` 节点，故 root 的时钟/复位/使能语义只能由源节点表达；源节点参数为 `PrimitiveParams::None`、单个 1 位 `Out` 端口（端口形状表见 §6.2.1），同名线网因此恒 1 位。**声明位宽不是 1 即出 `ParamInvalid`**——源节点恒 1 位，不静默取 bit 0。**`output` 端口不参与识别**：需求 §4.6.10 把三类源导出为顶层 `input`，故 `output clk` 仍是 `Data` 边界，由加载校验按保留名拒收（需求 §7.7 规则三的三处拒绝点之一，T2-07 接入 `check_all`），展开期不重复拒收。**子图的同名端口不按名字识别**：V5 的 `v5_reg_slice.clk` 走按用法推断（T2-05 已交付，见下条），名字识别只作用于 root。激励按需求 §4.6.7 / §4.6.9 写默认值进 `Project.stimulus`，键为 `InstancePath::root(节点名)`：`Clock` 取 `period_cycles = 1`、`running = true`，**primary 只给模块端口声明顺序里的第一个 Clock**（OQ-61；非 ANSI 端口表以**端口表顺序**为准，不是体内 `input` 声明顺序）；`Reset` 取 `active_low = false`、`value = 0`（非激活电平）；`Enable` 取 `value = 1`。**极性不从源码推断**：`nrst`/`resetn` 一类名字只决定 `PortKind`，`active_low` 一律默认 `false`，由用户在激励面板改（需求 FR-GUI-22）；`if (!rst_n)` 这类取反条件在上面「`always` → `Dff`」条里本就拒收（复位条件必须是单个信号名）。零个 Clock 合法（需求 §4.6.5），此时 `stimulus.clock` 为空、无 primary，推进改走 `step_delta`。
- **子图边界 PortKind 推断（T2-05 已交付）**：推断只作用于**子图边界**，root 边界恒 `Data`（需求 §4.6.11）。三条规则：**① Clock**——信号出现在 `always @(posedge|negedge <sig>)` 的敏感列表即推断为 `Clock`；该条的规范落点是需求 FR-VF-11 的验收列「V5 子模块 clk 推断为 Clock 边界」与 003 T2-05 的任务描述——需求 §4.6.11 的算法列表只枚举了 Reset / Enable / Output 三条、未列 Clock，本版按 FR-VF-11 验收列实现，**不改需求**。**② Reset**——`if (p) q <= C; else q <= d;` 且 C 为常量的条件信号 `p` 推断为 `Reset`；C 为常量由上面「`always` → `Dff`」条保证，非常量右值先出 `UnsupportedSyntax`。**③ Output 纯直通传递**——Output 边界的每 bit 恰一个驱动、全部来自**同一个**边界 Input、且位号逐位对齐时，取该 Input 推断出的 kind，否则落 `Data`；多驱动、位序重排、经任何运算节点驱动都落在「否则」里。驱动记的是线网引用（`assign` 允许前向引用），故先经与建线同一条 `resolve` 路径走到真实端口，`buf` 零节点别名因此也算直通。**Enable 分支在 P0 导入侧不可达**：需求 §4.6.10 的关键约束把 enable 导入排 P1，`if (p) q <= d;` 在 `always` 映射处先出 `UnsupportedSyntax`，故子图推不出 Enable 边界；Enable 边界只能由画布编辑产生，其导出义务由需求 §4.6.11「子图含 Enable 边界而 Enable 导入能力未交付时，导出报 `ParamInvalid`」管辖，属阶段 3 的 T3-05，本版不写这条死分支。**不可唯一推断即出 `ParamInvalid`**：同一端口收到互相竞争的正向推断（如既在敏感列表里又是复位条件）时拒收，消息逐条回显识别提示与源码位置（`file:line:column`），不静默落 `Data`；同一种 kind 被用到多次不算竞争。把时钟当数据读**不构成竞争推断**——它由需求 §7.5.2 兼容矩阵在 `validate` 侧拒收，展开期不重复判。**推断时点**：整张图的语句读完、`connect_pending` 之后一次定稿，且在本图并入图集之前——父图 `Submodule` 的端口形状由 §6.2.1 `port_specs` 从子图边界读，子图先定稿父图才不会把 `Data` 的旧值焊进实例端口，需求 §4.6.11「父图 Submodule 节点对应端口 PortKind 由子图边界节点决定」由此自动成立，无需第二处同步代码。**推断不建源节点**：子图内仍不得出现 `Clock`/`Reset`/`Enable` 节点，改的只是边界节点的 `Boundary{port_kind}` 与其端口 `kind` 两处（只改一处会让 §6.2.2 `check_submodule_port` 与兼容矩阵读到旧值）。**模块落点**：推断落在 `elaborate` 内，不另设原计划的 `infer` 模块，理由见 §6.4。
- **两遍建图**：第一遍只登记「每个 bit 由哪个输出端口的第几位驱动」，第二遍才把待连端口解析成 `Wire`。理由是 Verilog 允许前向引用（`assign a = b;` 写在 `b` 的驱动之前），一遍建图会把尚未登记的源当成无驱动。未声明即被读到的信号按 IEEE 默认隐式 1 位 `wire`；**隐式 wire 若无任何驱动却被读到**，出 `ParamInvalid` 而不是静默接 Z——Z 是仿真期的未连接语义（需求 §4.6），不是导入期的合法结果。
- **参数特化与图身份**：图的身份是 `模块名 + 特化环境`，环境**只存与默认值不同的参数**，故默认实例化的图名就是模块名，同一模块的相同环境共用一张子图。不同环境各占一张，图名为 `模块名#参数名=值,…`（按参数名排序）；`#` 与 `=` 都不是合法标识符字符，故特化名不可能与任何模块名相撞——§6.2.2 `check_project` 把重名图判 Error，而同一模块的不同特化必须各占一张图。实例化递归栈上出现重复模块即出 `Other` 并给出实例链。
- **参数替换**：参数在表达式里按**上下文位宽**折叠成常量节点（补码位串，LSB 在前；超过 64 位的高位按符号位延展），故 `[W-1:0]` 与 `N = W * 2` 这类派生声明可求值；默认值按声明顺序求值，头参数表在前、体内 `parameter` 声明在后，已被实例覆盖的名字不再取默认。**参数不能作为赋值目标**，违者出 `ParamInvalid`。
- **门级原语降级**（需求 §4.6.8）：`buf` 是**零节点别名**——不建节点，直接把两侧记成同一个源，第二遍解析到真实端口；`nand` / `nor` / `xnor` 降为「对应正逻辑门 + `Not`」两节点。门的扇入不是 2（`not` / `buf` 不是 1）即出 `UnsupportedSyntax`：需求 §9.1.1 的 8 种原语在本子集里只接受这个形状，多扇入不静默拆成树。
- **表达式 → 节点树**：等位宽运算的全部数据端口取上下文位宽（位宽不等处先按下一条插 `Resize`）；**比较类输出恒 1 位而输入保持操作数位宽**（需求 §4.6.4）；三元 `c ? a : b` 映射为 `Mux`，因 `Mux` 语义是 `sel ? in1 : in0`，故 `b` 接 `in0`、`a` 接 `in1`、`c` 接 `sel`；位选 / 切片映射为 `Slice`，其输入位宽取**源信号的真实位宽**而非切片宽度；拼接映射为 `Concat`，`in0` 在最高位侧。无位宽字面量取上下文位宽，故常量永不需要 Resize。一串按 LSB→MSB 排列的源位先按「同源且位号连续」归并成段：一段直连或经 `Slice`，多段经 `Concat`。
- **宽度适配与 Resize 插入（T2-06 已交付）**：位宽不等处不再一律拒收，而是按需求 §4.6.4 / FR-VF-10 插入 `Resize`——**源窄于目标取 `ZeroExtend`、源宽于目标取 `Truncate`**，P0 无 signed 故**永不取 `SignExtend`**（该 mode 排 P1，画布编辑仍可造出，仿真侧按 §9.3 的「输出按 X 解析 + 按原语类别各发一条 Warning」处理）。插入点只有两处：`operand`（表达式操作数）与 `assign`（RHS 对左侧目标位宽）。**LHS→RHS 位宽回传不需要新机制**——`width_of` 对二元运算返回 `a.max(b).max(want)`，而 `assign` 把目标位宽当 `want` 传下去，故 `assign c[8:0] = a[7:0] + b[7:0]` 的两个 8 位操作数各插一个 8→9 的 `ZeroExtend`、`Add` 三端口皆 9 位，嵌套表达式递归适用。两条实现约束：**① 输入端口位宽必须改写**——§6.2.1 `port_specs` 把 `Resize` 输入硬编码为 1 位，插入时按真实源位宽改写 `specs[0].width`（与 `Slice` 同一手法），否则 `check_wire` 判不匹配；**② 输入必须走待连端口队列而不是直接建线**——待适配的源可能是线网别名（`buf`）或位选视图，交给第二遍的 `wire_runs` 先按需插 `Slice` 再喂进 Resize，故 `assign y[7:0] = a[3:0];`（`a` 为 8 位）得到 `Slice`(8→4) + `Resize`(4→8) 两级。**适配只作用于表达式源，不改写赋值目标**：实例**输入**连接走 `operand` 故自动适配；实例**输出**连接接的是信号名或位选，子图端口位宽与父图目标位宽都由声明定死、两侧都不是表达式上下文，故仍出 `WidthMismatch`（文案「输出侧不做宽度适配」）。这条窄读的规范依据是需求 §4.6.4 的位宽表与回传规则讲的都是表达式、FR-VF-10 验收列只点名 V2 与 `assign c[8:0]=a[7:0]+b[7:0]`，没有一条要求适配层次输出边界。无位宽字面量与参数名取上下文位宽，故永不需要 Resize；**有**位宽字面量窄于目标时仍要补零。`push_pending` 与 `connect_pending` 里的位宽检查自本版起是内部不变量（调用方传进来的视图都已适配），不是第三个插入点。
- **`always` → `Dff`**：`Plain` 体（`q <= d;`）建 `ResetKind::None` 的 `Dff`；`Cond` 体（`if (c) q <= <常量>; else q <= <表达式>;`）建 `ResetKind::Sync`，`c` 接 `rst`、`else` 支接 `d`，并按需求 §4.6.10 归一化——**复位常量与声明初值相同即 `reset_value` 取 `None`**。四种形状出 `UnsupportedSyntax`：`if` 缺配对 `else`（那是使能形状，P0 不支持 enable 导入）、赋值目标不是单个信号、`if` / `else` 两支赋给不同信号、`if` 支右值不是常量；复位条件不是单个信号名同样拒收。`init` 取**端口声明与体内 `reg` 声明两处初值的并**（V4 的 `output [7:0] q;` 不带初值而 `reg [7:0] q = 0;` 带），逐 bit 无初值即 `Logic4::X`。`negedge` 保留其沿，不改写成 `posedge`。
- **多驱动不仲裁**：同一 bit 被多个源驱动时**保留为多条 `Wire`**，不在展开期选一个、也不合成 X——仲裁是仿真期的事（§7.5），编辑期由 §6.2.2 按目的端口计数出 `MultiDriver` Warning（需求 FR-SIM-13）。§9.2 的生产者与严重级因此逐字未改。
- **本阶段不做的事**：本条原先列的三项「不做」——`import` 与 `check_all` 集成（T2-07）、自动布局（T2-08）、层次导航与视口恢复（T2-09）——已分别于 v0.30 / v0.31 / v0.32 交付；**封装子模块（T2-10）**落点是 §6.2.1 的 `encapsulate`、§7.1 的 `Encapsulate` 命令与 §7.7 的多选与封装条；**编辑期 `MultiDriver` Warning 与冲突端口高亮（T2-11）**落点是 §6.2.2 的 `multi_driven_ports` 与 §7.7 的编辑期多驱动高亮条；**V1—V5 GUI 串演与阶段 2 验收（T2-12）自本版交付**，六条真实 `Context::run_ui` 判据覆盖五份夹具与一条 Verilog 多驱动样例，另补两条内核回归。故阶段 2 的实现与判据均已收口。本版产出的 `Project` 里 **root 边界恒 `PortKind::Data`、子图边界按用法推断**、`stimulus` 只含 root 源节点的默认值（`inputs` 为空）、**每个节点都拿到布局槽位**（口径见 §6.2.7）。**位宽不等自 T2-06 起插 `Resize` 而不是拒收**，V2 的 `assign wide[7:0] = sum;` 已由拒收锚点翻转为 `Resize{8, ZeroExtend}` 正向判据。**无头事件注入不是物理窗口视觉签收**；D-09 与 D-12 不因本版关闭。

### 7.7 GUI 架构与语义缩放

**分层**：`VeriliteApp → SimHandle / EditorHandle / Canvas / Control / Wave / Diag / Stim`；Canvas 用 `egui-snarl`，Wave 用 `egui_plot`。

**面板落点（阶段 0 起，1a 扩至三页签 + 两条顶栏 + 两条底栏）**：左 = 调色板 `ui::palette` + 子图管理 `ui::graphs`，右 = 检视器 `ui::inspector`（页签：属性 `ui::properties` / 激励 `ui::stimulus` / 已删除键 `ui::keys`），底 = 诊断 `ui::diag` + 波形 `ui::wave`（两条底栏按声明序由外向内收，故诊断落在窗口最底、波形在其上、画布之下），中 = 画布 `ui::canvas`。顶 = `Panel::top("menu")` 菜单栏（标题行与快捷键提示在 app 内联，阶段 0 唯一成模块的是工程文件栏 `ui::project`）+ 第二条 `Panel::top("control")` 控制栏（1a 新增，见下）。工程文件栏把路径做成显式输入框 + 保存工程 / 打开工程两个按钮：需求 FR-PRJ-02 只规定「可另存项目」且落在阶段 2，001 / 002 均未规定选路交互（对话框、快捷键、默认路径、扩展名择路皆未定），故阶段 0 不造文件策略，只把 §13.1 交付的「保存 / 加载」接在 `bridge::save_project_file` / `bridge::load_project_file` 上，读写失败一律出诊断（当前无 IO 专用 `DiagCode`，取 `Other`），成败不改模型。打开工程走 `EditorHandle::open_project`：换入新 `Project` 的同时重建 `CommandHistory` 并把 `revision` / `applied_revision` 归零——旧工程的命令撤不到新工程上；画布侧同步 `Canvas::reset_view()`（整块重建，见 C-9 / C-11：snarl 索引、视口变换、暂存拖拽位置都属于旧模型）。成功打开工程与成功导入 Verilog 共用 `ui::project::open`：它还调用 `Stimulus::forget_project()` 清空旧工程的未提交位串草稿、周期拖动中间值与已加载向量状态，避免同名实例路径把旧草稿写入新工程；路径框保留，加载 / 导入失败不进入该入口，当前工程与草稿均保留。`ProjectViews` 只收拢这次重置所需的画布、当前图与激励面板借用，不改变面板职责。按钮名与属性面板的「保存」区分开，避免 UI 文本碰撞。子图管理列全部图（name + 节点数 + 引用计数），入口为新建 / 点图名打开 / 实例化 / 删除 / 封装（封装须先在画布 Shift 成组，见下「多选与封装」条）：root 不出删除入口，当前图与 root 的实例化置灰（两者必成环，环到阶段 1a 降级期 `LowerError::CycleDetected` 才报）；引用计数扫的就是 core 判 `SubgraphReferenced` 时用的 `NodeKind::Submodule` 集合，新建与删除的成败一律由 core 定，诊断经 `EditorHandle::take_diagnostics` 回 `DiagnosticSink`（FR-GUI-20 / FR-GUI-23 / FR-CG-13）。激励面板（`ui::stimulus`）按实例路径分五组列出 Clock / Reset / Enable / root 输入 / 子图边界输入（FR-GUI-22、需求 §4.6.9）：路径由 app 侧从 root 向下遍历 `NodeKind::Submodule` 边生成，按 `(分组, 路径)` 排序，**不得用 `naming::emission_order` 枚举图内节点**——它只排源节点与边界节点，Submodule 不在其中，用了会把整棵实例子树漏掉；成环时按栈跳过，与 core 同口径。无条目的行显示需求 §4.6.9 的默认值（primary 落在首个无条目的 Clock 节点、Reset 显示非激活电平、Enable 显示 1、无条目 Input 显示 X）；子图边界输入的 Clock-kind 边界在父图无连线驱动时，**该实例的全部边界输入行**统一标注「该实例时序逻辑不推进」——按实例判定而非按边界判定（需求 §4.6.5）；root 输入的生效时机文案随 root 是否存在 primary 时钟在「下一主时钟上升沿生效」与「立即生效（图内无主时钟）」间切换（§4.6.1）。字段一律直读直写 core（`set_clock` / `set_reset` / `set_enable` / `set_input`），重复键、多 primary 等拒绝口径不在 UI 复现，由 core 出 `ParamInvalid` / `PrimaryClockConflict` / `StimulusKeyOrphaned`，经 `EditorHandle::take_diagnostics` 回 `DiagnosticSink`；周期 `DragValue` 拖动期间只攒中间值、松手帧提交一次，免得一次拖动刷出几十条撤销命令；位串语法失败的草稿留在面板里等用户改，不写内核。右栏取页签而非并列：1280×800 下并列把画布压到 440px 宽，垂直并列又让两块面板都不够高（FR-GUI-04 / FR-GUI-22）。诊断面板（`ui::diag`，FR-GUI-16）在底栏按 `Severity` 固定三档分段——错误→警告→提示，段头给该段条数与显隐开关，**关掉只不画、不删条目**；头部另有总条数、`DiagnosticSink::dropped_count` 的丢弃计数与「清空」（只清 Sink，不动模型）。每行显示 `DiagCode` 与 message，行尾「定位」把 `d.path` 重新 `resolve_path`：解析不到（已改名 / 已删）即置灰，命中则切当前图并选中该节点——**诊断是历史，落点每次重新解析，不缓存 `NodeId`**。定位的选中必须落在画布之后：`Canvas::show` 见 `shown_graph` 变了就清 `selected`，而底栏声明在 `CentralPanel` 之前，故面板只记请求、由 app 在画布绘制后取走（`Diag::take_locate`）。`StimulusKeyOrphaned` 行的高亮色与 FR-GUI-24 面板取同一个常量，两处指的是同一条诊断，不允许各定一色。编辑期动作产生的诊断在帧末才经 `EditorHandle::take_diagnostics` 汇入 Sink，**故本帧的编辑在底栏要到下一帧才可见**（无头测试须读收束后的第二帧）。第三页签「已删除键」（`ui::keys`，FR-GUI-24）按 `[path] (graph n)` 列出 `removed_instance_keys`：「清理」恒可用，「恢复」仅在 §6.2.1 的准入门成立时可用，两者都只丢标记、不回填激励值；无匹配条目附一行「重新实例化同路径同子图即可恢复」的说明。面板不复现成败判定——UI 侧的匹配只用于置灰，core 的 `recover_removed_key` 再判一次，判定口径以 core 为准（与 `graphs` 面板的引用计数同例：同一口径两处实现，漂移风险由 core 兜底）。

**控制栏（`ui::control`，FR-GUI-09）**：菜单栏下第二条顶栏，一行七个入口加读数：`应用修改 / 丢弃修改 / 单步 / N / 运行 / 暂停 / 复位`。「丢弃修改」不是新决策：需求 §4.6.2 给 pending 态写了「应用修改」与「丢弃修改」两个出口，FR-GUI-09 的入口清单只列了前者，落码按 §4.6.2 补齐。**步进口径与 §6.6 同一个「步」**：单步有主时钟走 `step_cycle`、无主时钟走 `step_event`；N 是 `DragValue(1..=RUN_N_MAX)`，`RUN_N_MAX` 直接取 §6.6 的 `DEFAULT_RUN_CYCLES_MAX`，UI 先给界、句柄仍是最终裁判（超上限整次拒绝，§6.6）。**运行态的帧序**：`show()` 顶部先 `advance_run()` 续跑一片，再画按钮，剩余归零（`pending_cycles()` 为 `None`）即自动退出运行态——不退出会把单步与运行两个按钮永久灰着。暂停只置 false、不取消句柄里的剩余（暂停即停，§6.6），再点「运行」重新置目标而不与剩余相加。**pending 一出现即暂停**：`show()` 顶部先判 `editor.is_pending()`，为真就退出运行态——不等「应用修改」，因为 pending 期间画布是新图、句柄跑的是旧网表（§5.7）。「应用修改」走降级 → 延续 → 提交三步，成功才 `mark_applied()` 并把当前 tick 记入 `break_at`（首次建句柄不记，没有可清空的历史），失败则旧句柄原样放回、`pending` 不动。**置灰门**：单步 / N / 运行只在「有句柄且非运行态」可用，暂停只在运行态可用，**丢弃修改只在 pending 可用**（没有未应用的编辑时它无事可做，留着只会让人误以为能撤销仿真），应用修改与复位恒可用（无句柄时点击不动作）。**丢弃只回退编辑**：`discard()` 之后句柄、`tick`、DFF 状态与 `break_at` / `reset_at` 一概不动——它与「应用修改」任一步失败保留旧网表是同一条不变量的两面（§6.6），差别只在旧状态是**退回快照**还是**继续往下跑**。**运行期间由本栏 `request_repaint()`**：§11.2 的空闲降频把重绘压到 10Hz，不主动请求就看不见分片推进。**复位按需求 §4.6.6 跑五步且不重置 tick**：按下时刻记入 `reset_at` 供波形画竖线，只有「应用修改」换上新句柄才清掉——时间轴随网表一起作废，同处的 `forget_run()` 一并清掉读数、活跃集合与运行态。**单步反馈按帧不按秒**：`FEEDBACK_FRAMES = 3` 帧的「刚步进」强文本；按秒的标记在无头测试里判不出来（`Context::run_ui` 的时间由注入事件决定）。**活跃高亮每帧收口**：帧末从 `take_events()` 取带 `path` 的事件汇成集合交画布描边，只说「本帧改动了谁」，不跨帧累积。pending 提示「模型已改，未应用」只以颜色表达，**不进 `DiagCode`**——它不是错误，§9.2 无对应码。

**仿真回显（`ui::echo`，FR-GUI-08）**：连线取**降级后 net 的生效值**着色，未应用（pending）的编辑不参与：回显说的是「仿真跑的是什么」，不是「图上画的是什么」。多比特 net 归约成**五档**，判据自上而下取第一个命中：全 Z → 浮空；含 X → 未知；含 Z 且与 0/1 混合 → 未知；全 0 → 0；全 1 → 1；0/1 混合 → **总线**。前五档是需求 FR-GUI-08 的 0/1/X/Z 加总线，总线档是落地时补的一档：混合已知既不是 0 也不是 1，借 X 的红会被读成冲突。五档的字形与颜色两两相异（单测强制，防止合并档位「看起来也算着色」）。文字：单位号与未知 / 浮空写四态字母，已知总线写十进制（`bits[0]` 是 LSB，需求 §7.2），位宽 > 64 不折算（`LogicVec` 的 64 位小缓冲放不下），退回字母。**着色只在 root 图生效**：画布显示的是**图**而不是某一次实例，同一子图被实例化多次时 net 不唯一，实例路径的选择**不随 FR-GUI-12 的层次导航交付**（本条层次导航段，T2-09）：导航管的是「现在看哪张图」，不是「哪一次实例的 net」，着色口径仍按本句只画 root 图。端点 → net 的端口槽位取该端口在 `Node.ports` 里的下标，与降级期 `lower` 的 `endpoint_of` 同一口径（§4.6）；实例路径按降级期口径由节点名拼成，**故改名后须重新「应用修改」才取得到值**。**端点反查带 `from → to` 回退（T2-12）**：先按 `Wire.from` 解析源端；解析不到时再试 `Wire.to`，使 root Output 由 `Submodule` 输出驱动时也能取到同一个 net。回退只补端点到 net 的映射，不改变 root-only 着色，也不替同一子图的多次实例选择 net。

**连线取值片由 app 侧叠层绘制（§14.1 C-12）**：`egui-snarl` 0.12 的 `SnarlViewer::has_wire_widget` / `show_wire_widget` 在整个 crate 内**没有任何调用点**（死钩子，实现它一个字也不会画），连线上的文字只能画在 snarl 之外。口径：`Snarl::show` 返回后，Canvas 用 C-7 收集的节点世界矩形与 C-3 记录的视口变换，把每条线两端点的世界中点换算回屏幕，画进 `Order::Foreground` 图层（保证压在 snarl 内容之上）。**叠层只画不注册 widget**，点击由 Canvas 按本帧记录的矩形自己命中——注册 widget 会吃掉 snarl 的引脚与连线交互（与 C-5 / C-7 同因）。命中优先级高于节点选中：点连线是波形聚焦唯一的入口，点到节点或空白则连同聚焦一起清掉。远档（LOD 远）不画片，故远档也不可聚焦：那一档读的是电平分布，不是逐根连线。矩形表按 `(from 节点, from 端口, to 节点)` 排序固定，`HashMap` 的迭代顺序每帧变，不排序则命中结果与本帧片数都不稳定。

**波形视图（`ui::wave`，FR-GUI-11）**：底栏靠画布一侧的 `egui_plot` 0.37 折线图（D-01 结论）。迹线取**已应用网表**的 `query_waveform`，一根 root 已连接 net 一条，以源端「节点名 端口名」命名，**按 net ID 升序**。**枚举带端点回退（T2-12）**：先保留输出端口枚举，再扫 root 的 `Wire`，按 `from.or_else(to)` 解析并补入只能从目的端找到的源端（如 `Submodule` 输出）；按 `SignalId` 去重，显示名仍取 `Wire.from` 的节点与端口——与 §7.2 的事件排序同口径，面板不再自己排一遍；横轴是 tick，一步 = 一次 `step_*` 调用（§6.6）。阶梯线不是 `egui_plot` 的图元类型：每次变化写成「旧电平持续到此刻 + 垂直跳到新电平」两个点，折线按点直连即成阶梯（`Line` 无平滑开关，竖段不会被磨圆）。`MAX_TRACES = 64`：迹线数随网表规模线性增长，不设上限会把帧预算花在画图上（NFR-03 B1），超出时按 net ID 升序取前 64 条且**聚焦那条始终保留**。**聚焦是高亮不是过滤**：聚焦迹线换色加粗、其余照旧画——把别的迹线藏起来会让「波形随仿真推进」在下一帧看起来像回归。时间标记竖线取控制栏的 `reset_at` 与 `break_at` 两个 tick（需求 §4.6.6 复位不重置 tick、§4.6.2 历史清空并标记断点），各画一条、颜色相异；只有带 tick 的标记才成线，两者同时存在就是两条。「断点 @ N」标签与竖线同源。**聚焦晚一帧生效**：波形面板声明在画布之前（app 与无头测试同序），画布帧末写的聚焦下一帧才被读到，与 §7.7「本帧的编辑在底栏要到下一帧才可见」同因。纵轴两套刻度共用一根轴：单位号 net 走四态电平（自下而上 Z/0/X/1），总线走十进制值，读数时以 trace 名字里的位宽为准——阶段 1a 只有一个 net 空间，两套刻度不冲突，分轴排阶段 1b。

**LOD 三档**：远（scale < 0.4）轮廓+信号色；中（0.4 ≤ scale < 1.2）端口名+位宽；近（scale ≥ 1.2）真值表+DFF 状态+常量+子模块参数。
**层次导航（`ui::nav`，需求 SC-05 / FR-GUI-12，阶段 2 的 T2-09）**：导航链是 `Nav { stack: Vec<GraphId> }`，末位即当前图，**只是视图状态、不进 `CommandHistory`**——撤销一次「返回」会把用户从正在编辑的子图里踢出去，而需求从没要求导航可撤销。三条换图通道共用同一条链，每帧由 `Nav::sync` 对齐一次：画布双击实例走 `enter`（追加一级），面包屑点击走 `back_to`（截断到该级），而子图面板点图名、诊断「定位」、「打开工程」都不经链——链说的是「怎么走到这里的」，跳切之后旧来路不再成立，故 `sync` 见链尾与当前图不符就把整条重置成单点。**进入判据不用 egui 的 `button_double_clicked`**：它按屏幕位移累计点击数，不认两次命中的是不是同一个节点，而 FR-GUI-12 判的是实例节点本身；画布自记上一帧的 `(节点, 时刻)`，两次按命中同一个 `Submodule` 实例、间隔小于公开的 `DOUBLE_CLICK_WINDOW = 0.3` 秒才算进入，判据落在按下帧而不是释放帧（释放帧判会把「第二击后拖出节点」也算成进入）。Canvas **只给意图**：它不持有 `EditorHandle`，`take_enter()` 取走即清，换图由 app 在画布绘制之后做，与 `Diag::take_locate` 是同一条通道（本条面板落点已写明「定位的选中必须落在画布之后」）。换图帧除既有的 `selected` / `transform` / `focus` / `pending_moves` 清零，本版起还要清 `press` 与 `last_press`：`NodeId` 是工程级计数、跨图会撞号，留着父图那一按会在下一帧选中子图里的同号节点（实测子图标题因此带上 `● ` 标记，把按 galley 精确匹配的 `find_text` 一起打红），留着上一张图的按下会把跨图的两击连成一次进入。**面包屑画在菜单栏标题行内**（`ui::nav::bar`）而不是新开第三条顶栏：末级是当前图、只作标题，其余每级是可点按钮，点它即 `back_to` 的截断；导航是低频动作，为它再占一行顶栏要把画布可见高度再削一截。**返回后的取景不靠 app 存变换**：§14.1 C-11 的按图 `show()` id 本就使 snarl 把 auto-fit 缩放与平移存在 egui memory 的对应键里，返回时读回原键即恢复，「父图视口恢复」由此不需要一个 app 侧的视口栈；本版把工程代际 `epoch` 追加进该 id（`reset_view()` 递增），换工程后旧工程的键整体失效——**这就是 §15 D-13 的结论**。**判据落点**：GUI 侧 `verilite-app/tests/hierarchy_nav.rs` **10** 条（双击进一级、再双击进二级、面包屑返回它所命名的图、跨级直跳祖级、返回后父图缩放与平移复原、同点两次但间隔超出窗口只选中不进入、窗口内连点两个不同节点不换图、非实例节点双击不换图、子图面板跳切清空链、空图无可进入；夹具是**导入**出来的 `top → mid → leaf` 两层工程，不是手搓图），模型侧 `verilite-tests/tests/t2_09_hierarchy.rs` **8** 条（V2 夹具确有三级链、只有一层嵌套的夹具给不出第二次进入、实例恒指向现存的另一张图、实例图无环、每图从 root 可达、链的终点没有下一级可进、同级实例共用一张子图、每级都有边界端口），链操作本体 **5** 条单测在 `verilite-app/src/ui/nav.rs`。两侧分工是判据口径：形状归形状、交互归交互，改任一侧都要复跑另一侧。
**多选与封装（`ui::canvas` + `ui::graphs`，需求 FR-GUI-18，阶段 2 的 T2-10）**：成组是画布自持的一份 `Vec<NodeId>`，**纯视图状态、不进 `CommandHistory`**——与导航链同理：撤销一次封装不该把用户的点选历史也撤掉，封装本身的可撤销性由 §7.1 的 `Encapsulate` 命令负责。三条口径：**① Shift+点击只增减成组、不动单选**（释放帧命中节点即 toggle，在册移除、不在册追加，追加序即组内序；命中连线片仍只改聚焦，命中空白既不清单选也不动组）；**② 普通（非 Shift）点击与换图都清组**（单选与成组是「当前封装目标」的两种读法，留着上一张图的组等于把目标指向别的图，故 C-11 的换图清理清单本版起加 `group`）；**③ 组每帧按当前图过滤**（`sync_from_core` 里 `retain`，删节点后组里不留野 ID，`encapsulate` 的入参恒是该图真实存在的子集）。给面板的是 `Canvas::selected_set()`：**组非空取组，否则回落单选**，故单点一个节点也能封装，面板不必知道用户是怎么选出来的。子图面板那一行的按钮文案带数量（`封装 N 个`），`N == 0` 时整行 `add_enabled_ui` 置灰并附「Shift+点击画布可多选」；**封装与「新建」共用同一份名字草稿**，空名都回落到 `fresh_graph_name`，成功清草稿、失败保留（与「新建」同口径：名字撞车正是要用户改这一个字段）。**画布在左栏之后绘制，面板拿到的是上一帧的选中快照**，与属性面板、激励面板是同一条滞后通道（本条「本帧的编辑在底栏要到下一帧才可见」同因），故无头判据一律读收束后的第二帧。组内节点的标题前缀与单选共用同一个 `● `（`SnarlViewer::title`，远档不画标题故无标记）；成组节点强制留在挂载集合里，免得选中的节点被视口裁掉后连组也看不见。**判据落点**：GUI 侧 `verilite-app/tests/encapsulate.rs` **7** 条（Shift 追加与再点移出、面板计数随成组升降、零选中时按钮置灰且点击不改动工程、两点成组后父图与子图的节点集合及跨界连线数、新边界节点 `PortKind::Data`、把 `Input` 边界选进组时 core 拒收且工程逐字节不变、双击进入封装产物再由面包屑返回父图、`Ctrl+Z` / `Ctrl+Y` 之后 `Project` 与封装前/后完全相等；夹具 `Input a → And g → Not n → Output z`，`g`/`n` 是正例、`a`/`z` 是边界反例），内核侧 `verilite-core/src/editor.rs` **8** 条单测（组内线迁移与跨界线保原 `WireId`、边界名取远端节点名、跨界线两端改指实例端口、单驱动扇出得两条独立边界、undo/redo 无漂移、边界与 root 源节点拒收、`Clock` 边界保留 kind、激励键随新实例路径迁移）。两侧分工沿用 T2-09：形状归形状、交互归交互，改任一侧都要复跑另一侧。夹具侧新增口径：**无头 harness 的 Shift 必须经 `Event::ModifiersChanged` 注入**（§14.1 C-14），手势末尾再补一帧清空修饰键，否则 Shift 漏进下一次普通点击，把「非 Shift 点击清组」这条判据由夹具自己洗掉。

**编辑期多驱动高亮（`ui::canvas`，需求 FR-SIM-13，阶段 2 的 T2-11）**：冲突集合只由 §6.2.2 的 `multi_driven_ports` 给出，Canvas 每帧按当前 `GraphId` 重算，不在 app 侧另写一套连线计数。输入与输出两侧的引脚都查该集合，故手工造出指向输出端口的畸形多驱动时，画布仍与模型诊断一致（非法端点另由 `check_wire` 报 Error）。中 / 近 LOD 显示橙色引脚与端口名后缀 ` ⚠`，远 LOD 仍画橙色引脚但不显示后缀；选中、导航与撤销都不把高亮存进工程，它随当前图重算。**只染引脚不染线**是 `egui-snarl` 的显式约束：冲突 `PinInfo` 必须把 `wire_color` 设回默认引脚填充色，否则该填充色会参与两端混色、把原连线一并染橙。判据落点 `verilite-core/src/validate.rs` **3** 条单测与 `verilite-app/tests/multi_driver.rs` **7** 条真实事件判据，后者覆盖两根 / 三根驱动均保留、单冲突端口与多冲突端口、断连与 undo 消解、远档仅引脚色，以及橙色连线 stroke 为 **0**。

**坐标系统**：世界坐标 `[f32; 2]` 存于 `LayoutData.positions`，其写入者自本版起有两个——编辑命令（§6.2.1）与 `import` 末尾的自动布局（§6.2.7 / §6.4）；缺位置的节点画布按 `[0.0, 0.0]` 回落，故 T2-08 的判据断的是「每个节点都有槽位」，不是「画上不重叠」；屏幕坐标由 `Viewport { center, scale }` 变换；命中测试按屏幕像素最小半径 8px。**画布侧该变换由 `egui-snarl` 内部持有**，app 只读取 scale 用于 LOD 分档、并把 8px 换算为世界单位，读取通道与换算口径见 §14.1 C-3 / C-4。

**视口裁剪**：只渲染与视口相交的节点和连线（NFR-03 B1）；文本缓存按节点缓存。小地图另读当前图的全量节点与连线，不受挂载集合裁剪，见 §7.11。

**帧预算与 run_cycles 分片**：每帧预算 M（默认 256，单位 = 一次 `step_*` 调用）；「运行 N」点击时由 app `SimHandle::run_cycles` 做准入并推进第一片，其后每帧调 `SimHandle::advance_run` 续跑（各推进 `min(M, remaining)` 步，剩余跨帧保留，暂停即停）；有主时钟分片推进 `step_cycle`，无主时钟分片推进 `step_delta`；**N 超 `run_cycles_max` 时整次请求拒绝**（`StepError::RunCyclesLimitExceeded`，不钳制、一步不推进，§6.6），控制栏 N 输入的 10^6 上限即该值（需求 FR-GUI-09）。控制栏在运行态每帧**先续跑后画按钮**，并主动 `request_repaint()` 绕开 §11.2 的空闲降频；剩余步数在句柄里，暂停不需要取消接口。

**诊断汇入**：每帧由 app 调用 `EditorHandle::take_diagnostics()` 与 `SimHandle::take_diagnostics()`，合并后 `DiagnosticSink::push_many`；`from_json`/`import` 成功后把 `LoadedProject.diagnostics` 一次性 push_many；`from_json`/`import` 失败时把 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 携带的诊断一次性 push_many；`LoadError::Json` / `LoadError::VersionMismatch` / `ImportError::Io` 由 app 转诊断后 push；**app 不单独 push `EditError::Diagnostic`，也不重复 push `StepOutcome.diagnostics`**。

### 7.8 已删除实例键与孤图

**语义**：删除实例时 `InstancePath` 加入 `removed_instance_keys`（带 GraphId）；重新实例化按 `(InstancePath, GraphId)` 匹配恢复；**不匹配不恢复**；加载项目时对无匹配条目立即发 `StimulusKeyOrphaned`（Info），编辑期删除实例、恢复 / 清理键走工程级复检同样发出（§9.2）；子图删除时级联清理；未实例化子图不提供单独试跑（OQ-51）。

**条目消费的两条路径**：`instantiate_submodule` 在 apply 时自动消费匹配条目；`add_node(NodeKind::Submodule)` **不消费**——它只挂一个指向已有图的实例，core 没有义务替用户决定要不要接回旧激励。这条差异就是「恢复」入口存在的理由，也决定了它只可能生效于 `add_node` 路径。

**GUI**：FR-GUI-24 面板（`ui::keys`）列出条目，入口为 `GraphEditor::recover_removed_key`（若当前有匹配实例）与 `GraphEditor::clear_removed_key`；无匹配条目标红并附诊断。**两个入口都只丢标记**：被删实例的激励键在删除时已随快照移除（§7.1 `RemoveNode.removed_stimulus_keys`），恢复不回写任何值，只表示「不再视为已删除」。

**封装与条目的 `graph` 字段（v0.33 登记，未收口）**：§6.2.1 `encapsulate` 的激励键迁移表把 `removed_instance_keys` 一并计入（`migrate` 的第五类 `Slot::Removed`），但改的只是条目的 `path` 前缀，**不改条目的 `graph`**。要撞上它需要三步：在父图删掉一个实例、用同名把它建回来、再把这个名字封装进子图——此后条目路径是 `组名/实例名` 而 `graph` 仍指父图，按本节的匹配口径再也接不回，面板把它标成无匹配。该形状本批 15 条判据（§13.4 的 T2-10 行）一条也没打到，故此处只登记代码事实、不写成结论，也**不在本版补 `graph` 改写**——改它要先定「封装后一条已删除记录归属哪张图」，那是口径决策而不是本任务的实现细节。

### 7.9 校验入口（编辑/加载/导入同一套）

```mermaid
flowchart LR
    Edit["编辑 API"] --> VI["validate::check_incremental_all"]
    Load["Project::from_json"] --> VA["validate::check_all"]
    Import["frontend::import"] --> VA
    VI --> RD["全部诊断（含 Error）追加到 EditorHandle.diagnostics"]
    RD --> RI["含 Error ⇒ Err(EditError::Diagnostic)，不 apply"]
    RD --> RW["无 Error ⇒ apply + push + revision += 1"]
    VA --> RA["含 Error ⇒ 拒绝加载/导入，诊断随 Err 返回"]
    VA --> RO["无 Error ⇒ Ok(LoadedProject) + 诊断随 Ok 返回"]
    RA --> RS["app 汇入 DiagnosticSink"]
    RO --> RS
```

**约束**：

- 三个入口调用同一 `validate` 函数族。
- 编辑 API 用 `check_incremental_all`（单次变更快速路径），全部诊断（含 Error）由 `GraphEditor` 暂存；加载与导入用 `check_all`，诊断随 `LoadedProject.diagnostics` 返回（成功路径）或 `LoadError::InvalidProject` / `ImportError::Validate` 携带（失败路径）。
- 加载后立即 `check_all`，诊断全部返回给调用方；**仅当含 `Severity::Error` 时拒绝加载**（`LoadError::InvalidProject`）。导入同理（`ImportError::Validate`）。
- **core/frontend 不直接访问 `DiagnosticSink`**；Sink 在 app 层，由 app 汇入；**成功与失败路径诊断都由 app 汇入**。
- **`check` / `check_incremental` 是 Error 过滤包装，P0 无 GUI 调用点，供测试与后续只判成败的调用点使用。**

### 7.10 BRAM / DSP 行为契约（T4-01 已交付）

**参数与端口**：BRAM 仍用 `PrimitiveParams::Bram { depth: usize, width: u32 }`，DSP 仍用 `PrimitiveParams::Dsp { width: u32 }`，持久化 schema 不变。`depth` / `width` 必须非零；`NodeKind` 与参数类别必须匹配。下表端口名是图内完整名，导出连接时去掉 `Bram.` / `Dsp.` 前缀。

| 节点 | 顺序 | 输入端口（名称 / 位宽 / PortKind） | 输出端口 |
|---|---|---|---|
| BRAM | 0—4 | `clk` / 1 / Data；`we` / 1 / Data；`waddr` / A / Data；`wdata` / W / Data；`raddr` / A / Data | `q` / W / Data |
| DSP | 0—2 | `a` / W / Data；`b` / W / Data；`c` / W / Data | `result` / W / Data |

BRAM 的 `A = bram_address_width(depth) = max(1, ceil(log2(depth)))`，故 depth = 1 仍取 1 位；`W = width`。端口数量、槽位顺序、归属节点、名称、方向、位宽与 PortKind 均由 `port_specs` 给出，并由 `validate` 按同一契约检查，损坏任一形状报 `ParamInvalid`。

**BRAM 内存与读**：

- 每个降级后的 `FlatNode` 独立持有一张 `HashMap<u64, LogicVec>` 稀疏内存；上电与新建实例时没有已写项，读任意合法地址返回全 X。
- 读是组合读，不等待时钟沿；`raddr` 完全已知且小于 depth 时返回该地址最后写入的完整向量，未写地址或越界地址返回全 X。`raddr` 含 X / Z 时返回全 X。
- 地址按 LogicVec 的 LSB-first 位序解释；地址向量总宽度为 A，但 depth 不是 2 的幂时仍按实际 depth 判界。

**BRAM 写与沿**：

- 固定上升沿同步写，不新增 edge 参数。`clk` 与 `we` 都只取最低位；只有最低位发生确定的 **0 → 1** 且 `we` 最低位为 1 时尝试写入，X / Z → 1 不构成上升沿，`we` 为 X / Z 不写。
- `waddr` 完全已知并在范围内才写；未知或越界地址忽略，不改内存。`wdata` 可含 X / Z，并按原向量写入，不把未知位清洗成 0。
- 同一上升沿同一地址采用 **write-first**：先提交内存，再更新组合读输出，故 `q` 立即读到本次写入值。不同地址同沿也按同一顺序完成。
- 未写、非法写与非法读都不发确定值替代 X；`run_reset_sequence` 不清空 BRAM 内存。

**rebuild 与实例隔离**：成功 rebuild 时按 `InstancePath` 匹配旧 BRAM，只有 depth / width 完全一致才延续内存；路径消失或形状改变时，新实例从全 X 开始。两个实例即使参数相同也不共享内存。rebuild 的结构校验仍在任何状态变更之前，失败保留旧网表与旧内存。

**DSP**：`result = (unsigned(a) * unsigned(b) + unsigned(c)) mod 2^W`。任一原始操作数含 X / Z，输出全 X，不做位级部分求值；三个操作数均为已知值时，窄于 W 的操作数按零扩展。乘法复用既有移位相加并只保留目标低 W 位，避免中间大整数溢出。

**BRAM `clk` 的实际限制**：为符合需求 §7.5.1 的 Bram / Dsp Data → Data 矩阵，当前 `clk` 也是 `PortKind::Data`，而兼容矩阵不允许 Clock → Data。因此 root `Clock` 源节点**不能直接连接** `Bram.clk`；当前验收用 Data `Input` 提供时钟波形。把它改成 Clock 端口或增加 Clock → Data 豁免会改变既有兼容规则，本版不做，也不声称 root Clock 可直接驱动 BRAM。

**导出**：BRAM 输出 `verilite_bram_stub` 的 `DEPTH` / `WIDTH` / `ADDR_WIDTH` 参数化模块，包含 `always @(posedge clk)` 同步写与 `assign q` 组合读；DSP 输出 `verilite_dsp_stub` 的 `WIDTH` 参数化模块与 `assign result = a * b + c`。内部 `Kind.role` 端口名映射为命名连接 `.role(...)`。这些是可读、可综合形状的行为模块。T4-01 交付时只验证导出文本与内核行为；T4-05 已补同一 emit 文本的 BRAM / DSP 联合 Icarus 夹具、16 tick 激励与 Rust golden 对照；本机 Icarus Verilog 14.0 实跑已通过，CI 独立证据仍待取得。


### 7.11 小地图（T4-02 已交付）

**全图来源与尺寸**：`ui::minimap` 每帧直接遍历当前 `CircuitGraph.nodes` 与 `wires`，位置取 `LayoutData.positions`，故视口裁剪掉的节点与连线仍进入全局缩略图。`final_node_rect` 只对已挂载节点回调，Canvas 用它观察真实宽高并按 `NodeId` 缓存历次最大值；新建或从未进入视口的节点按标题字符数、端口数与 90px 最小宽度估算。该尺寸缓存是视图状态，不写回 `LayoutData`，也不改变节点端口。

**精确视口**：`SnarlViewer::draw_background` 收到的 `viewport` 是 snarl 本帧的精确世界视口，用它和 `current_transform` 捕获的 `TSTransform` 算出屏幕矩形；不能用 Canvas 为 C-9 外扩一屏的裁剪视口代替。映射取全图节点矩形与精确视口的并集，加内边距后用单一等比缩放，非有限或退化矩形不产生映射。节点按角色色、连线按两端右侧中心到左侧中心、当前视口以半透明黄色矩形绘制；线序按端点 ID 固定，避免 `HashMap` 迭代序漂移。

**点击跳转**：小地图在 snarl 与取值片之后用前景 `Area` 绘制并只在该面板注册点击。命中内容区时反算世界中心，下一帧在 `current_transform` 仅改 `to_global.translation`，保持 scale 与 LOD 不变。跳转不提交 `CommandHistory`、不改布局位置、选择 / 成组、当前图或 `Nav` 链；Canvas 的点击判定与调色板投放显式排除小地图面板，避免同时选中节点或触发平移。换图清理旧视口与待跳转状态，`reset_view()` 重建时也不复用旧目标。

**空态与小窗口**：空图显示 `Overview` / `empty graph`，点击不产生跳转；面板目标尺寸 192×142px，可用空间不足 96×92px 时整个小地图隐藏，画布照常渲染。判据落点 `verilite-app/tests/minimap.rs` **5** 条真实 `Context::run_ui` 用例与 `ui::minimap.rs` **3** 条几何单测，覆盖裁剪下的全图保留、离屏节点点击、平移 / 缩放后的视口、模型与导航不变、空图 / 换图和小画布。无头形状验证不替代物理窗口的视觉与手感签收。


### 7.12 激励向量序列（T4-03 已交付）

**文件格式**：`.vvec` 是 UTF-8 文本，每条有效记录独占一行，格式为 `@<相对tick> [<实例/路径>] <MSB-first位串>`。允许空行、整行 `#` 注释与记录末尾的行内 `#` 注释；三个字段之间用空白分隔。相对 tick 是非负 `u64`，以点击「加载向量」时的仿真 tick 为 `base_tick`，事件的绝对 tick = `base_tick + 相对tick`，加法溢出即整次拒绝。路径每段必须是合法 Verilog 标识符，root 目标形如 `[d]`，子图目标形如 `[outer/inner/input]`；路径按 `Project::resolve_path` 解析。

**位序与目标**：文件位串按 MSB-first 书写，只接受 `0/1/x/z` 与等价大写 `X/Z`，位数必须精确等于目标 Output 端口宽度。内部 `LogicVec.bits[0]` 仍是 LSB，因此解析时反转文件字符序列。目标必须是 `NodeKind::Input`（root Input 或子图边界 Input 均可）；Clock / Reset / Enable 仍只由静态 `StimulusConfig` 管理，向量不驱动它们。工程校验与当前网表校验必须同时通过，不可解析路径、非 Input、位宽不符均整次拒绝。

**顺序与查重**：同一 `(绝对tick, 路径)` 重复写入拒绝；不同 tick 重复写同一路径允许，表现为再次触发。记录按 tick 稳定升序排列，同 tick 保持文件中的书写顺序，供同 tick 的向量写入依次应用。文件必须至少含一条有效记录，空文件报 `NoEvents`。

**生效时机**：向量写入排在同 tick 的 `ClockEdge` / `ResetAssert` / `ResetRelease` 及其他普通激励锚点之前。存在 primary clock 时，Input 写入先进入 pending，在该 tick 的上升沿提交，故写在沿 tick 的值能赶上本次采样；无 primary clock 时立即驱动，由事件推进而不空转 tick。EOF 后保持最后值，不重复执行、不自动停止仿真；加载本身也不启动运行。

**原子替换与 rebuild**：成功加载才删除旧序列及其全部未来事件、清空旧消费标记并装载新序列；解析、工程校验、绝对 tick 溢出、重复项或当前网表目标校验任一失败，旧序列、旧未来事件、仿真状态与时间全部保留。向量仅存在仿真运行态，不写入 `Project` JSON，也不改编辑 revision / applied snapshot。成功 rebuild 保留向量及原始绝对 tick，只重新武装当前 tick 尚未消费以及未来尚未消费的事件；当前 tick 已消费的事件不得重放，当前 tick 仍 pending 的事件不得误删。rebuild 前若任一目标与新网表不兼容，整次 rebuild 原子拒绝并保留旧网表、旧状态与旧序列。

**GUI 与诊断**：激励面板提供单行 `.vvec` 路径框、「加载向量」按钮、格式提示与 `路径 · 基 tick N · 剩余 R/T · 至 tick E` 状态。pending 模型或无仿真句柄时拒绝加载；IO 失败与准入失败转 `DiagCode::Other`，解析 / 校验 / 网表不兼容转 `DiagCode::ParamInvalid`，失败时已加载序列与状态保持不变。成功加载不编辑工程、不自动运行。核心判据为 `verilite-core/src/stimulus_vector.rs` **4** 条、scheduler **6** 条、`verilite-tests/tests/t4_03_stimulus_vector.rs` **7** 条，GUI 判据为 `verilite-app/tests/stimulus_vector_panel.rs` **3** 条。

---

## 8. 并发与线程模型

### 8.1 P0：主线程驱动

- egui immediate mode，主循环每帧调用 `VeriliteApp::update`。
- 仿真由主线程驱动：每帧按用户操作调用 `SimHandle::step_*`，运行中的分片每帧调一次 `SimHandle::advance_run`。
- 每帧预算 M（默认 256）；`run_cycles` 置目标并推进第一片，`advance_run` 跨帧续跑并保留剩余步数（§6.6）。
- 波形历史读取是只读查询，不阻塞。
- 每帧末尾调 `EditorHandle::take_diagnostics()` 与 `SimHandle::take_diagnostics()`，合并后汇入 `DiagnosticSink`。

### 8.2 P1：工作线程预留

- 若 B2 实测不达标，把 `Simulator` 移到工作线程。
- 主线程通过 `crossbeam-channel` 发命令，工作线程回结果。
- 波形历史用 `Arc<RingBuffer>` 共享。
- 接口不变，`SimHandle` 内部实现切换。

---

## 9. 错误处理与诊断

### 9.1 分层错误

| 层 | 错误类型 | 处理策略 |
|---|---|---|
| core 图编辑 | `EditError` | GUI 高亮 + 诊断面板（**仅 `EditError::Diagnostic` 不单独 push**；其余变体由 app 转诊断后 push） |
| core 降级 | `LowerError` | app 层转诊断后 push；失败保留旧网表 |
| core 加载 | `LoadError` | 拒绝加载 + 诊断（`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断后 push；`LoadError::InvalidProject` 的诊断由 app 汇入 Sink） |
| sim | `StepError` / `RebuildError` / `SimInitError` / `StimulusVectorError` | GUI 提示 + 诊断；`StepError` 一律暂停仿真；`RebuildError` / `SimInitError` / `StimulusVectorError` 由 app 转诊断后 push；向量加载失败不暂停 |
| frontend | `ImportError` | 拒绝导入 + 诊断（`ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 自带 `Vec<Diagnostic>`，由 app 汇入 Sink；`ImportError::Io` 由 app 转诊断后 push） |
| emit | `EmitError` | 拒绝导出 + 诊断（由 app 转诊断后 push） |
| app | `ApplyError` | 保留 pending + 诊断（由 app 转诊断后 push） |

### 9.2 `DiagCode` 生产者与严重级

| `DiagCode` | 生产者 | 严重级 |
|---|---|---|
| `ParseError` | frontend::parse、core::Project::from_json | Error |
| `MultiDriver` | sim 求值（FR-SIM-08）、编辑期（FR-SIM-13） | Warning |
| `DeltaLimit` | sim::step_* / run_reset_sequence | Error |
| `UnknownPortKind` | **保留变体，P0 无生产者**；PortKind 非法一律 `ParamInvalid` | —（保留） |
| `UnsupportedSyntax` | frontend::parse | Error |
| `WidthMismatch` | core::validate | Error |
| `VersionMismatch` | core::Project::from_json | Error |
| `LutXTableUnsupported` | core::editor::set_params、core::validate、emit | Error |
| `SubgraphReferenced` | core::editor::delete_subgraph、core::validate | Error |
| `PrimaryClockConflict` | core::editor、core::validate | Error |
| `StimulusKeyOrphaned` | core::validate（加载/导入 + 编辑期工程级复检：`NodeRemoved` / `SubgraphDeleted` / `StimulusSet`） | Info |
| `SourceNodeNotRoot` | core::editor、core::validate | Error |
| `DffParamsInvalid` | core::editor::set_params、frontend::elaborate、core::validate | Error |
| `ClockBoundaryUnconnected` | `core::lower::clock_boundary_warnings` | Warning |
| `ParamInvalid` | core::editor、core::validate、frontend::elaborate、emit、app::bridge（向量解析 / 工程校验 / 当前网表不兼容） | Error |
| `Other` | 兜底（按产生点定级，见 §6.7） | Error/Info（按产生点） |

**`WidthMismatch` 生产者只保留 `core::validate`**：`EmitError` 无位宽变体；导出位宽问题归 `ParamInvalid`。

**一致性约束（check_doc.py 可校验）**：§6.2.2 表中出现的每个 `DiagCode`，其「严重级」列必须与 §9.2 同码严重级**逐字相同**；「处置」列**以「拒绝」开头**当且仅当严重级为 `Error`（「不拒绝」「不阻止连接」均不以「拒绝」开头）。`Other`（按产生点定级，见 §6.7）与 `UnknownPortKind`（保留变体，无生产者）不参与本校验。

**诊断回传约束（成功与失败路径）（check_doc.py 可校验）**：文档中凡声称「汇入 `DiagnosticSink`」的路径，其函数（无论成功或失败分支）必须存在 `Vec<Diagnostic>` 载体（如 `LoadedProject.diagnostics`、`LoadError::InvalidProject(diagnostics)`、`GraphEditor.diagnostics` + `EditorHandle::take_diagnostics`、`SimHandle::take_diagnostics`、`StepOutcome.diagnostics`）；本约束用于把「成功与失败都回传诊断」原则钉住。

**阶段可行性约束（check_doc.py 可校验）**：§13.x 各节验收项引用的每个反引号 `DiagCode`、类型与接口，必须在该节交付表（含 prose）中**字面出现**（简称不算）；显式标注「在阶段 X 验收」的引用不计入本节。无验收行的节不适用。**匹配口径**：`T.field` 归约到宿主类型 `T`（如 `LoadedProject.diagnostics` → `LoadedProject`）；`A::b` 按全名匹配；`A::b/c` 斜杠合写拆成 `A::b` 与 `A::c` 分别匹配。中文能力名（如「诊断面板」）与 FR/OQ/NFR 编号不参与本校验。

**汇入完备性（check_doc.py 可校验）**：§6.7 表中每个 `枚举::变体`，必须在 §9.3 汇入路径中找到**有效归属**——要么被某条的全名/合写展开命中，要么其所属枚举被裸名列入且该枚举无变体被单独排除。`EditError::Diagnostic` 允许归属为「不 push，已在暂存」。**有效归属判定**：按 `；` 把每条切成段，逐段分类为归属段 / 委托段；段内再按从句细分，**排除从句（「除…之外」）优先于段分类**——同段内即使给出 push 动作，排除从句中的变体仍不计入该段归属。命中段必须对该变体给出 push 动作（直接 push 或经 app 转换后 push）；仅出现在排除从句或委托段（「自带…走…条」）中的出现**不计入归属**。委托必须写条名、不写位置，且被委托条必须字面列出该变体。

**自带声明一致性（check_doc.py 可校验）**：凡文档对 §6.7 表中所列错误枚举的变体声称「自带/不自带 `Vec<Diagnostic>`」（含以裸枚举名对全部变体的声称），必须与枚举定义相符。**判定口径**：从 §4.10（`EditError` / `LoadError` / `LowerError` / `SimInitError` / `StepError` / `RebuildError` / `ApplyError`）、§6.4（`ImportError`）、§6.5（`EmitError`）的定义提取各变体 payload 类型，payload 为 `Vec<Diagnostic>` 判为「自带」，否则判为「不自带」；再与声称极性逐条比对。极性按「自带」前是否紧邻「不」判定——「不自带」含子串「自带」，不得用 substring 命中。排除从句（「除…之外」）中的出现不构成自带性声称。**书写约束**：自带性声称必须写作「自带 `Vec<Diagnostic>`」或「不自带 `Vec<Diagnostic>`」，极性词紧邻类型字面（不得写「自带诊断」「不自带的」）；列举元素必须是 `枚举::变体` 全名或上述 9 个枚举的裸名，**不得用裸变体名**——`Diagnostic` 既是类型名又是 `EditError` 的变体名，裸名归约会误判；列举须紧邻标记（左或右皆可），以 `/` 或 `、` 连接，中间只允许「的」「变体」「（」「）」。**作用域**：本校验只覆盖 §1—§15 正文，排除 §9.2 五条断言自身；§16 起（含文末总结）不参与。非错误枚举（`NodeStimulus` / `Change` / `EntityRef` 等）不作为本校验的声称主体。**违规检测（两阶段）**：宽触发——作用域内**按 `；` 与 `。` 切句后**任一句出现「自带」且同句列举了 9 个错误枚举的枚举名或变体名（含裸变体名）者，必须能按上述书写约束提取出声称，且**该标记紧邻列举中的每个元素都须被声称覆盖**（全名归约为 1 条，裸枚举名归约为其全部变体）；整句提取不出任何声称、或列举中有元素未被覆盖（裸变体名、非错误枚举名），均判**形式违规 FAIL**，不得静默跳过；严比对——提取出的声称再逐条与枚举定义比极性，不符判**内容 FAIL**。裸变体名只用于宽触发，不参与内容比对。

### 9.3 诊断生命周期

- `Diagnostic` 最终汇入 app 层 `DiagnosticSink`；环形缓冲 10000，超限丢最旧并计数（NFR-12）。
- 汇入路径：
  - 加载/导入成功：`LoadedProject.diagnostics` → `Sink::push_many`。
  - 加载/导入失败：`LoadError::InvalidProject(diagnostics)` / `ImportError::Validate(diagnostics)` / `ImportError::Parse(diagnostics)` / `ImportError::Elaborate(diagnostics)` → `Sink::push_many`。
  - 编辑：`GraphEditor` 追加到 `EditorHandle.diagnostics`（含 Error）→ 每帧 `take_diagnostics` → `Sink::push_many`；**app 不再单独 push `EditError::Diagnostic`**，避免与暂存重复。
  - 仿真：`SimHandle::take_diagnostics` → `Sink::push_many`；**app 不重复 push `StepOutcome.diagnostics`**。
  - 降级后：`clock_boundary_warnings` → `Sink::push_many`。
  - **app 转换**：§9.1 各错误枚举中除 `EditError::Diagnostic` 之外、且不自带 `Vec<Diagnostic>` 的变体（`EditError::UnknownGraph` / `EditError::UnknownNode` / `EditError::UnknownWire` / `EditError::HistoryEmpty`、`LoadError::Json` / `LoadError::VersionMismatch`、`LowerError`、`StepError`、`RebuildError`、`SimInitError`、`StimulusVectorError`、`ApplyError`、`EmitError`、`ImportError::Io`）由 app 转 `Diagnostic` 后 → `Sink::push_many`；自带 `Vec<Diagnostic>` 的 `LoadError::InvalidProject` / `ImportError::Validate` / `ImportError::Parse` / `ImportError::Elaborate` 走「加载/导入失败」条，不重复转换；**唯一不 push 的是 `EditError::Diagnostic`**（已在 `EditorHandle.diagnostics` 中）。
- GUI 诊断面板可点击定位到节点；解析错误可定位到源码行（P1）。定位入口按 `resolve_path` 现算，解析不到的行置灰（§7.7）。
- `StimulusKeyOrphaned` 在加载时与编辑期工程级复检产生，Info 级，不阻止加载也不使编辑失败，但会出现在诊断面板与 FR-GUI-24 面板高亮。

### 9.4 失败恢复

| 场景 | 恢复策略 |
|---|---|
| 编辑校验失败 | 不改状态；诊断面板提示（全部诊断（含 Error）已进 `EditorHandle.diagnostics`，`EditError::Diagnostic` 只作失败信号与即时 UI 反馈） |
| 加载 JSON/版本失败 | 拒绝加载；当前 `Project` 不变（`LoadError::Json` / `LoadError::VersionMismatch` 由 app 转诊断后进 Sink） |
| 加载校验失败 | 拒绝加载；当前 `Project` 不变（`LoadError::InvalidProject(diagnostics)` 已进 Sink） |
| 导入校验失败 | 不改当前 `Project`；诊断面板提示（`ImportError::Validate(diagnostics)` 已进 Sink） |
| 降级失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| rebuild 失败 | 保留旧网表；`pending` 保持；诊断面板提示 |
| 向量加载失败 | 保留旧序列、旧未来事件、时间与仿真状态；诊断面板提示，不暂停仿真 |
| delta 超限（含复位中） | 返回 `DeltaLimitExceeded`；app 转诊断并暂停仿真 |
| `run_cycles` 超上限 | 返回 `RunCyclesLimitExceeded`；整次请求拒绝，一步不推进、`pending_remaining` 与网表状态不变；app 转诊断并暂停仿真（§6.6） |
| 无主时钟调 `step_cycle` | 返回 `NoPrimaryClock`；GUI 提示改用 `step_event` |

---

## 10. 持久化

### 10.1 项目文件格式

项目文件扩展名 `.verilite.json`（设计侧决定，D-08；需求仅要求「JSON 项目文件」）。

```json
{
  "version": 1,
  "root": 0,
  "next_graph_id": 2,
  "graphs": {
    "0": {
      "id": 0, "name": "top",
      "nodes": { "0": { "kind": "Clock", "name": "clk_src", "ports": [], "params": "None" } },
      "wires": {}, "ports": {},
      "layout": { "positions": { "0": [100.0, 100.0] }, "collapsed": [], "viewport": { "center": [0.0, 0.0], "scale": 1.0 }, "bookmarks": [] },
      "next_node_id": 1, "next_wire_id": 0, "next_port_id": 0
    },
    "1": { "id": 1, "name": "counter", "nodes": {}, "wires": {}, "ports": {}, "layout": { "positions": {}, "collapsed": [], "viewport": { "center": [0.0, 0.0], "scale": 1.0 }, "bookmarks": [] }, "next_node_id": 0, "next_wire_id": 0, "next_port_id": 0 }
  },
  "stimulus": {
    "clock": { "[clk_src]": { "period_cycles": 1, "primary": true, "running": true } },
    "reset": { "[rst]": { "active_low": false, "value": "Zero" } },
    "enable": { "[en]": { "value": "One" } },
    "inputs": { "[d]": { "width": 4, "bits": ["Zero","One","Zero","One"] } },
    "removed_instance_keys": [ { "path": "[counter]", "graph": 1 } ]
  }
}
```

> **注**：本示例刻意含孤键（`[rst]`/`[en]`/`[d]`/`[counter]` 在示例图中无匹配实例）以展示 `StimulusKeyOrphaned` 的产生；正常项目无此诊断。

### 10.1.1 ID 与键的序列化约定

**ID 形态**：作为 JSON **值**时为 `number`（`"root": 0`）；作为 map **键**时为十进制字符串（`"graphs": { "0": {...} }`）。

**`InstancePath` 形态**：手工实现 `Serialize`/`Deserialize`，序列化为字符串 `"[outer/inner/node]"`；反序列化去首尾 `[` `]`，按 `/` 切分；空路径 `"[]"` 不合法（`validate` 拒绝）；节点名不得含 `/`、`[`、`]`（`ParamInvalid`）；`RemovedInstanceKey.path` 同形。

**`Logic4` / `LogicVec` 形态**：`Logic4` 为 `"Zero"`/`"One"`/`"X"`/`"Z"`；`LogicVec` 为 `{ "width": u32, "bits": [Logic4, ...] }`。

**确定性序列化**：`serde_json::to_string_pretty`；所有 map 键序列化时按键排序输出；无尾随空格；**目的：使项目文件保存→加载→保存字节一致**（FR-PRJ-01）。

**fixture 等价判定**：**按需求 §9.2.1 结构比较**（Lut 按需求 §9.2.3 功能等价），**不比字节**。

**不序列化字段**：`CircuitGraph.name_index`（`#[serde(skip)]`）。

**必须存在的字段**：`version`；缺失视为 `LoadError::Json`。

### 10.2 版本迁移

- P0：`version` 不匹配 = 拒绝 + `VersionMismatch`。
- P1（阶段 3）：`migrate_v1_to_v2` 等；迁移后立即 `validate`。**T3-08 / T3-10 已交付**：当前版本为 **2**，v1 与 v2 尚无字段差异，迁移只把 `version` 改为 2，再重建每图 `name_index` 并执行 `check_all`；来源版本不是 1 一律 `VersionMismatch { expected: 1 }`，含 Error 的迁移结果走 `InvalidProject`。全部 **34** 份互逆夹具逐份验证「v1 直接加载拒绝 → 显式迁移成功 → 序列化结构除版本外不变 → 迁移后仍可导出回读」。

### 10.3 波形导出

**T4-04 已交付**：`verilite_app::waveform_export` 从已应用的 `SimHandle` 历史生成 VCD / CSV，波形面板提供路径框与「导出 VCD」「导出 CSV」入口。只导出 **root 图的已连接 net**，子图实例路径不在本阶段；收集逻辑与画布回显同源，按 `SignalId` 升序，**不受波形绘制 `MAX_TRACES = 64` 限制**。每个 net 保存内核 `query_waveform` 的 `(tick, LogicVec)` 变化点；tick 是唯一时间权威，不重新推算 phase / delta，也不修改工程、revision、applied snapshot、仿真状态或时间。

**文件准入与诊断**：空路径 → 模型 pending → 无仿真句柄 → 非 root 图 → 当前图不存在 → 渲染并写文件，按此顺序拒绝；所有拒绝与 IO 失败均向 `DiagnosticSink` 推送 `DiagCode::Other`。pending 与无句柄统一提示先「应用修改」；非 root 明示本阶段只导出 root；准入拒绝不触碰目标文件；写入失败报告 `Other`，不承诺原子替换。成功与失败都不推进仿真。

**VCD 合同**：

- UTF-8 / LF，恰好一个末尾换行；`$timescale 1ns $end`，约定 **1 个 VCD 时间单位 = 1 个仿真 tick**；`$scope module top $end`。
- 每个 net 声明 `$var wire <width> <id> <name> $end`。id 由信号序号确定性地映射为 94 个可打印 ASCII 字符（`!` 到 `~`）的 94 进制串，0 / 93 / 94 分别为 `!` / `~` / `!"`，超过 94 个信号仍唯一。
- 显示名中的空白、`$`、控制字符与非 ASCII 字符替换为 `_`；清洗后重名按出现顺序追加 `_2`、`_3`，保证声明名唯一。
- 1 bit 变化写为 `<0|1|x|z><id>`；多 bit 写为 `b<MSB-first 位串> <id>`。`LogicVec.bits[0]` 是 LSB，导出必须反序；X / Z 原样保留。
- `$dumpvars` 后按 tick 升序、同 tick 按信号顺序输出，每个变化单独一行；tick 只在变化时写 `#<tick>`。空信号集仍输出完整合法空 dump。

**CSV 合同**：

- UTF-8 / LF，恰好一个末尾换行；表头固定为 `tick,cycle,signal,value`，每个历史变化一行。
- 行按 tick 升序、同 tick 按信号顺序；值为小写 MSB-first `0/1/x/z`；信号名按 CSV 规则转义逗号、引号与 CR / LF。
- 有 primary 时钟时，完整周期为 `2 * period_cycles` tick，`cycle = tick / (2 * period_cycles)`；无 primary 时钟或周期溢出时 cycle 为空。tick 始终原样写出，cycle 只是辅助列。

**判据与边界**：4 条渲染 / 准入单测、4 条真实 `SimHandle` 历史的解析级对照与 2 条真实 GUI 入口判据通过，覆盖 golden、X/Z、多 bit 位序、超过 94 个 id、CSV 引号、超过绘制上限、pending / 无句柄 / 非 root / IO 拒绝及无副作用。本机已用 Icarus Verilog 14.0 完成 T4-05 行为 VCD 与 golden、Verilite VCD / CSV 的三源对照；该证据不替代 CI 与人工验收。未新增第三方依赖。

---

## 11. 性能策略

### 11.1 仿真性能

| 目标 | 策略 |
|---|---|
| B2：1012 节点 × 10000 周期 ≤ 1s | 事件驱动；只求值受影响节点；同 tick 信号与锚点分堆；实例路径共享 `Arc`；输出 net / 位宽、输入 net、Reset / Enable net 预索引；稠密 ID 用 `Vec`、稀疏 ID 回退哈希；原语位运算与求值使用 `SmallVec` / 复用缓冲 |
| delta 上限 | 默认 1000；达上限报错 |
| 波形历史 | 每 net 最多 10000 个变化点的 `VecDeque`；写入时裁剪，查询时才合并连续切片，避免每次记录都搬移（FR-SIM-06） |

### 11.2 渲染性能

| 目标 | 策略 |
|---|---|
| B1：1000 节点、2000 连线，帧时间 ≤ 16ms | 视口裁剪；文本缓存；LOD 三档 |
| **FR-GUI-06 阶段 0 自测：500 节点，帧时间 ≤ 33ms** | 阶段 0 用内置帧计时器验证 |
| 缩放/平移 | 世界坐标 → 屏幕坐标；命中半径 8px |
| 大图 | 节点包围盒预计算；连线低分段贝塞尔 |

**帧计读数与分段复位**：顶栏 `frame: … (peak …, 掉帧 …)` 来自生产 `FrameMeter`（判据见 11.5 节 B1 行）。`frame` 是时间常数 1ms 的 EMA，`peak` 为启动以来单帧最大 CPU 构建时间，`掉帧` 统计 >10ms 的单帧。`F9` 将三项从零重新累计，供 B1 物理窗口按相位读取 `peak` / `掉帧`；复位只清计数器，不动工程、仿真与画布状态。

### 11.3 内存

| 目标 | 策略 |
|---|---|
| B5：B2 运行 10000 周期后 RSS ≤ 500MiB | 每 net 最多 10000 个变化点；`FlatNetlist` 紧凑布局；避免每事件分配；保留 `EditorHandle.applied_snapshot`，用 `sysinfo` 采当前进程 RSS |
| B3：项目加载 ≤ 1s | JSON 流式解析；`name_index` 加载后一次性重建；无头 egui 首帧就绪代理覆盖 GUI 构建与完整 UI pass |

### 11.4 启动策略（B4：≤ 2s）

| 策略 | 说明 |
|---|---|
| **不加载上次项目** | 冷启动直接进空工程/欢迎页；最近项目异步加载 |
| **wgpu 后端探测** | DX12 → Vulkan → WARP；每后端超时（默认 500ms），超时降级 |
| **字体/纹理懒加载** | 首帧只加载主字体；图标集与波形纹理按需 |
| **UI 中文字体** | 内嵌 Noto Sans SC Regular（OFL-1.1）作为 Proportional / Monospace 回退，应用入口由 `fonts::install` 注册，不依赖系统字体；字形覆盖由 `fonts::tests::bundled_font_covers_chinese_ui_text` 回归，许可证原文随仓库在 `verilite-app/assets/fonts/OFL.txt` |
| **`egui-snarl` 首帧简化** | 首帧只建视口，不预建节点缓存 |
| **打点** | `main` 入口到主窗口首帧时长，app 内建计时器记录 |

### 11.5 基准测试归属

| 基准 | 工具与入口 | 固定口径与验收边界 |
|---|---|---|
| B1（渲染帧时间） | `runtime_bench b1`；真实无头 egui 帧循环 + 生产 `FrameMeter` | 1000 节点 / 2000 连线，100%、50% 与纵向滚动各 300 帧（按 60Hz 折合每相位 5s），每相位及总体的 mean / peak ≤ 16ms。只测 UI pass 的 CPU 形状构建，不含 tessellation、GPU 呈现与物理窗口输入；物理窗口签收仍归 M4。物理窗口读数用同一 `FrameMeter`：每相位 `F9` 复位后读 `peak` / `掉帧`，`peak` ≤16ms 同时覆盖 mean（mean ≤ peak，复位见 11.2 节）；60fps 录屏相邻帧差不再作为判据——采样下限 16.67ms 无法判定 ≤16ms |
| B2（仿真吞吐） | `cargo bench -p verilite-tests --bench b2_b3` | 固定 1012 节点：200 LUT + 200 DFF + 600 P0 运算 + 10 Input + Clock + Output；2001 连线，10 个 Input 各按 10% 周期翻转，10000 个主时钟周期。每周期推进后由基准消费事件，模拟 app 生命周期且不削减逻辑工作；总时间 ≤ 1s |
| B3（加载时间） | criterion 的 `B3 project load` + `runtime_bench b3` | criterion 测 `Project::from_json` 的版本检查、结构反序列化与 `name_index` 重建；`runtime_bench b3` 再从同一 JSON 构造完整无头 GUI 并跑到首帧可交互代理，分别记录 parse / construct / first frame / total。两者均 ≤ 1s，但不含进程启动、GPU 呈现与物理窗口可见性，参考机型仍需人工加载签收 |
| B4（启动时间） | `VERILITE_STARTUP_OUTPUT=... verilite.exe`；`main` 首句打点，首帧 UI 完成时写 JSON 并退出 | 记录进程入口到首帧 UI 构建的 CPU 代理时间，≤ 2s；不把窗口实际呈现或用户可见时间冒充为已测 |
| B5（内存） | `runtime_bench b5`；`RssSampler` 采当前进程 | 使用 B2 工程与激励，保留 `EditorHandle.applied_snapshot`，运行 10000 周期并消费事件；每 net 历史上限 10000，采 baseline / 加载后 / 运行后 RSS，运行后 ≤ 500MiB |

**夹具与复现**：`verilite-tests/src/benchmark.rs` 是 B1/B2 唯一生成器，`src/bin/generate_benchmarks.rs` 生成并校验提交的 `benches/data/b1.json` / `b2.json`；四条单测钉形状、 stimulus 时序、JSON 字节一致与 32 周期推进；`runtime_bench b3` 补 B3 的 GUI 首帧就绪代理。`.github/workflows/nightly-performance.yml` 在 Windows 运行 B1—B5 并上传 JSON、criterion 结果与环境元数据；`continue-on-error: true` 仅表示趋势作业不阻塞，不豁免 §13.6 的 M4 达标判定。

**2026-11-28 B3 补充代理**：当前非参考开发机运行 `runtime_bench b3`，B2 JSON 解析 **12.489ms**、GUI 构造 **1.334ms**、首帧 **73.728ms**、总时间 **87.551ms**，第二帧累计 **124.137ms**；1012 节点 / 2001 连线。该读数只验证测量链有效，不替代 i5-12400 / 16GB / 1920×1080 参考机型结果或人工签收。

**2026-11-24 本机自动测量**：B1 总体 mean **1.10ms** / peak **3.25ms**，最慢相位 mean **1.96ms** / peak **3.25ms**；B2 中位数 **845.54ms**（95% 区间 **815.55—872.48ms**）；B3 中位数 **6.75ms**；B4 入口到首帧 UI **394.65ms**；B5 运行后 RSS **405,770,240 bytes（386.96MiB）**，10000 周期仿真 **835.01ms**，1011 个已连接 net 共 **1,208,143** 个历史变化点。五项自动代理均在阈值内，但 **B1/B4 仍需物理窗口测量与人工签收，TX-03 不等于 M4 已验收**。

---

## 12. 测试策略

### 12.1 单元测试

| 模块 | 覆盖 |
|---|---|
| `core::logic` | 四态真值表、`LogicVec` 运算 |
| `core::editor` | 增删改、级联删除、改名迁移、撤销/重做、`revision` 自增（含 undo/redo）、`diagnostics` 暂存 |
| `core::validate` | §6.2.2 全部校验项；`check_all` / `check_incremental_all` 不判定成败；`check` / `check_incremental` 仅 Error 失败；`StimulusKeyOrphaned` Info 不拒绝 |
| `core::lower` | 两层嵌套、Clock 边界、多驱动、`removed_instance_keys`、`clock_boundary_warnings` |
| `core::project` | 序列化/反序列化、确定性（同输入两次保存字节一致）、版本拒绝、`LoadedProject.diagnostics` 含 Info、`LoadError::InvalidProject(diagnostics)` 携带全量；`LoadError::Json` / `VersionMismatch` 由 app 转诊断；v1→v2 显式迁移、来源版本严格检查、名称索引重建与迁移后全量校验（T3-08 / T3-10 已交付） |
| `sim::eval` | 每原语求值（11 种 P0 运算 + 9 种 P1 运算 + LUT）、位宽规则与 X/Z 传播、多驱动 X + Warning |
| `sim::schedule` | delta cycle、主时钟推进、无主时钟、空队列返回空 `StepOutcome` |
| `sim::reset` | 五步复位序列、同步/异步、无主时钟分支、delta 超限返回 Err |
| `frontend::parse` | V1—V5 五份样例（需求 §9.1.2）解析为 `Ast`：模块头的 ANSI / 非 ANSI 两种端口风格、8 种门级原语、位置式与命名式实例化连接、`assign`、`always` 的两种体、运算符优先级与结合性；拒收样例逐条断言 `ParseError` 或 `UnsupportedSyntax` 及文件 / 行 / 列；`begin` / `end` 单语句等价拼写（阶段 2，T2-02 已交付） |
| `frontend::elaborate` | V1—V5 五份样例全部展开为 `Project`（V2 自 T2-06 起在隐式扩展处插 `Resize`，不再是拒收锚点）：层次保留与 `instance_paths`、参数特化去重与图名、门级原语降级、表达式节点树、`always` → `Dff` 与需求 §4.6.10 归一化、多驱动保留为多条 wire；root 保留名 `input` 端口识别为 `Clock`/`Reset`/`Enable` 源节点、激励默认值与 primary 按端口声明顺序置位；子图边界按用法推断 `PortKind`（敏感列表 → Clock、复位条件 → Reset、Output 纯直通传递）、父图实例端口同步、竞争推断出 `ParamInvalid` 且回显识别提示、推断经降级贯通到时钟边界警告；宽度适配按位宽判 mode（窄→宽 `ZeroExtend`、宽→窄 `Truncate`）、LHS→RHS 回传与嵌套递归、位选源先 `Slice` 再 `Resize`、实例输入侧适配而输出侧仍拒收；拒收样例逐条断言 `DiagCode` 与文件 / 行 / 列（阶段 2，T2-03 / T2-04 / T2-05 / T2-06 已交付，**63** 个用例，正向判据全部零豁免） |
| `frontend::import` | 成功时返回 `LoadedProject`；`diagnostics` 与 `check_all` 结果逐项一致（干净样例为空集；多驱动样例含 `MultiDriver` Warning）；失败时 `ImportError::Validate(diagnostics)` / `ImportError::Parse(diagnostics)` / `ImportError::Elaborate(diagnostics)` 携带全量（阶段 2；多驱动样例 P1）。**T2-07 已交付**：判据落 `verilite-tests/tests/t2_07_import.rs` **7** 个用例——五份夹具的 `diagnostics` 与 `check_all` 逐项相等且为空集、多驱动样例 Ok + 恰一条 `MultiDriver` Warning 且无 Error、`Io` / `Parse` / `Elaborate` / `Validate` 四类失败各按其形状命中、`Err` 分支向量长度恒 1 且 `source.file` 是 basename。本行「多驱动样例 P1」的标注与 T2-07 属 P0 之间的口径归属已在 §13.4 的 T2-07 行与 CHANGELOG 登记，留给作者定 |
| `emit::emit` | **T3-01 / T3-11~T3-16 已交付，T4-01 升级行为节点**：确定性导出、六种源与边界、十一种组合 / 位操作、九种 P1 运算、BRAM 同步写 / 组合读与 DSP 模宽乘加行为模块、四种 P0 DFF 与可读 Async-Reset、Lut SOP、Submodule 命名连接；`verilite-emit/src/emit.rs` **64** 条单测覆盖映射与拒收 |

### 12.2 golden 回归

V1—V5 各有一份 Icarus testbench、golden 表与 Rust 对照；组合夹具另以 `.vvec` 驱动同一组输入。golden 采样取每个 tick 的最后变化，校验信号集合、精确位宽、MSB-first 四态与 tick 严格递增；时钟夹具按 `2N` 对齐上升沿后的 `$strobe` 输出。

**阶段 1a 计数器 golden 已由真实工具核对**：`verilite-tests/fixtures/waveform/counter4.v` 定义这张 Icarus testbench（`always #1 clk = ~clk`，每个上升沿 `$strobe` 一行），`counter4.golden.txt` 是 16 行沿序表，第 N 行对应 Verilite 的 tick `2N`。`verilite-tests/tests/phase1a_counter.rs` 除取例外还判沿间隔。2026-11-27 本机 Icarus Verilog 14.0 实跑与入库表逐行一致；后续仍以 testbench / golden 为基准，不得改表迁就仿真结果，CI 须独立留证。

**T4-05 基础设施已交付**：`verilite-tests/fixtures/waveform/` 现存 counter4、V1—V5 与 T4_05_behavior 共 **7** 个 Icarus testbench、**7** 份 golden 表；V1 / V2 / V4 / V5 与 T4_05_behavior 另有 **5** 份 `.vvec`。`verilite-tests/tests/t4_05_golden.rs` 的 **5** 条跨 crate 判据复用阶段 2 的 Verilog 源文件，经 `import → lower_to_flat → load_stimulus_vector → step_event/step_delta/step_cycle → query_waveform` 对比入库表；原 `phase1a_counter.rs` **4** 条 counter4 判据保留。该批对照暴露并修复了同 tick 多次 Input 写入后的过期组合快照回写，修复契约见 §7.2，调度器文件零改动。

**BRAM / DSP 联合对照已落地**：`T4_05_behavior.v` 的设备前缀由真实 `emit()` 生成，包含 `verilite_bram_stub`、`verilite_dsp_stub` 与顶层联合模块；`t4_05_behavior.rs` 的首条跨 crate 判据逐字节比较该前缀，防止夹具漂移，并以同一份 16 tick `.vvec` 驱动 `lower_to_flat` 后的 Simulator，按 golden 校验 `q` / `result` 的精确位宽和四态波形。覆盖未写读 X、同步写、组合读、Z 写入 / 读出、X 地址、模宽乘加、X 传播与同地址 write-first；Icarus testbench 复用同一组输入和 golden，本机实跑已通过，CI 仍须独立留证。

**VCD / CSV 工具级对照已实跑通过**：行为 testbench 以 `+dump_vcd +vcd=<path>` 让 Icarus 生成波形，`$dumpvars` 只取测试台顶层。`tools/check_waveform.py` 用 Python 标准库解析 VCD 声明、时间戳、标量 / 向量变化与 CSV 行，按同一组 golden tick 同时比较 Icarus VCD、Verilite VCD 和 Verilite CSV，并要求 Verilite 两格式变化点逐项一致；`t4_05_behavior.rs` 的第二条判据逐字节核对入库波形。真实 Icarus 头部采用多行 `$timescale` 并含 `$comment` / `$dumpall`，缩短向量按 VCD 规则扩展（前导 0/1 补 0，x/z 自扩展）；解析器已据此修正。`tools/test_check_waveform.py` 现有 **53** 条标准库回归，golden / 波形双检查器合计 **66** 条；本机三源对照 PASS，CI 仍须独立执行。

**独立 Icarus 校验已在本机实跑**：`tools/check_golden.py` 以 `iverilog -g2012` 编译 counter4、V1—V5、T4_05_behavior 共 **7** 个 testbench，运行 `vvp` 后规范化空白与注释并逐行 diff golden；`tools/check_waveform.py` 校验输入后执行 VCD 导出与三源语义对照。2026-11-27 本机 Icarus Verilog 14.0 结果为 **7/7 文本 golden PASS**、T4-05 **Icarus VCD PASS**；Python 标准库回归 **88/88**。缺输入、空表、解析异常、编译 / 运行失败与任何差异均非零退出；缺工具仍是退出码 2，工具调用保留 **120** 秒超时。**本机实跑不替代 Ubuntu CI 实跑，也不关闭 T4-05 / M4。**

**Icarus 工具启动失败已收口**：`tools/check_golden.py` 与 `tools/check_waveform.py` 的 `run()` 原先只捕获 `TimeoutExpired`，`shutil.which` 已找到工具但 `subprocess.run` 抛 `PermissionError` 等 `OSError` 时仍会逃逸 traceback；现在启动错误折成退出码 127 的 `CompletedProcess`，golden 按七例逐一点名 `iverilog exited 127` / `vvp exited 127` 并汇总失败，波形检查器也为编译 / 运行非零退出补上 `FAIL:` 前缀。两套测试各补 **1** 条启动错误回归。

**Icarus 子进程输出解码已收口**：`tools/check_golden.py` 与 `tools/check_waveform.py` 原先以 `text=True` 的严格 UTF-8 解码捕获 `iverilog` / `vvp` 的 stdout / stderr；工具输出含非 UTF-8 字节时，`UnicodeDecodeError` 会绕过启动错误处理并让整份报告只剩 traceback。现两套 `run()` 统一传入 `errors="replace"`，无效字节转成 replacement character 后继续按退出码、编译 / 运行输出和 golden diff 判定。两套测试各补 **1** 条回归；检查器输出流后续再补 **1** 条真实 ASCII 回归，当前 golden 扩为 **13** 条、波形扩为 **23** 条，双检查器合计 **36** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**检查器输出流编码已收口**：子进程替换解码只保证工具字节能读成字符串；若检查器自身的 stdout / stderr 是 ASCII 等严格编码，后续 `print` 仍会因 U+FFFD 抛 `UnicodeEncodeError`。现两套检查器在 `main()` / `run_icarus()` 入口把当前输出流重配置为 `errors="replace"`，诊断正文以 `?` 落盘，不再以打印异常吞掉 FAIL。`tools/test_check_golden.py` 与 `tools/test_check_waveform.py` 各补 **1** 条真实 ASCII 流回归，golden 扩为 **13** 条、波形扩为 **23** 条，双检查器合计 **36** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**golden 表读取失败已收口**：`tools/check_golden.py` 原先只在发现 Icarus 前检查 golden 文件是否存在，真正执行 `read_text(encoding="utf-8")` 时若表损坏会逃逸 `UnicodeDecodeError`，使整份七例报告以 traceback 中断；现在读取阶段捕获 `OSError` / `UnicodeError`，按用例输出 `FAIL: <name>: cannot read golden table ...` 并继续汇总，最终以退出码 1 阻塞。`tools/test_check_golden.py` 补 **1** 条非 UTF-8 golden 回归，现扩为 **13** 条（另有工具启动失败、子进程输出替换解码与检查器输出流编码各 **1** 条回归）；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**文档检查器的 git 层已收口**：`tools/check_doc.py` 依赖 `git` 读取上一提交以做 A6 / A6 前置 / A7 反向的版本比对，此前缺少 `git` 可执行文件时 `subprocess.run` 抛 `FileNotFoundError`，整份 **23** 条断言报告随之消失，只剩 Python traceback 而没有任何 FAIL 文本；现由 `git()` 捕获 `FileNotFoundError`、`TimeoutExpired` 和其余 `OSError`，并统一返回退出码 127，让这三条按既有「无法解析 prev_commit」判定给出点名 FAIL，git 调用同时带上 **20** 秒超时上界。`tools/test_check_doc.py` 以 Python 标准库固化该退化的 **6** 条回归：缺 git、git 挂起与 git 启动被拒的非零码退化、无 git 时 `prev_commit()` / `old_fr4()` 的返回值、真实 git 调用成功，以及在完整历史上复跑 **23/23** 断言（浅克隆与缺 git 环境跳过，避免在只取单提交的 job 里自毁）。

**文档检查器的输入预检已补齐**：`tools/check_doc.py` 原先在模块导入时直接构造四份检查对象，`docs/` 下任一文档缺失会抛 `FileNotFoundError`、存在但不可读会抛 `PermissionError` 等 `OSError`、非 UTF-8 会抛 `UnicodeDecodeError`（本机透明加密层确实会产出这类损坏文件），三者都发生在任何断言计算之前，CI 只剩 traceback 而没有一行 FAIL 文本；现在导入前先逐份确认检查对象是普通文件、能够读取且可按 UTF-8 解码，缺失、不可读或损坏分别点名并以退出码 1 阻塞，不可读给出系统错误原因，损坏给出字节偏移，并把 `tools/test_check_doc.py` 扩为 **14** 条（新增该预检 **3** 条、额外项退出码 **2** 条、ASCII 输出流 **1** 条、读取失败 **1** 条、git 启动异常 **1** 条与 A5b 源文件读取失败 **1** 条）。三套检查器安装前 CI 自测合计 **50** 条；A5b 这类不计入 23 条的额外项 FAIL 也阻塞退出码，SKIP 不阻塞。

**文档检查器输出流编码已收口**：上一轮只覆盖 `check_golden.py` 与 `check_waveform.py`；`tools/check_doc.py` 仍直接把中文断言报告写入当前 stdout / stderr，严格 ASCII 流会先抛 `UnicodeEncodeError`，使 **23** 条判定与 FAIL 汇总一起消失。现 `main()` 入口把两个输出流重配置为 `errors="replace"`，诊断正文以 `?` 落盘并继续按既有计数与退出码收口。`tools/test_check_doc.py` 补 **1** 条真实 ASCII 流回归，文档检查器扩为 **14** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**文档检查器的读取失败已收口**：`tools/check_doc.py` 原先用 `path.is_file()` 判定检查对象存在，随后只对 `read_bytes()` 的 UTF-8 解码捕获 `UnicodeDecodeError`；文档存在但被权限拒绝、被同名目录替换或底层 I/O 故障挡住时，`PermissionError` / `OSError` 仍会逃逸，四份输入连一条 `FAIL:` 都来不及输出。现在把字节读取与 UTF-8 解码分开收口，按文档点名 `FAIL: document ... cannot be read: ...` 并继续检查其余输入，最终以退出码 1 阻塞。`tools/test_check_doc.py` 补 **1** 条真实读取失败回归，文档检查器扩为 **14** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**文档检查器的 git 启动异常已收口**：`git()` 此前只把缺 `git` 与调用超时折成退出码 127；`git` 路径可解析但 `subprocess.run` 被拒绝启动时，`PermissionError` 仍会逃逸，A6 / A6 前置 / A7 反向来不及输出历史退化 FAIL。现在额外捕获进程启动阶段的其余 `OSError`，以 `git failed to start: ...` 作为 stderr 返回并给出退出码 127，让既有 prev_commit 失败路径继续汇总。`tools/test_check_doc.py` 补 **1** 条真实启动拒绝回归，文档检查器扩为 **14** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**波形检查器的 CSV 解析异常已收口**：`tools/check_waveform.py` 的 `main()` 原先只把 VCD / CSV 读取与语义校验的 `OSError` / `ValueError` 折成 `FAIL:`；CSV 字段超过 Python `csv` 默认字段上限时，`csv.DictReader` 抛出的 `csv.Error` 不属于二者，整份 VCD / CSV 对照只剩 traceback。现在单独捕获 `csv.Error`，输出 `FAIL: cannot parse Verilite CSV: ...` 并返回退出码 1；其他读取与语义诊断口径不变。`tools/test_check_waveform.py` 补 **1** 条超长字段回归，波形检查器扩为 **23** 条；双检查器合计 **36** 条，三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**A5b 源文件读取失败已收口**：`tools/check_doc.py` 的 A5b 原先直接对 `verilite-core/src` 下每个 `.rs` 文件调用 `read_text(encoding='utf-8')`；任一源文件非 UTF-8 或不可读时，`UnicodeDecodeError` / `OSError` 会逃逸出 A5b，`main()` 只记成 `EXCEPTION ...`，既没有文件名也没有字节偏移，后续源文件也不再扫描。现在按文件分别捕获 `UnicodeDecodeError` 与 `OSError`，逐项输出 `FAIL: source <相对路径> is not valid UTF-8 at byte <偏移> (...)` 或 `FAIL: source <相对路径> cannot be read: <原因>`，并继续扫描其余 `.rs` 文件；INFO 汇报扫描文件数、读取失败数与 GUI 引用数。A5b 仍不计入 **23** 条，但任一 FAIL 照旧阻塞退出码 1。`tools/test_check_doc.py` 补 **1** 条同时覆盖非 UTF-8 与权限拒绝的回归，文档检查器扩为 **14** 条；三套检查器安装前 CI 自测合计 **50** 条，本机 **50/50** 通过。

**A5b 源目录预检已收口**：`tools/check_doc.py` 的 A5b 原先把 `verilite-core` 是否存在当成唯一前置；crate 在而 `src` 缺失或不是目录时，`rglob` 返回空集并让 A5b 以「扫描 0 个 .rs 文件」无声通过；`src` 存在但遍历被权限拒绝时，`PermissionError` 会直接逃逸出 A5b，报告只剩 `EXCEPTION`。现在 crate 存在后再确认 `src` 必须是目录，缺失或非目录点名 `FAIL: source directory verilite-core/src is missing or not a directory`；`rglob('*.rs')` 的 `OSError` 单独捕获并点名 `FAIL: source directory verilite-core/src cannot be scanned: <原因>`；两者都汇报扫描 0 个 .rs 文件、读取失败 0、GUI 引用 0，并照旧以退出码 1 阻塞。crate 本身不存在仍记 SKIP。`tools/test_check_doc.py` 补 **1** 条覆盖缺失源目录、同名普通文件与遍历拒绝的回归，文档检查器扩为 **15** 条；三套检查器安装前 CI 自测合计 **51** 条，本机 **51/51** 通过。

**波形检查器的输入解码失败已点名**：`tools/check_waveform.py` 原先在 `golden_samples()` / `main()` / `run_icarus()` 中直接调用 `read_text(encoding='utf-8')`；golden 表、Verilite VCD / CSV 或 Icarus VCD 非 UTF-8 时，`UnicodeDecodeError` 虽由既有 `ValueError` 捕获并退出 1，但 FAIL 只有 codec 文本，没有输入路径，VCD 与 CSV 的诊断完全相同。现新增 `read_utf8(path, label)`，逐项输出 `FAIL: <标签> <路径> is not valid UTF-8 at byte <偏移> (<原因>)`，读取类 `OSError` 也带上标签与路径；golden 表、Verilite VCD / CSV、Icarus VCD 四个入口统一使用。`tools/test_check_waveform.py` 补 **1** 条同时覆盖四类输入的点名回归，波形检查器扩为 **24** 条；golden / 波形双检查器由 **36** 条改为 **37** 条，三套检查器安装前 CI 自测合计 **52** 条，本机 **52/52** 通过。

**波形变化点的时序回退已拒绝**：`tools/check_waveform.py` 原先按文件顺序记录 VCD / CSV 变化点，同一信号的 tick 回退时仍被接受；探针构造末尾 `17 → 16` 的 result 变化，修复前 `--verilite-only` 返回 0，因为采样器在较晚 tick 处提前停止，回退变化被静默忽略。现新增 `record_change()`，VCD 标量与向量、CSV 三条写入路径统一校验同信号时间戳单调不减，回退时输出 `FAIL: VCD/CSV signal <名称> tick <当前> precedes tick <前值>` 并以退出码 1 阻塞；相同 tick 仍允许多个变化。`tools/test_check_waveform.py` 补 **1** 条同时覆盖 VCD 与 CSV 的回归，波形检查器扩为 **25** 条；golden / 波形双检查器由 **37** 条改为 **38** 条，三套检查器安装前 CI 自测合计 **53** 条，本机 **53/53** 通过。

**CSV 多余字段已拒绝**：`tools/check_waveform.py` 的 `parse_csv()` 原先只检查四个必需字段是否缺失；表头仍为 `tick,cycle,signal,value`、数据行却多出列时，`csv.DictReader` 把多余值放入 `None` 键，既有检查静默忽略它，探针给每条数据追加 `,unexpected` 后 `--verilite-only` 修复前返回 0。现先检查 `None` 键并输出 `FAIL: CSV row has unexpected extra fields: ['unexpected']`，以退出码 1 阻塞；缺字段、信号语义与合法四列表格口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖解析器与 `main()` 的回归，波形检查器扩为 **26** 条；golden / 波形双检查器由 **38** 条改为 **39** 条，三套检查器安装前 CI 自测合计 **54** 条，本机 **54/54** 通过。

**golden 重复信号字段已拒绝**：`tools/check_waveform.py` 的 `golden_samples()` 原先用 `dict()` 汇总每行 `名称=值`，同一 tick 重复出现 `q` 时后值覆盖前值；探针把首行改成 `1 q=1111 q=xxxx result=0100`，矛盾的 `1111` 被静默忽略，`--verilite-only` 修复前仍返回 0。现逐字段构建映射，重复信号输出 `FAIL: golden tick 1 repeats signal q` 并以退出码 1 阻塞，缺 `=` 也给出点名失败；合法 golden 表与四态位宽口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖解析器与 `main()` 的回归，波形检查器扩为 **27** 条；golden / 波形双检查器由 **39** 条改为 **40** 条，三套检查器安装前 CI 自测合计 **55** 条，本机 **55/55** 通过。

**非十进制 tick 写法已拒绝**：`tools/check_waveform.py` 原先在 golden、VCD 与 CSV 三处直接调用 `int()`；Python 会接受 `1_6`、`+16`、Unicode 数字等非标准写法，探针把 CSV 的 `16` 改成 `1_6` 后，`--verilite-only` 修复前仍按 tick 16 比较并返回 0。现新增 `parse_tick()`，只接受 ASCII 十进制数字，分别输出 `FAIL: invalid golden/VCD/CSV tick '<原文>'` 并以退出码 1 阻塞；合法 tick、前导零与时间顺序口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖三种格式与 `main()` 的回归，波形检查器扩为 **28** 条；golden / 波形双检查器由 **40** 条改为 **41** 条，三套检查器安装前 CI 自测合计 **56** 条，本机 **56/56** 通过。

**VCD 全局时间轴回退已拒绝**：`parse_vcd()` 原先只用 `record_change()` 检查每个输出信号的变化点，未检查 `#<tick>` 指令本身的全局单调性；探针在末尾加入 `#17`、一个无关信号变化与 `#16`，两个输出历史完全不变，`--verilite-only` 修复前仍返回 0。现记录 `previous_tick`，每个 VCD 时间戳都不得小于前值，输出 `FAIL: VCD tick <当前> precedes tick <前值>` 并以退出码 1 阻塞；相同 tick 仍允许，CSV 的同信号单调检查保持不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖无关信号回退、相同 tick 边界与 `main()` 的回归，波形检查器扩为 **29** 条；golden / 波形双检查器由 **41** 条改为 **42** 条，三套检查器安装前 CI 自测合计 **57** 条，本机 **57/57** 通过。

**VCD 重复标识符已拒绝**：`parse_vcd()` 原先只拒绝重复信号名，未拒绝重复 `$var` 标识符；探针在 `q` 前给无关信号声明同一个 `!`，后声明的 `q` 覆盖 `ids` 映射，后续变化被误归到 `q`，而输出历史仍与夹具一致，`--verilite-only` 修复前返回 0。现在写入 `ids` 前检查标识符是否已存在，输出 `FAIL: duplicate VCD identifier '<原文>'` 并以退出码 1 阻塞；合法唯一标识符、无关信号忽略与四态位宽口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖解析器与 `main()` 的回归，波形检查器扩为 **30** 条；golden / 波形双检查器由 **42** 条改为 **43** 条，三套检查器安装前 CI 自测合计 **58** 条，本机 **58/58** 通过。

**VCD 声明阶段越界已拒绝**：`parse_vcd()` 原先只在 `$var` 命中时登记声明，未检查其是否出现在 `$enddefinitions` 之后；探针在定义结束标记后插入一个唯一标识符的无关 `alias` 声明，输出历史完全不变，`--verilite-only` 修复前仍返回 0。现在进入 `dump` 阶段后再遇到 `$var` 即输出 `FAIL: VCD variable declaration appears after $enddefinitions` 并以退出码 1 阻塞；合法声明顺序、无关信号忽略与四态位宽口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖解析器与 `main()` 的回归，波形检查器扩为 **31** 条；golden / 波形双检查器由 **43** 条改为 **44** 条，三套检查器安装前 CI 自测合计 **59** 条，本机 **59/59** 通过。

**VCD timescale 声明阶段越界已拒绝**：`parse_vcd()` 原先先匹配 `$timescale`，未检查其是否出现在 `$enddefinitions` 之后；探针在定义结束标记后插入相同 `1ns` 的 `$timescale`，输出历史完全不变，`--verilite-only` 修复前仍返回 0。现在进入 `dump` 阶段后再遇到 `$timescale` 即输出 `FAIL: VCD timescale declaration appears after $enddefinitions` 并以退出码 1 阻塞；合法声明顺序、1ns 口径、无关信号忽略与四态位宽口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖解析器与 `main()` 的回归，波形检查器由 **31** 条扩为 **32** 条；golden / 波形双检查器由 **44** 条改为 **45** 条，三套检查器安装前 CI 自测合计由 **59** 条改为 **60** 条，本机 **60/60** 通过。

**CSV 无关行结构校验已补齐**：`parse_csv()` 原先先按信号名过滤，再解析 tick、cycle 与值；探针在表尾追加 `not_a_tick,,unrelated,0000` 时，该行在任何校验前被跳过，`--verilite-only` 修复前仍返回 0。现先对每行执行 ASCII 十进制 tick、空 cycle 与四态词法校验，再忽略合法无关信号；输出位宽仍只约束 `q` / `result`，合法无关行不参与历史比较。`tools/test_check_waveform.py` 补 **1** 条同时覆盖合法无关行、三类非法无关行与 `main()` 的回归，波形检查器由 **32** 条扩为 **33** 条；golden / 波形双检查器由 **45** 条改为 **46** 条，三套检查器安装前 CI 自测合计由 **60** 条改为 **61** 条，本机 **61/61** 通过。

**VCD 无关信号值词法校验已补齐**：`parse_vcd()` 原先对无关信号只检查标识符是否已声明，随后跳过值规范化；探针加入无关 `clock` 信号并在 `#0` 写入非法标量 `2$` 时，两个输出历史完全不变，`--verilite-only` 修复前仍返回 0。现在无关标量与向量变化在忽略前同样执行四态词法校验，输出 `FAIL: invalid VCD value '<原文>'` 并以退出码 1 阻塞；合法无关信号仍不进入历史比较，输出信号的位宽与 VCD 扩展规则不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖合法无关标量 / 向量、两类非法值与 `main()` 的回归，波形检查器由 **33** 条扩为 **34** 条；golden / 波形双检查器由 **46** 条改为 **47** 条，三套检查器安装前 CI 自测合计由 **61** 条改为 **62** 条，本机 **62/62** 通过。

**VCD 字符串变化结构校验已补齐**：`parse_vcd()` 原先对所有以 `s` 开头的 dump 行无条件 `continue`；探针在 `#0` 插入 `shello $` 时，即使 `$` 从未声明，两个输出历史也完全不变，`--verilite-only` 修复前仍返回 0。现在从行尾拆分字符串值与标识符，缺值 / 缺标识符输出 `FAIL: invalid VCD string value change '<原文>'`，未声明标识符沿用 `FAIL: VCD value change references undeclared identifier '<原文>'`，两者均以退出码 1 阻塞；合法字符串值可含空格，且仍不进入 `q` / `result` 历史比较。`tools/test_check_waveform.py` 补 **1** 条同时覆盖缺字段、未声明标识符与 `main()` 的回归，波形检查器由 **34** 条扩为 **35** 条；golden / 波形双检查器由 **47** 条改为 **48** 条，三套检查器安装前 CI 自测合计由 **62** 条改为 **63** 条，本机 **63/63** 通过。

**VCD 值变化声明阶段校验已补齐**：`parse_vcd()` 原先在 `$enddefinitions` 之前对除声明 / timescale 外的行直接忽略；探针在结束标记前插入 `b0000 !` 时，两个输出历史完全不变，`--verilite-only` 修复前仍返回 0。现在对符合标量 / 向量值变化形状的提前行输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞；`$date` / `$version` 等正常头部内容仍按原口径忽略，dump 阶段的值变化解析不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖提前标量、提前向量与 `main()` 的回归，波形检查器由 **35** 条扩为 **36** 条；golden / 波形双检查器由 **48** 条改为 **49** 条，三套检查器安装前 CI 自测合计由 **63** 条改为 **64** 条，本机 **64/64** 通过。

**VCD 提前字符串值变化已拒绝**：`parse_vcd()` 上一轮只把标量 / 向量值变化纳入 `$enddefinitions` 前的阶段校验；探针在结束标记前插入 `shello $` 时，即使 `$` 从未声明，两个输出历史也完全不变，`--verilite-only` 修复前仍返回 0。现在提前的字符串值变化同样输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞，空字符串值也按同一阶段错误拒绝；`$date` / `$version` 等正常头部内容仍按原口径忽略，dump 阶段的字符串结构校验不变。`tools/test_check_waveform.py` 将既有提前值变化回归扩为 **4** 个形状，波形检查器仍为 **36** 条；golden / 波形双检查器仍为 **49** 条，三套检查器安装前 CI 自测合计仍为 **64** 条，本机 **64/64** 通过。**计数订正**：本轮只扩展现有回归，没有新增用例；下一轮已将误加的 50 / 65 读数订正为实际值。

**VCD 重复结束标记已拒绝**：`parse_vcd()` 原先每遇到 `$enddefinitions $end` 都只把 `dump` 置真；探针在首个结束标记后紧接着插入第二个相同标记时，输出历史完全不变，`--verilite-only` 修复前仍返回 0。现在第二个标记输出 `FAIL: duplicate VCD $enddefinitions marker` 并以退出码 1 阻塞；正常单标记、声明阶段与 dump 值变化解析口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖相邻重复、dump 中途重复与 `main()` 的回归，波形检查器由 **36** 条扩为 **37** 条；golden / 波形双检查器为 **50** 条，三套检查器安装前 CI 自测合计为 **65** 条，本机 **65/65** 通过。**计数订正**：上一轮只是扩展既有回归，没有新增用例，双检查器 **50** 与合计 **65** 才是实际值。

**真实 Icarus 暴露的夹具与语义缺口已修复（2026-11-27）**：七例 testbench 统一避开 SystemVerilog-2012 保留字 `edge`，以 `$finish(0)` 抑制默认诊断；需要 postponed 取值的 counter4 先保存 `sample_tick` 快照，V1 / V2 / T4-05 改用驱动后 `#1` 的 `$display`，避免 `$strobe` 看到同 tick 后续 blocking 更新。T4-05 首次驱动前加 `#1`，使 VCD 变化点与 golden tick 1..16 对齐。波形检查器新增多行 `$timescale` 状态，接受 Icarus 的 `$comment` / `$dumpall`，并把缩短二进制向量从错误的符号扩展改为补零，x/z 仍自扩展。Rust `t4_05_behavior.rs` 的夹具断言同步钉住 `$display` 与显式 `sample + 1` 编号。

**VCD 输出类型校验已收口**：`parse_vcd()` 原先丢弃 `$var` 的类型字段，把 `q` / `result` 一律按位向量处理；探针分别将 `q` 声明为 `string` 或 `real` 后，非法向量变化仍进入历史，`--verilite-only` 修复前返回 0 并打印 PASS。现在解析 `$var` 时保留类型，对输出信号拒绝 `string` / `real`，输出 `FAIL: VCD output signal <名称> has unsupported type '<类型>'` 并以退出码 1 阻塞；无关 string 信号与合法向量输出口径不变。`tools/test_check_waveform.py` 补 **1** 条同时覆盖两类声明、解析器与 `main()` 的回归，波形检查器由 **38** 扩为 **39**，golden / 波形双检查器 **52** 条，三套检查器 **67/67**。

**VCD 多行注释兼容性已收口**：`parse_vcd()` 原先只跳过以 `$comment` 开头的当前行；探针在 committed VCD 的 `$dumpvars` 后插入跨行注释，其中含 `b0000 !` 与 `#99`，注释内容被误当作值变化和时间戳，随后真实 `#0` 触发 `FAIL: VCD tick 0 precedes tick 99`，`--verilite-only` 修复前返回 1。现在以 `comment_pending` 状态忽略注释起始行至 `$end` 之间的全部内容，单行注释口径不变；文件结束时仍未闭合则输出 `FAIL: VCD comment is missing $end` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖多行注释、解析器、`main()` 与未闭合注释的回归，波形检查器 **41 → 42**，golden / 波形双检查器 **55** 条，三套检查器 **70/70**。

**VCD 结束标记水平空白已兼容**：hostile probe 把单行 `$enddefinitions $end` 改为 `$enddefinitions \t  $end`；旧解析只精确匹配单个空格，合法标记被忽略，随后 dump 值变化被误判为声明阶段内容，解析器与 `--verilite-only` 修复前均返回失败。现在按空白拆分识别同一行结束标记，制表符与连续空格均接受，重复标记仍输出 `FAIL: duplicate VCD $enddefinitions marker` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖水平空白、解析结果等价与 `main()` 成功的回归，波形检查器 **51 → 52**，golden / 波形双检查器 **65** 条，三套检查器 **80/80**。

**VCD 分行 timescale 终止符已校验**：hostile probe 把 `$timescale 1ns $end` 改为 `$timescale`、`1ns` 两行；旧解析在读到取值后不再要求 `$end`，文件结束或下一声明出现时仍返回 PASS，而合法的 `$timescale`、`1ns $end` 两行形式又被误拒。现以 `timescale_end_pending` 状态要求取值后必须遇到 `$end`，接受取值与结束标记同一行或分行出现；缺失时输出 `FAIL: VCD timescale is missing $end` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖合法同行结束、EOF 缺失、下一声明中断、解析器与 `main()` 的回归，波形检查器 **52 → 53**，golden / 波形双检查器 **66** 条，三套检查器 **81/81**。
**VCD `$comment` 起始水平空白已兼容**：hostile probe 在 `$dumpvars` 后插入 `$comment\tprobe payload $end`；旧解析只识别 `$comment` 后单个空格，合法制表符形式落入标量分支并输出 `FAIL: VCD value change references undeclared identifier 'comment\tprobe payload $end'`。现按 `^\$comment(?:\s|$)` 识别起始水平空白，制表符与连续空格均接受，同一行或后续行 `$end` 的注释口径不变；未闭合注释仍输出 `FAIL: VCD comment is missing $end` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖制表符同一行结束、分行结束、解析结果等价与 `main()` 成功的回归，波形检查器 **53 → 54**，golden / 波形双检查器 **67** 条，三套检查器 **82/82**。
**VCD 重复 timescale 声明已拒绝**：hostile probe 在合法 `$timescale 1ns $end` 前分别插入相同 `1ns` 与冲突 `1ps` 声明；旧解析静默接受后者覆盖，`parse_vcd()` 与 `--verilite-only` 修复前均返回 PASS。现在单行与分行 `$timescale` 入口均在已有 timescale 时输出 `FAIL: duplicate VCD timescale declaration` 并以退出码 1 阻塞，合法单一声明、1ns 口径与缺值 / 缺结束诊断不变。`tools/test_check_waveform.py` 补 **1** 条覆盖相同 / 冲突单行重复、分行重复、解析器与 `main()` 的回归，波形检查器 **54 → 55**，golden / 波形双检查器 **68** 条，三套检查器 **83/83**。

**VCD 分行变量声明已兼容**：hostile probe 把合法 `$var wire 4 ! q $end` 分别拆为每个 token 一行与 `$var wire`、`4 ! q $end` 两行；旧解析在声明完成前把 `!` 当作值变化标识符，`parse_vcd()` 与 `--verilite-only` 修复前均返回失败。现以 pending 状态聚合 token，遇到唯一且位于行尾的 `$end` 后复用既有 `$var` 声明校验，保留重复 id、重复信号、输出类型与声明阶段检查；缺少 `$end` 输出 `FAIL: VCD variable declaration is missing $end` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖完全 / 部分分行、解析结果等价、`main()` 成功与未闭合声明失败路径的回归，波形检查器 **55 → 56**，golden / 波形双检查器 **69** 条，三套检查器 **84/84**。

**VCD 分行 `$var` 起始水平空白已兼容**：hostile probe 把 `$var wire 4 ! q $end` 分别改为 `$var\twire`、`4 ! q $end` 两行与 `$var\t` 后逐 token 分行；旧入口只识别单个空格，前者被漏识别并在 `--verilite-only` 输出未声明标识符 FAIL，后者因 `strip()` 偶然通过。现按 `^\$var(?:\s|$)` 识别起始空白，制表符与连续空格均进入既有 pending 声明校验；合法声明解析结果与 committed VCD 等价，未闭合声明、重复 id / 信号、输出类型与声明阶段规则不变。`tools/test_check_waveform.py` 补 **1** 条覆盖部分 / 完全分行、解析结果等价与 `main()` 成功的回归，波形检查器 **56 → 57**，golden / 波形双检查器 **70** 条，三套检查器 **85/85**。

**VCD dump 控制指令同行 `$end` 已兼容**：hostile probe 在 committed VCD 的 `$dumpvars` 前分别插入 `$dumpvars $end`、`$dumpall $end`、`$dumpoff $end` 与 `$dumpon $end`；旧解析只跳过单独指令行，四种合法形式均落入标量分支并输出未声明标识符 FAIL。现按空白拆分放行四种已知指令后同一行 `$end` 的形式，单独指令行与 `$end` 行口径不变，输出历史与 committed VCD 等价；未知 `$dumpunknown $end` 仍输出 `FAIL: VCD value change references undeclared identifier 'dumpunknown $end'` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖四种指令、空格 / 制表符、解析结果等价、`main()` 成功与未知指令拒绝的回归，波形检查器 **57 → 58**，golden / 波形双检查器 **71** 条，三套检查器 **86/86**。

**golden UTF-8 BOM 已兼容**：hostile probe 在合成 golden 表首写入 `EF BB BF`，旧检查器按普通 UTF-8 解码后把 BOM 并入首 tick，输出 `FAIL: synthetic: Icarus output differs from synthetic.golden.txt` 并以退出码 1 误拒同一合法样本。现以 `utf-8-sig` 读取 golden，普通 UTF-8 与一个起始 BOM 均接受，注释 / 空白规范化、逐行 diff、空表、非 UTF-8 与退出码口径不变。`tools/test_check_golden.py` 补 **1** 条 BOM 回归，golden 检查器 **13 → 14**，golden / 波形双检查器 **72** 条，三套检查器 **87/87**。

**golden 临时目录创建失败已收口**：hostile probe 让 `TemporaryDirectory` 抛出 `PermissionError`，旧检查器直接逃逸 traceback。现捕获创建阶段的 `OSError`，输出 `FAIL: cannot create golden temporary directory: <原因>` 并以退出码 1 返回，不启动 Icarus；缺输入与缺工具仍在工具发现 / 临时目录之前按原口径处理。`tools/test_check_golden.py` 补 **1** 条回归，验证点名 FAIL、原始原因、无 traceback、无 PASS 且不调用子进程，golden 检查器 **14 → 15**，golden / 波形双检查器 **73** 条，三套检查器 **88/88**。

**VCD 声明阶段多余字段向量已拒绝**：hostile probe 在 `$enddefinitions $end` 前写入 `b0000 ! extra more`；旧声明阶段正则只覆盖 `b` 后最多两个空白分隔字段，该行被静默忽略，解析器与 `--verilite-only` 均返回 PASS。现在取消向量字段数上限，仍按声明阶段值变化统一输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖解析器与 `main()` 的回归，波形检查器 **50 → 51**，golden / 波形双检查器 **64** 条，三套检查器 **79/79**。

**VCD 分行 `$timescale` 空白已兼容**：hostile probe 把单行 `$timescale 1ns $end` 拆成 `$timescale`、空行、`1ns`、`$end`；旧解析把空行当作取值，随后将合法 `1ns` 误判为声明阶段值变化，解析器与 `--verilite-only` 均返回失败。现在 timescale pending 状态跳过空白行，仍要求非空取值且保留缺值诊断 `FAIL: VCD timescale is missing a value`。`tools/test_check_waveform.py` 补 **1** 条覆盖合法空白、解析结果等价与 `main()` 成功的回归，波形检查器 **49 → 50**，golden / 波形双检查器 **63** 条，三套检查器 **78/78**。

**VCD 畸形向量值变化已统一拒绝**：探针分别写入缺标识符的 `b0000`、`b` 后有空白的 `b 0000 !`、多余字段的 `b0000 ! extra`，以及声明阶段的 `b0000`。旧解析对前两者分别暴露 Python 解包异常或接受错误形状，声明阶段样本则被忽略并返回 PASS。现在 dump 阶段要求 `b` 后紧跟值且恰有值与标识符两个字段，错配输出 `FAIL: invalid VCD vector value change '<原文>'` 并以退出码 1 阻塞；声明阶段覆盖缺字段向量形状，仍输出 `FAIL: VCD value change appears before $enddefinitions`。`tools/test_check_waveform.py` 补 **1** 条覆盖三类 dump 错配、声明阶段错配、解析器与 `main()` 的回归，波形检查器 **48 → 49**，golden / 波形双检查器 **62** 条，三套检查器 **77/77**。

**VCD 分行 `$enddefinitions` 标记已兼容**：探针把 committed VCD 的单行 `$enddefinitions $end` 拆成 `$enddefinitions`、空行与 `$end` 三行；这是合法 VCD 头部形状，但旧解析只识别单行标记，随后把 `$dumpvars` 后的值变化误判为声明阶段内容，`--verilite-only` 修复前返回 1。现在以 `enddefinitions_pending` 状态接受分行标记与标记间空白；缺少 `$end` 时输出 `FAIL: VCD $enddefinitions is missing $end` 并以退出码 1 阻塞，单行标记与重复标记口径不变。`tools/test_check_waveform.py` 补 **1** 条覆盖合法分行、空行、未闭合标记、解析器与 `main()` 的回归，波形检查器 **47 → 48**，golden / 波形双检查器 **61** 条，三套检查器 **76/76**。

**VCD string 值变化与声明类型配对已校验**：上一轮只校验 real 类型配对时，探针分别让已声明 string 信号接收标量 `1%` / 向量 `b1 %` 变化，让 string 变化 `shello &` / `shello #` 指向向量 / real 声明；四个输出历史完全不变，`parse_vcd()` 与 `--verilite-only` 修复前均返回成功。现在记录 `$var` 的 string 标识符：string 声明只接受 `s` 变化，非 string 声明不得接受 `s` 变化，分别输出 `FAIL: VCD string signal '<标识符>' has non-string value change '<原文>'` 与 `FAIL: VCD string value change references non-string identifier '<标识符>'`，均以退出码 1 阻塞；未声明标识符仍沿用既有诊断，合法无关 string 值不进入输出历史。`tools/test_check_waveform.py` 补 **1** 条覆盖五类错配、解析器与 `main()` 的回归，波形检查器 **46 → 47**，golden / 波形双检查器 **60** 条，三套检查器 **75/75**。

**VCD real 值变化与声明类型配对已校验**：上一轮补齐 real 词法后，探针分别让已声明的 real 信号接收标量 `1%` / 向量 `b1 %` 变化，以及让 real 变化 `r1.5 &` 指向已声明的向量信号；三个输出历史完全不变，`parse_vcd()` 与 `--verilite-only` 修复前均返回成功。现在记录 `$var` 的 real 标识符：real 声明只接受 `r` 变化，非 real 声明只接受标量 / 向量变化，分别输出 `FAIL: VCD real signal '<标识符>' has non-real value change '<原文>'` 与 `FAIL: VCD real value change references non-real identifier '<标识符>'`，均以退出码 1 阻塞；未声明标识符仍沿用既有诊断，合法无关 real 值不进入输出历史。`tools/test_check_waveform.py` 补 **1** 条覆盖三类错配、解析器与 `main()` 的回归，波形检查器 **45 → 46**，golden / 波形双检查器 **59** 条，三套检查器 **74/74**。

**VCD 无关 real 值词法校验已补齐**：上一轮补齐 `r` 分支后，探针在 committed VCD 中加入已声明的无关 real 信号，并分别写入 `rnot_real %` 与 `r1.2.3 %`；两个输出历史完全不变，`parse_vcd()` 与 `--verilite-only` 修复前均返回成功。现在 real 值必须是 ASCII 十进制数，允许可选正负号、小数点与十进制指数；非 ASCII 数字、下划线、字母和多个小数点输出 `FAIL: invalid VCD real value '<原文>'` 并以退出码 1 阻塞。已声明的合法 real 值仍不进入输出历史，结构与未声明标识符检查不变。`tools/test_check_waveform.py` 补 **1** 条覆盖合法词法、五类非法词法、解析器与 `main()` 的回归，波形检查器 **44 → 45**，golden / 波形双检查器 **58** 条，三套检查器 **73/73**。

**VCD 提前 real 值变化已拒绝**：上一轮补齐 dump 阶段的 `r` 分支后，探针在 `$enddefinitions $end` 前放入 `$var real 1 % real_sample $end` 与 `r1.5 %`；阶段校验正则未覆盖 real 形状，`parse_vcd()` 与 `--verilite-only` 修复前均返回成功。现在提前的合法 real 值变化同样输出 `FAIL: VCD value change appears before $enddefinitions` 并以退出码 1 阻塞；正常头部内容与 dump 阶段 real 解析口径不变。`tools/test_check_waveform.py` 补 **1** 条覆盖提前 real 值、解析器与 `main()` 的回归，波形检查器 **43 → 44**，golden / 波形双检查器 **57** 条，三套检查器 **72/72**。

**VCD real 值变化兼容性已收口**：`parse_vcd()` 原先没有 `r` 值变化分支，合法的 `r1.5 %` 落入标量分支，把 `1.5 %` 当成未声明标识符，`--verilite-only` 修复前返回 1。现从行尾拆分 real 值与标识符，确认标识符已声明后忽略值，不进入 `q` / `result` 历史；缺值 / 缺标识符输出 `FAIL: invalid VCD real value change '<原文>'`，未声明标识符沿用 `FAIL: VCD value change references undeclared identifier '<原文>'`，均以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖合法 real 值、结构错误、未声明标识符、解析器与 `main()` 的回归，波形检查器 **42 → 43**，golden / 波形双检查器 **56** 条，三套检查器 **71/71**。

**VCD dump 控制指令兼容性已收口**：`parse_vcd()` 原先只跳过 `$dumpvars` / `$dumpall`；探针在 committed VCD 的 `$dumpvars` 后插入 `$dumpoff` / `$dumpon` 后，`dumpoff` 被误当作未声明标识符，`--verilite-only` 修复前返回 1。现在 dump 阶段仅精确放行 `$dumpoff` 与 `$dumpon`，输出历史与 golden / CSV 对照不变；未知 `$dumpunknown` 仍走原标量分支，输出 `FAIL: VCD value change references undeclared identifier 'dumpunknown'` 并以退出码 1 阻塞。`tools/test_check_waveform.py` 补 **1** 条覆盖有效控制指令、解析器、`main()` 与未知指令拒绝的回归，波形检查器 **40 → 41**，golden / 波形双检查器 **54** 条，三套检查器 **69/69**。

**golden 样本顺序校验已收口**：`golden_samples()` 原先只逐行解析 tick，不记录全局顺序；探针把 committed golden 的 16 行整表倒序后，三源比较只按 tick 查询，`--verilite-only` 修复前仍返回 0 并打印 PASS。现在每行解析 tick 后检查不得小于前一行，倒序表给出 `FAIL: golden tick 15 precedes tick 16` 并以退出码 1 阻塞；相同 tick 的重复样本仍允许，注释 / 空行、四态值与位宽口径不变。`tools/test_check_waveform.py` 补 **1** 条覆盖倒序表、解析器、`main()` 与相同 tick 边界的回归，波形检查器 **39 → 40**，golden / 波形双检查器 **53** 条，三套检查器 **68/68**。

### 12.3 fixture

- `verilite-tests/fixtures/export_roundtrip/<NodeKind>/`：图等价 fixture（25 kind / distinct 小计 31 份）。
- `verilite-tests/fixtures/export_roundtrip/Lut/`：功能等价 fixture（3 份）。
- 总计 distinct 34 份；磁盘 35 份（`Output/` 为 `Input/` 副本）。
- **项目文件用 §10.1.1 确定性序列化；等价判定按需求 §9.2.1 结构比较，不比字节**。
- **T3-17~T3-20 已交付**：31 份结构 distinct + 3 份 Lut distinct，磁盘 35 份；25 kind 结构等价由 `t3_18_structural.rs` **6** 条判据覆盖，Lut 功能等价由 `t3_19_lut.rs` **3** 条判据覆盖并穷举 **84** 个真值表向量（2 / 4 / 6 输入），同时逐点比较原始与回读输出波形；清单、成功 / 拒收分支与缺口对账由 `t3_20_roundtrip_suite.rs` **7** 条判据覆盖。
- `verilite-tests/benches/data/b1.json` / `b2.json`：由 `src/benchmark.rs` 确定性生成并字节校验的 B1—B5 夹具；B2/B3 共用 B2 JSON，口径见 §11.5。
- `verilite-tests/fixtures/waveform/`：counter4、V1—V5 与 T4_05_behavior 的 Icarus testbench / golden 表，V1 / V2 / V4 / V5 / T4_05_behavior 的 `.vvec` 激励，以及由真实 Simulator 历史生成的 T4_05_behavior Verilite VCD / CSV；入口与校验口径见 §12.2。
- **T4-01 已交付**：`verilite-tests/tests/t4_01_behavior.rs` **5** 条跨 crate 判据覆盖端口 / 参数校验、BRAM 读写与 rebuild、实例内存隔离、DSP 模宽乘加和导出行为模块；不新增 fixture，也不把 BRAM / DSP 塞进 FR-CG-06 的结构 / Lut 功能互逆集合。
- `verilite-tests/fixtures/verilog/`：阶段 2 的 V1—V5 五份 Verilog 样例（需求 §9.1.2 的 V1 半加器、V2 4 位行波进位加法器、V3 4 位计数器、V4 8 位移位寄存器、V5 两层嵌套），是解析、展开、渲染仿真与导出往返共用的同一批输入，`verilite-frontend` 与 `verilite-tests` 的测试按路径读取、不各留副本。

### 12.4 fuzz

- **目标与入口**：`verilite-tests/src/bin/fuzz.rs` 用公共 `verilite_frontend::import` 覆盖读文件 → 解析 → 展开 → 校验 → 自动布局；图编辑侧走公共 `GraphEditor` API。**这是无第三方依赖、跨平台、确定性的黑盒变异 fuzz，不是 coverage-guided libFuzzer / cargo-fuzz，也不声称统计代码覆盖率**。选择理由是本机带 C 构建步骤的依赖不可用（§14.2），且当前目标是不变量与 panic 回归，不是覆盖率最大化。
- **确定性**：内置 xorshift64* PRNG；默认 seed 固定，`--seed N` 可复现，`--iterations N` 可在无时钟环境下给出固定案例数。每个案例的 seed / iteration / target 在执行前写入 `target/fuzz-current.txt`；失败时由 CI 上传，配合 seed 与 iteration 可重建同一输入与操作序列。解析输入另有系统临时目录中的 `verilite-fuzz-<pid>.v` 供本机诊断，但 CI 只上传元数据。
- **解析变异**：九份种子覆盖空输入、最小模块、组合逻辑、层次实例、寄存器 / `always`、向量 / 位选 / 拼接、畸形输入、中文标识符与异步复位；变异含 token 插入、区间删除、字节覆盖、片段重复与随机字节。输入上限 **4096 bytes**，合法与非法结果都只要求不 panic，不把「某次变异被拒收」当失败。
- **图编辑变异**：以含 root 与子图的小工程为底座，每案例执行 **48** 个操作，覆盖全部 **30** 种非 Submodule `NodeKind`、增删改与移动、参数、连线 / 断连、子图创建 / 删除 / 实例化 / 封装、clock / reset / enable / input 设置及 undo / redo；合法与非法 ID、空 / 重复 / 保留 / 空白 / 中文名称、`u32::MAX` / `usize::MAX` 边界参数均混入。每图新增节点上限 **32**、总图上限 **8**；实例化只允许指向图号更大的子图，避免生成环与递归校验挂起。每 **8** 步执行 `validate::check_all` 与 JSON 序列化，案例末尾再执行 undo / redo、校验与序列化。
- **CI 口径**：`.github/workflows/ci.yml` 每个 PR 在 Ubuntu 用 stable Rust 构建 release 后运行 **60 s**；`.github/workflows/nightly-fuzz.yml` 每日 **03:00（中国时间）**运行 **1 h**，以 `GITHUB_RUN_NUMBER` 作 seed 获得每日变化，也支持手动触发。这里的 nightly 指定时工作流，**不是 Rust nightly 工具链**。release profile 为 `panic = "abort"`；Linux `timeout` 负责把超时 / 挂起判失败，CI 失败上传最后案例元数据。PR 固定 seed，nightly 变化 seed，两者都不把超时当通过。
- **实测证据（2026-11-24）**：默认 seed `5641130470374200393` 的 debug **60 s** 实跑完成 **43,338** 案例（parser **21,669** / graph **21,669**），elapsed **60.001 s**，无 panic；release 构建后 seed `20261124` 的 **10 s** 实跑完成 **9,395** 案例（parser **4,698** / graph **4,697**），elapsed **10.001 s**，无 panic。确定性 **200** 案例与 **10,000** 案例 campaign 均通过；binary **4** 条单测覆盖 PRNG 复现、解析输入上限、种子语料与图编辑 smoke。

### 12.5 CI

- `cargo test`：全部单元测试 + golden 回归 + 互逆测试。2026-11-28 本机全量 **54 个测试二进制 / 46 个非空套件 / 775 passed / 0 failed / 0 ignored**，fmt、严格 Clippy 与 workspace build 通过。
- golden：Ubuntu 先以 `python -m unittest discover -s tools -p "test_*.py"` 执行三套检查器合计 **88** 条回归测试（golden **15** / 波形 **58** / 文档 **15**），再安装 Icarus Verilog；随后以 `python tools/check_golden.py` 独立生成并对比 counter4 / V1—V5 / T4_05_behavior 七例，以 `python tools/check_waveform.py` 做 VCD / CSV 三源对照，最后用 Rust 跑 `t4_05_golden` / `t4_05_behavior` / `phase1a_counter`；任一步失败即阻塞该 job。
- `cargo deny`：许可证（NFR-11）。
- fuzz：每 PR **60 s**、nightly **1 h**，解析器与图编辑 API 的黑盒变异 campaign；口径与实测见 §12.4。
- `python tools/check_doc.py`：文档机械校验（FR-TEST-01；**检查对象 001/002/003 三份**；**23 条 = A 系列 16 条机械项 + K 系列 7 条**，口径见 CHANGELOG 附录 A 与 `003_tasks.md` §18；A5b 待源码、A9b 人工、A11/A12/A13 待需求定义后启用）；其 `git()` 带 **20** 秒超时，缺 `git`、调用超时或 `subprocess.run` 启动被拒统一返回退出码 127，让 A6 / A6 前置 / A7 反向给出点名 FAIL 而不是以 traceback 中断整份报告，`tools/test_check_doc.py` 的 **15** 条标准库自测覆盖该退化、检查对象缺失、存在但不可读或非 UTF-8 的点名 FAIL 预检、A5b 源目录缺失 / 非目录 / 遍历拒绝、源文件非 UTF-8 / 不可读点名、额外项 FAIL 阻塞 / SKIP 不阻塞、ASCII 输出流替换，以及完整历史下的 **23/23** 复跑；额外项仍不计入 23 条，但 FAIL 纳入退出码。
- `criterion`：**B2/B3** 基准。
- 性能：Windows nightly / 手动工作流运行 **B1—B5** 并上传基线；criterion 负责 B2/B3，app 内建计时 / RSS 负责 B1/B4/B5（**CI 门禁非阻塞**，趋势观测）。**达标判定属阶段 4 人工验收，见 §13.6 与需求 §8.2**——「CI 门禁非阻塞」与「验收须达标」是两个口径，并不矛盾（需求 §10 OQ-97）。

---

## 13. 阶段交付与里程碑

### 13.1 阶段 0（3.5—4 周）

| 交付 | 内容 |
|---|---|
| core 骨架 | `Logic4`、`LogicVec`、`CircuitGraph`、`Project`、`LoadedProject`、`StimulusConfig`、`LayoutData`、`GraphEditor`（`revision: &mut u64`、`diagnostics: &mut Vec<Diagnostic>`）、`validate`（`check_all` / `check_incremental_all`，`check` / `check_incremental` 为 Error 过滤包装）、`Project::to_json/from_json`（返回 `LoadedProject`；失败时 `LoadError::InvalidProject` 携带全量，`LoadError::Json` / `VersionMismatch` 由 app 转诊断；§10.1.1 确定性序列化）、`CommandHistory`、`Change`、`EntityRef` |
| GUI 骨架 | 积木画布（egui-snarl）、平移缩放、节点渲染、调色板、连线、撤销/重做、保存/加载；每帧 `take_diagnostics` 汇入 `DiagnosticSink`；加载成功与失败路径的诊断都汇入 `DiagnosticSink`；`LoadError::Json` / `VersionMismatch` 由 app 转诊断后汇入 `DiagnosticSink` |
| 子图 | 新建/删除子图、子图实例化、子图管理面板 |
| 激励 | `StimulusConfig` 面板（按实例路径分组） |
| 校验 | 编辑 API 运行时拒绝子图源节点与 root 边界保留名 |
| 迁移 | 改名迁移（含 Submodule 前缀递归） |
| **FR-TEST-01** | `tools/check_doc.py` 首周交付；CI 强制执行；**检查对象 001/002/003 三份，23 条断言（A 系列 16 + K 系列 7）全部可执行且 0 FAIL** |

**验收**：拼出 20 种 P0 核心节点、保存/加载、撤销 100 步、子图实例化、多实例独立激励、**加载成功时 `LoadedProject.diagnostics` 逐项进入 `DiagnosticSink`（阶段 0 合法项目为空集）；加载失败时 `LoadError::InvalidProject` 携带的诊断全部进入 `DiagnosticSink`；`LoadError::Json` / `VersionMismatch` 由 app 转诊断后进入 `DiagnosticSink`**（孤键非空样例与面板可见性在阶段 1a 验收）、`check_doc.py` 通过；**FR-GUI-06 阶段 0 自测：500 节点帧时间 ≤ 33ms**。

### 13.2 阶段 1a（3—4 周）

| 交付 | 内容 |
|---|---|
| sim 内核 | `Simulator`、事件驱动、delta cycle、`BucketEvent::ClockEdge`、原语求值、波形历史、`SimInitError`/`StepError`/`RebuildError`、`run_reset_sequence` |
| 降级 | `lower_to_flat`、`clock_boundary_warnings` |
| 仿真 GUI | 连线着色、波形视图、诊断面板（FR-GUI-16）、控制栏（单步/运行 N/暂停/复位/应用修改/丢弃修改）、激励面板 |
| 控制栏 / 回显 / 波形落点 | `ui::control` 七入口 + 每帧 `advance_run` 续跑 + 运行态自请求帧；`ui::echo` 五档归约（含总线档，五档字形与颜色两两相异）；连线取值片由 app 侧 `Order::Foreground` 叠层自绘并手动命中（§14.1 C-12）；`ui::wave` 阶梯线 + `MAX_TRACES = 64` + 聚焦为高亮不过滤 |
| rebuild | pending 推导（`revision != applied_revision`）与 pending 即暂停、应用修改的「降级 → `Simulator::rebuild` → `mark_applied`」三步、状态延续（匹配上的 DFF 保留状态；匹配不上 → X；Input 按新网表激励重新排队；源节点从 `FlatNetlist.stimulus` 恢复）、历史清空 + `break_at` 断点标记、失败保留旧网表与 pending |
| 无主时钟 | `step_event`/`step_delta`；`run_cycles` 无主时钟按 `step_delta` 计步（需求 FR-GUI-09「运行 N = N 次 `step_delta`」） |
| 运行 N 准入 | `SimHandle::run_cycles` 置目标 + `advance_run` 跨帧续跑 + `pending_cycles` 只读剩余；`n > run_cycles_max` → `StepError::RunCyclesLimitExceeded { requested, max }`，整次拒绝（§6.6） |
| 复位 | 五步序列（含无主时钟分支）；`run_reset_sequence -> Result` |
| 已删除实例键 | 面板 `ui::keys`、恢复 / 清理两入口 `recover_removed_key` / `clear_removed_key`（只丢标记，不回填激励值）、加载与编辑期诊断（`StimulusKeyOrphaned`）；诊断面板（FR-GUI-16）按 `Severity` 分段 + 一键定位 |
| `discard` | `applied_snapshot` 恢复 + 清 history + `revision = applied_revision` + 清 diagnostics；控制栏「丢弃修改」为其唯一 UI 入口，只在 pending 可用，丢弃不动句柄与仿真时间 |

**验收**：计数器仿真（逐条对 §12.2 的 golden 表，含沿间隔）、波形正确、rebuild、多实例独立、Clock 边界实例级降效、复位序列五步、`discard` 恢复快照（含「丢弃修改」入口的置灰门）、含孤键项目加载成功且 `StimulusKeyOrphaned` 在诊断面板可见、`run_cycles` 分片剩余步数跨帧保留、`run_cycles` 超 `run_cycles_max` 返回 `RunCyclesLimitExceeded` 且不改状态、点连线取值片后波形聚焦到该 net、暂停后一帧也不推进、运行中每帧推进步数不超过帧预算、pending 出现即暂停且一帧不推进、应用修改后 DFF 状态与仿真时间延续且波形标出断点、rebuild 被拒时旧网表与 pending 均保留。

### 13.3 阶段 1b（1—1.5 周）

P1 运算节点：Mul/Shl/Shr/Eq/Neq/Lt/Le/Gt/Ge 仿真与渲染。

| 交付 | 内容 |
|---|---|
| P1 原语求值 | `verilite-sim` 的 `prim` 模块承担 9 种 P1 运算的求值：操作数按较宽者对齐、缺口补 X，`Mul` 取低 N 位，移位量是任意位宽的数据端口，比较类输出恒 1 bit；位宽规则出自需求 §4.6.4，落地口径记在本文 §7.2「P1 运算落地补充」 |
| 调色板 | `ui::palette::P0_KINDS` / `P1_KINDS` / `BEHAVIOR_KINDS` 依次提供 20 种 P0、9 种 P1 与 BRAM / DSP 两种行为节点；根图 **31 项**，子图因过滤 Clock / Reset / Enable 为 **28 项**。拖出即建对应 `NodeKind` 的节点，行为节点参数可由属性面板编辑；P1 运算不进需求 §7.9 的 20 种清单 |
| 渲染与编辑 | 画布按 §7.7 出节点标题与引脚文字；属性面板出「类型」行，改名经 `apply_draft` 落盘；参数编辑口径见下 |

**验收**：9 种 P1 运算节点可拖出、渲染、参数编辑，仿真单测通过。拖出与渲染分别由 `palette_drop`、`canvas_render` 集成测试判据；仿真单测的判据是走「应用修改」的降级→内核路径取值（`sim_panel` 的 `every_p1_operator_simulates_through_the_apply_path`），而非直接构造网表喂内核。

**参数编辑的本版口径**：9 种 P1 运算节点的参数恒为 `PrimitiveParams::None`，属性面板据此显示「该类型无可编辑参数」，可编辑字段只剩实例名与画布位置。本文 §6.2.1 的编辑器接口没有端口位宽写入入口，故编辑期这 9 种节点的端口一律 1 bit，net 位宽由降级并查集取成员端口的最大值（§6.2.3）。阶段 1b 的「参数可编辑」因此收敛为「改名可保存且面板不再显示为未交付」，位宽编辑另列待办。

### 13.4 阶段 2（3—4 周）

frontend：Verilog 解析、展开、映射、推断、导入校验；`Ast` 定义与实现（端口推断落在 `elaborate`，不设 `InferredPort`，见 §6.4）；自动布局；层次导航；封装子模块；编辑期多驱动警告（`MultiDriver`，经 `EditorHandle::take_diagnostics` 回传）。

| 交付 | 内容 |
|---|---|
| Verilog 解析（T2-02） | `lex` + `parse` 两个模块承担 §7.6 的 `parse(source) → Ast`：V1—V5 五份样例（§12.3）全部解析通过，覆盖 ANSI / 非 ANSI 两种端口风格、8 种门级原语、模块实例化、`assign` 与两种 `always` 形状；子集外的构造按 §6.4 的划分口径出 `ParseError` 或 `UnsupportedSyntax`，每条带文件 / 行 / 列与该行原文。判据落点 `verilite-frontend/src/parse_tests.rs`（50 个用例：23 条正向、27 条拒收与定位；T2-07 收口时由 `verilite-frontend/tests/parse.rs` 内移） |
| Verilog 展开（T2-03） | `elaborate` 模块承担 §7.6 的 `elaborate(Ast) → Project`：V1 / V3 / V4 / V5 四份样例（§12.3）展开为 `Project`，层次经 `SubmoduleRef` 保留、`instance_paths` 可查询且是降级后叶子路径的前缀；V2 在 T2-03 交付时于 `assign` 的位宽缺口处按需求 FR-VF-10 出 `WidthMismatch` 并点名 Resize 属 T2-06，不静默截断——**该拒收已随 T2-06 翻转为插入 Resize，见下方「宽度适配」行**。判据落点 `verilite-frontend/src/elaborate_tests.rs`（T2-03 交付时 **37** 个用例：5 条夹具判据、2 条层次与实例路径、4 条参数特化、10 条数据路径映射、16 条拒收与定位） |
| 子图边界推断（T2-05） | `elaborate` 按需求 §4.6.11 / FR-VF-11 推断**子图**边界 `PortKind`：`always` 敏感列表 → `Clock`、`if (p) q <= 常量; else q <= d;` 的条件 → `Reset`、Output 由驱动它的边界 Input **纯直通**（每 bit 恰一驱动、同一 Input、位号对齐）传递，否则 `Data`；父图 `Submodule` 端口经 §6.2.1 `port_specs` 自动随子图边界同步，无第二处同步代码。竞争推断出 `ParamInvalid` 并逐条回显识别提示与 `file:line:column`，不静默落 `Data`。V5 的 `v5_reg_slice.clk` 推断为 `Clock` **边界**（子图内仍无源节点）、`u_slice.clk` 实例端口同步为 `Clock`，**V5 的最后一类豁免撤销，全部 55 个用例改为零豁免断言**（`assert_sound` 与按字符串列名的豁免机制一并删除）。Enable 分支在 P0 导入侧不可达（需求 §4.6.10 把 enable 导入排 P1），有一条判据专门钉住该形状在子图里仍出 `UnsupportedSyntax`。推断出的 `Clock` 边界经 `lower_to_flat` 后接上父图时钟即不触发 FR-SIM-12 的 `ClockBoundaryUnconnected`，留空 `.clk()` 则恰出一条——推断结果贯通到仿真侧。判据落点同上文件，由 **46** 增至 **55** 个用例（新增 **9** 条：复位条件推断、Output 直通传递、非对齐位不算直通、多驱动不算直通、竞争推断拒收与提示、同 kind 多次不算竞争、root 非保留名馈线触发兼容矩阵拒收、子图 enable 形状仍拒收、推断经降级贯通到时钟边界警告） |
| root 端口识别（T2-04） | `elaborate` 按需求 FR-VF-11 把 **root 图的保留名 `input` 端口**建成 `Clock`/`Reset`/`Enable` **源节点**而不是边界（需求 §4.6.11 的「root 边界恒 Data」与「子图内不得有源节点」两条由此同时保持），并写激励默认值：`Clock` 的 `period_cycles = 1` / `running = true`、**primary 只给端口声明顺序里的第一个**，`Reset` 高有效停在 0，`Enable` 为 1。V3 / V4 导入后为 root，`clk`（及 V4 的 `rst`）识别成功且 primary 置位，两例的 `check_all` 断言由「两类豁免」收紧为**零豁免**；V5 在 T2-04 交付时只认顶层 `clk`，子图同名端口仍是 Data 边界，故只剩一类豁免——**该豁免已随 T2-05 撤销，见下行**。判据落点同上文件，T2-04 交付时由 **37** 增至 **46** 个用例（新增 **9** 条：识别集全 12 名逐名断言、primary 按端口表顺序而非体内声明顺序、无保留名即无源无激励、近似名不识别、Reset/Enable 默认值、子图同名端口不识别、多位保留名出 `ParamInvalid`、`output` 保留名留给加载校验拒收、primary 经 `lower_to_flat` 进网表） |
| 宽度适配（T2-06） | `elaborate` 按需求 §4.6.4 / FR-VF-10 在位宽不等处插入 `Resize`：源窄于目标取 `ZeroExtend`、源宽于目标取 `Truncate`，P0 无 signed 故永不取 `SignExtend`。插入点是 `operand` 与 `assign` 两处；LHS→RHS 位宽回传由 `width_of` 的 `a.max(b).max(want)` 天然成立，`assign c[8:0]=a[7:0]+b[7:0]` 的两个操作数各插一个 8→9 `ZeroExtend`、`Add` 输出 9 位。`Resize` 输入端口位宽按真实源位宽改写（§6.2.1 `port_specs` 表里默认 1 位），输入走待连端口队列故位选源先经 `Slice`。**适配只作用于表达式源**：实例输入连接自动适配，实例输出连接接的是赋值目标、两侧位宽由声明定死，仍出 `WidthMismatch`。**任务标题里的 DFF 归一化（`reset_value == init ⇒ None`）早在 T2-03 就已实现**，本轮复核未重写，只把「V3 从 0 起跑」从结构断言升级为仿真断言。**V1—V5 五份夹具首次全部展开通过**，V2 的拒收判据翻转为插入判据、`elaborate_err` 辅助函数随之删除。判据落点 `verilite-frontend/src/elaborate_tests.rs` 由 **55** 增至 **63** 个用例（新增 **8** 条：宽源截断、LHS→RHS 回传到两个加数、嵌套表达式逐层插入、有位宽字面量补零、无位宽字面量永不插入、位选源先 Slice 再 Resize、DFF 操作数适配到寄存器位宽、实例输出侧仍拒收）；跨 crate 的导入→降级→仿真验收落 `verilite-tests/tests/t2_06_resize.rs`（**4** 个用例：V2 的 4 位和零扩展进 8 位端口、9 位加法进位落到 bit 8（255+1=256 / 255+255=510）、Truncate 只留低 4 位、V3 第 0 周期 `q=0` 且逐沿加一到 15 再回卷）。该 crate 已同时依赖 core / sim / frontend / emit，故**未新增任何依赖**，`Cargo.lock` 仍 314 packages |
| 导入校验集成（T2-07） | `import` 集成 `validate::check_all`（§6.4）：读文件 → `parse` → `elaborate` → `check_all`，四类失败各归 `ImportError::Io` / `Parse` / `Elaborate` / `Validate`，**只有含 `Severity::Error` 才整次拒收**；成功与失败两侧的诊断一律由 app 汇入 `DiagnosticSink`（§9.3 的「加载/导入成功」「加载/导入失败」「app 转换」三条），`ImportError::Io` 不自带 `Vec<Diagnostic>`、按 §6.7 取 `Other` 由 app 转换。app 侧入口 = `bridge::import_verilog_file` + 顶栏独立的 verilog 路径框（与工程 JSON 路径分框：两者格式不同，共用会让「打开工程」读到 `.v` 时报一条与用户意图无关的 JSON 解析错）；失败返回 `None`，当前 `Project` 逐字节不变（需求 FR-VF-01）。**同版完成 §6.4 的收口**（对外只剩 `import`、`ImportError` 与 `LoadedProject` 再导出），`verilite-core` / `verilite-sim` / `verilite-emit` 零改动。**判据形状全部按实测写、不按推断写**：`verilite-tests/tests/t2_07_import.rs` **7** 条（五份夹具的 `diagnostics == check_all(&project)` 且为空集、多驱动样例 `assign y = a; assign y = b;` **导入成功**且带恰一条 `MultiDriver` Warning 无 Error、缺失文件 → `Io`（`kind == NotFound`）、**有驱动**的 `module top(input a, output clk); assign clk = a;` → `Validate` + `ParamInvalid`「root boundary `clk` uses a reserved name」（`validate.rs` 的保留名检查）、**无驱动**的 `module top(output clk); endmodule` → `Elaborate`（展开期先撞「`clk[0]` 无驱动却被读取」，根本走不到校验）、`Parse` / `Elaborate` 的 `Err` 向量长度恒 **1** 且 `source.file` 是 basename）——**同一份保留名源文本因有没有驱动落到两个不同 `Err` 变体**，故 §7.6「由加载校验按保留名拒收（T2-07 接入 `check_all`）」那条只在被驱动的形状上兑现，与「展开期不重复拒收」不冲突（`Elaborate` 那条报的是「输出无驱动」这条独立规则）；T2-04 快照设想的「一条判据」因此写成两条。`verilite-app/tests/verilog_import.rs` **6** 条判 GUI 侧那一跳：成功导入替换工程且面板显示 `诊断 (0)`、Warning 不拒收（3 节点工程换进来）、校验失败面板出「错误（1）」且 `editor.project()` 与导入前逐字节相等、读失败出 `Other` 且消息可见、导入后 `sim` 归 `None` 且 snarl 索引换成新工程、缩放跨工程残留的实测现状（见 §15 D-13）。**本轮实测证伪的两处预设已按现状登记**：需求 §9.3.2「FR-VF-01 导入校验」的三个拒收点里 `SourceNodeNotRoot` / `PrimaryClockConflict` 两条从 `.v` 到不了（§15 D-12）；§6.7 原把 `ImportError::Elaborate` 的 DiagCode 写成 `Other`，与 §6.4「三类自带」矛盾且被实测证伪，本版改为携带原 `DiagCode` |
| 导入后自动布局（T2-08） | `core::auto_layout`（§6.2.7）承担需求 FR-CG-08 的拓扑分层，`import` 在校验通过后逐图写入 `layout.positions`（§6.4）：**V1—V5 五份夹具的 10 份图**（V1 2、V2 3、V3 1、V4 1、V5 3，每图 4—18 个节点；root 与各子图各自分层）逐张过四条判据——① 每个节点都拿到位置、② 槽位按位互异（无重叠）、③ `Input` 恒在最左列、`Output` 恒在最右列、位置恒为列间距整数倍、同列相邻行距恒等于行间距、④ 每条线的驱动列严格小于消费列（被断开的 `Input` / `Dff` 入边是唯一例外，V3 的计数环与 V4 的移位环由此断在 `Dff` 上）。判据落点 `verilite-tests/tests/t2_08_layout.rs` **7** 条（四条判据逐图跑 + V2 四个全加器逐列递进 + V2 的 `Resize` 落在子模块与边界之间 + V3 断环点 + V4 反馈环铺开 + V5 不动用第 ② 档 + 两次导入逐条相同）与 `verilite-app/tests/verilog_import.rs` 的 `importing_through_the_toolbar_lays_out_every_node`（顶栏导入这一跳之后画布拿得到位置）。算法本体的 **12** 条单测落 `verilite-core/src/layout.rs`（空图、单节点、链、扇出、全覆盖不重叠、计数环断在 `Dff`、组合环、自环、被驱动的 `Input`、直通 `Output`、确定性与按 `NodeId` 升序、列绕 `y = 0` 居中）。**同版登记一处代价**：位置铺开后 §15 D-13 的缩放残留由「不好看」变成「看不见」，已在该条与本表 app 侧判据各钉一处现状 |
| GUI 层次导航与视口恢复（T2-09） | `ui::nav`（§7.7 层次导航条）承担需求 SC-05 / FR-GUI-12 的「双击子模块进入，面包屑返回」：进入判据是**同一张图的同一个 `Submodule` 实例、两次按下间隔 < `DOUBLE_CLICK_WINDOW`（0.3 s）**，由画布自记而不是用 egui 的双击计数（后者按屏幕位移累计、不认节点）；换图意图经 `Canvas::take_enter()` 交 app 落地，链的截断与跳切重置都在 `Nav` 里，**导航不进 `CommandHistory`**（视图状态）。返回后的父图取景由 §14.1 C-11 的按图 `show()` id 恢复，本版把工程代际 `epoch` 追加进该 id 并由此**关闭 §15 D-13**（换工程读回上一份缩放）。判据落点：GUI 侧 `verilite-app/tests/hierarchy_nav.rs` **10** 条（夹具是导入出来的 `top → mid → leaf` 两层工程）、模型侧 `verilite-tests/tests/t2_09_hierarchy.rs` **8** 条（三级链、实例指向现存的另一张图、无环、每图从 root 可达、同级实例共用一图、链终点无下级、每级有边界端口）、链操作 **5** 条单测在 `verilite-app/src/ui/nav.rs`。**同版订正两处过期口径**：§7.6 末条「本阶段不做的事」仍把 T2-09 列为未做，§7.7「仿真回显」条把「同一子图多次实例化时取哪一次实例的 net」写成「排阶段 1b（FR-GUI-12）」——后者交付的是视图换图不是 net 选择，回显仍只在 root 图生效 |
| 多选与封装子模块（T2-10） | `ui::canvas` 的 Shift 成组 + `ui::graphs` 的「封装 N 个」入口（§7.7 多选与封装条）承担需求 FR-GUI-18，内核落点 `GraphEditor::encapsulate`（§6.2.1）与 `Command::Encapsulate`（§7.1）：选中组迁入新建子图，父图原地留一个 `Submodule` 实例。完全落在组内的连线随节点迁入且 `WireId` 不变；**跨界连线留在父图、`WireId` 不变、组内那一端改接新实例的对应端口**，子图内补一条自边界到原节点的连线。新边界 `Input`/`Output` 的命名取**远端对应节点名**（需求 §7.7 规则三 `boundary_port_name(node) = node.name`），撞车加 `_2`/`_3`，`PortKind` 继承被接管的组内端口（`Clock` 边界封装后仍是 `Clock`）。拒收三类：空组、含未知 `NodeId`、含 `Input`/`Output`/`Clock`/`Reset`/`Enable`——边界与 root 源节点封装会留下悬空端口与漂移的 `StimulusConfig` 键。撤销/重做用整图快照（`prev_parent` / `next_parent` / `next_child`），严格等价由构造保证。**判据 15 条**：GUI 侧 `verilite-app/tests/encapsulate.rs` 7 条、内核侧 `verilite-core/src/editor.rs` 8 条单测（两侧口径见 §7.7）。**本轮踩到的一处 harness 缺陷随本版补上并登记**：无头夹具此前无法注入 Shift（egui 0.36 的 `RawInput` 没有全局 modifiers 字段），改走 `Event::ModifiersChanged` + 手势末尾清键，口径见 §14.1 C-14 |
| 编辑期多驱动高亮（T2-11） | `validate::multi_driven_ports`（§6.2.2）是画布与 `check_graph` 的唯一冲突判定：按 `Wire.to` 的目的端口计连线根数，多于一根即冲突，每个端口恰一条 `MultiDriver` Warning，**不拒收、不删线**。一次编辑对受影响图全图复检，会重报该图当前所有冲突端口。Canvas 中 / 近 LOD 染橙引脚并加 ` ⚠`，远 LOD 只染引脚；`PinInfo::wire_color` 显式保持默认色，避免污染连线。**判据 10 条**：core 侧 `verilite-core/src/validate.rs` 3 条（按目的端口计数、单驱动无冲突、与 Warning 集合一致）+ GUI 侧 `verilite-app/tests/multi_driver.rs` 7 条（两 / 三驱动保留且各报一次、仅冲突端口高亮、两个冲突端口各高亮各报一次、断连消解、undo 消解、远档无文本标记、橙色连线 stroke 为 0） |
| 阶段 2 测试 + 验收（T2-12） | `verilite-app/tests/t2_12_acceptance.rs` 六条真实 `Context::run_ui` 判据：V1 四组输入逐组核对进位 / 和；V2 四组 golden 与 4→8 零扩展；V3 单模块导入为 root、primary Clock 与 15 次单步回卷；V4 移位寄存器填满总线、rebuild 延续 DFF 与时间并清波形留断点、下一上升沿同步复位；V5 两层嵌套与三张图的 Clock 边界推断、root 输出取值片与同 `SignalId` 波形；Verilog 多驱动 Warning 经「应用修改」后仍在诊断面板可见。每条均观测模型、事件与 epaint 绘制文本 / 形状，不只测内核。另补 `verilite-sim` 两条回归：只弹信号事件时锚点与未来 tick 留原桶；同沿 Input 先经组合收敛再被 DFF 采样。**判据共 8 条 = GUI 6 + 内核 2**；不覆盖物理窗口 DPI / 字体 / 拖拽手感，不关闭 D-09 / D-12 |

> **判据路径口径（T2-07 收口）**：本表 T2-02 / T2-03 / T2-06 三行的判据落点按内移后的 `verilite-frontend/src/parse_tests.rs`、`src/elaborate_tests.rs` 登记；各版本总结段里 `verilite-frontend/tests/*.rs` 的历史提法逐字保留，不改写历史。

**验收**：V1—V5 渲染仿真、root 时钟源识别、子模块端口推断、单模块导入为 root、编辑期 `MultiDriver` Warning 可见。**五项验收面全部兑现，M2 已验收 / 已交付**：T2-12 的六条真实 GUI 判据把五份夹具从顶栏导入、激励写入、「应用修改」到「单步」串成完整链，并同时核对 root 输出取值片与波形末点；T2-02 / 03 / 04 / 05 / 11 分别提供解析展开、root / 层次、primary 时钟、子图边界与 Warning 的底层能力。T2-12 **不是新增 FR 实现**，而是阶段验收及两处已暴露缺口的修复：同沿 Input 先收敛再采样、root 输出端点反查回退。**边界如实保留**：无头 harness 不替代物理窗口视觉签收；D-09 的非 primary 多时钟排产 / 对齐在本节对应版本仍未决（后续 v1.24 已落码、v1.26 加固同 tick 次序）；D-12 的 `SourceNodeNotRoot` / `PrimaryClockConflict` 两条 `.v` 不可达形状本版仍未覆盖。

### 13.5 阶段 3（4—6 周）

emit：逐 NodeKind 映射（T3-11~T3-16）、端口名规则、导出顺序；互逆测试（T3-17~T3-20）（25 kind 图等价 + 1 kind Lut 功能等价）；版本迁移。

**验收**：25 kind 图等价 + 1 kind Lut 功能等价互逆全绿；版本迁移可用。**M3 已验收 / 已交付（T3-10）**：34 份 distinct fixture 全部迁移并再次导出回读；v1 直接加载、非 v1 迁移来源、损坏 JSON 与迁移后非法工程均按明确错误分支拒收。结构夹具按图等价，Lut 按真值表与输出波形功能等价；阶段 3 交付时 Bram / Dsp 空桩与 Async-Reset Dff 的可读导出不计入功能互逆；Bram / Dsp 的行为实现由阶段 4 的 T4-01 另行验收。阶段 3 新增 **8** 个 `verilite-tests` 集成套件（T3-01 / 10 / 14 / 16 / 17 / 18 / 19 / 20），连同 emit 单测合计 **64 + 35 = 99** 条阶段 3 判据；全仓门禁 **37 套件 / 696 passed / 0 failed / 0 ignored**。

### 13.6 阶段 4（持续）

BRAM/DSP 行为节点；小地图；激励序列；波形导出 VCD/CSV。

**T4-01 已交付**：BRAM 为固定上升沿同步写、组合读的稀疏内存，DSP 为无符号模宽乘加；两者均可由 `port_specs` 实例化、经 `lower_to_flat` 降级并由 `Simulator` 求值，导出为带命名连接的行为 Verilog 模块。端口、初值、未知值、越界、同沿 write-first、rebuild 与溢出语义见 §7.10；`verilite-tests/tests/t4_01_behavior.rs` **5** 条跨 crate 判据全绿。GUI 生命周期已补齐：BRAM / DSP 可从根图与子图调色板拖出，属性面板可编辑 BRAM `depth` / `width` 与 DSP `width`，合法变更经属性面板单次 `update_node` 原子提交并按 `set_params` 语义重建端口，零 depth / width 由 core 增量校验整条拒绝并报 `ParamInvalid`；仅改名时保留原行为参数且不再产生伪诊断。一次「应用」同时携带名称与参数，非法参数或重名冲突均回滚整份草稿与激励键迁移，成功时只生成一个可撤销 / 重做命令。回归落 `verilite-app/tests/palette_drop.rs`、`node_editing.rs` 与 `graphs_panel.rs`，core 另有校验失败全量回滚回归。当前 BRAM `clk` 是 Data 端口，root Clock 源不能直接连接，这一实际限制同样记在 §7.10。

**T4-02 已交付**：`ui::minimap` 提供全图节点 / 连线缩略图、精确当前视口与点击居中；跳转保持 scale、布局、选择与导航不变，空图、换图和小画布均有显式状态。契约与判据见 §7.11、§14.1 C-15，GUI **5** 条 + 几何 **3** 条通过。

**T4-03 已交付**：`.vvec` 文件可经激励面板原子加载到已应用网表，格式、位序、目标校验、同 tick 顺序、EOF、替换与 rebuild 契约见 §7.12；core **4** 条、scheduler **6** 条、跨 crate **7** 条与真实 GUI **3** 条判据通过。TX-03 已交付自动基准，阶段 4 与 M4 尚未验收；本机 Icarus 证据归 T4-05，不能替代其余外部门。

**T4-04 已交付**：VCD / CSV 导出合同、root net 全量收集、tick / cycle 映射、格式解析与真实 GUI 入口见 §10.3；app **4** 条导出单测、**4** 条解析级对照与 **2** 条 GUI 判据通过。T4-05 已在本机完成 Icarus VCD 与 Verilite VCD / CSV 三源对照，Ubuntu CI Run `46135524390` 亦独立通过；阶段 4 与 M4 尚未验收。

**桌面 Verilog 导出补记（2026-11-28）**：真实 egui hostile probe 先确认顶栏没有「导出 Verilog」并失败；现由独立路径框与按钮调用 `bridge::export_verilog_file`，目标为当前图而非固定 root。`verilog_export_panel` **3** 条真实 GUI 回归覆盖入口可见、当前子图导出文本与 `emit()` 逐字节一致、空路径与 IO 失败诊断且工程 / revision / 仿真时间不变；bridge **2** 条单测覆盖四种 `EmitError` 的诊断映射与未知图不触碰目标文件。Rust 全仓 **54 个测试二进制 / 46 个非空套件 / 775 passed / 0 failed / 0 ignored**，fmt、严格 Clippy、build、Python **88/88**、本机 Icarus golden **7/7 + VCD PASS**。该补记只接通已有库能力，不改变 001、持久化 schema 或 T4-05 / M4 外部门。

**T4-03 工程切换隔离补判据（2026-11-28）**：真实 egui 回归先在某工程 `[d]` 留下未提交 `0`，确认打开失败后工程与草稿不变；再成功打开已保存 `[d]=1` 的新工程并点击「写入」，断言新值仍为 `1`。成功打开 / 导入统一清理草稿、周期拖动中间值与旧向量状态，失败路径不清理；该判据只验证 app 状态隔离，不改 core 或需求。

**工程视图状态隔离补判据（2026-11-28）**：`Properties` 的草稿在选择清空后随帧释放，不新增重置分支；`Graphs::new_name` 则是跨工程复用的未提交命名草稿。真实 egui probe 先输入 `old_counter`，确认打开失败后原工程与草稿不变，再成功打开新工程，旧名字不得继续显示或成为随后「新建」的图名。成功打开工程 / 导入 Verilog 现由共用 `ui::project::open` 调用 `Graphs::forget_project()`；`graphs_panel` 与 `verilog_import` 各补 **1** 条入口回归。该修复只清理 app 视图草稿，不改 core、Project JSON 或需求。

**仿真视图状态隔离补判据（2026-11-28）**：真实 egui hostile probe 先单步、复位并重建，留下旧复位标记、断点标记、活跃实例路径与读数；确认打开失败后原工程、仿真句柄和两类标记保留，再成功打开新工程，上述状态均不得继承到新波形。成功打开工程 / 导入 Verilog 现由两个成功入口调用 `Control::forget_project()`，清理活跃集合、读数、运行反馈与波形标记；失败不进入该入口。`sim_panel` 覆盖失败保留、成功隔离与新波形标记，`verilog_import` 覆盖导入入口，各补 **1** 条真实 egui 回归。该修复只清理 app 仿真显示状态，不改 core、Project JSON 或需求。

**诊断状态隔离补判据（2026-11-28）**：真实 egui hostile probe 先留下旧工程错误，再分别执行失败打开、成功打开与成功导入；旧实现成功换工程后仍把旧错误和此前失败诊断与新工程诊断混在同一 Sink。现两个入口先用无裁剪的临时 Sink 收集本次加载诊断：成功时清空旧 Sink 并写入本次诊断，失败时只追加本次诊断，旧工程与旧诊断完整保留。新工程的 Info / Warning 均须可见，旧错误与旧失败记录不得残留。`diag_panel` 与 `verilog_import` 各补 **1** 条真实 egui 回归；该修复只改 app 诊断归属，不改 core、frontend、Project JSON 或需求。

**TX-02 已交付**：解析器与图编辑 API 的确定性黑盒变异 fuzz、PR 60 s 与 nightly 1 h 工作流、失败元数据上传及边界约束见 §12.4。binary **4** 条单测通过，60 s campaign **43,338** 案例无 panic，release **10 s** campaign **9,395** 案例无 panic；全仓 **44 套件 / 742 passed / 0 failed / 0 ignored**，严格 Clippy 通过。该结果不证明无 bug，也不替代覆盖率引导 fuzz。

**TX-03 已交付自动基准**：B1/B2 固定夹具与生成器、B2/B3 criterion、B1/B4/B5 app 侧测量、启动与 RSS 打点、Windows nightly 趋势工作流均已落地；B3 另由 `runtime_bench b3` 覆盖 JSON 解析后的 GUI 构造与完整无头首帧，避免把核心解析时间冒充加载到可交互；夹具形状、JSON 字节一致与 B2 推进共 **4** 条单测通过。为把 B2 从约 2.40s 降到 **0.846s**，仿真内核改为同 tick 双堆、共享实例路径、预计算输出 / 输入 / 控制 net 索引、`SmallVec` 位运算、复用求值缓冲与稠密 / 稀疏混合 ID 存储；波形历史改为查询时才 `make_contiguous`，公开查询因此需要 `&mut self`。本机自动测量五项均在阈值内，详见 §11.5；全仓 **43 个非空测试套件 / 747 passed / 0 failed / 0 ignored**。**边界**：B1 无头 UI 与 B4 首帧 CPU 代理不替代物理窗口，B5 是采样 RSS 而非峰值分配审计；TX-03 只交付测量与优化，不关闭 T4-05 或 M4。

**T4-05 参考机自动验收收口与 DEC-09（2026-12-01，已关闭）**：PO 决定以自动化测量取代人工验收（DEC-09），本轮据此在 DEC-06 参考机上执行 `tools/run_reference_acceptance.ps1 -PoApprovedReferenceDeviation` 全量采集。首次采集与 criterion 构建并发，B1 峰值 **20.131ms**、B2 中位数 **990.565ms**，B1 判 `proxy_within_budget=false`，未予归档；静默复跑 `runtime_bench b1` 三次得峰值 **4.896 / 10.160 / 5.382ms**，确认失败源于负载污染而非代码回归；首轮失败 JSON 与三份复跑 JSON 一并归档在 `diagnostics/`，遂以 `-SkipBuild` 重采整套：B1 mean / peak **1.409 / 4.994ms**（三相位峰值 2.311 / 4.994 / 2.138ms，掉帧 0）、B2 中位数 **822.260ms**、B3 核心 **8.020ms** / GUI 首帧 **105.840ms**、B4 入口代理 **379.961ms**、B5 RSS **316,813,312 字节**，`summary.json` 记 `reference_machine=true` 与 `dirty_worktree=true`（未提交改动仅为结项材料与工装脚本，被测 EXE 仍为 `086d12a6…`），`environment.json` 记 `po_approved_reference_deviation=true`，70 个文件与 69 项 SHA-256 归档至 `evidence/reference/cc273b7/acceptance/`，`sha256sum -c` 全通过。工装侧新增 `human_signoff_required=false` 与 `acceptance_basis` 两个判据字段并补 1 条回归，Python **144 → 145**；`physical_window_measured` 与 `human_signoff_complete` 继续为 `false`，不声称任何人工观测。与 `5ac3f81` 基线（B1 peak 3.652ms）相比，本基线 50% 相位峰值升至 4.994ms，归因于内嵌 Noto Sans SC 的字形装配开销，仍在 16ms 预算内。两项无法自动测量的子判据按 DEC-09 转为已接受限制：CO-06 B1 的 GPU 真实呈现帧时延（`FrameMeter` 与 bench 仅计 CPU 面板构建）、CO-07 B4 的物理 Explorer 双击手势（采集仍为 ShellExecute）。EXE 未变更（`086d12a6…`），验收候选包无需重生；`runtime_bench` 与 `verilite-app` 输出的 `acceptance` 文案沿用 DEC-09 前措辞，以 `summary.json` 的 `acceptance_basis` 为准。T4-05 / M4 关闭后仅剩 BG-04 （发布 Tag、程序包、源码包与校验和），正式发布仍需 PO 单独授权。

**第十九轮 CI 归档（2026-12-03，D-09 落码后首轮）**：推送 `9e837dd`（D-09 多时钟排产与合规证据刷新）触发公共 CI Run `47019169181`（#26）五作业全绿，Windows `test` 54 个测试套件 **782 passed / 0 failed / 0 ignored**（D-09 新增 5 条回归随本轮首次进入公共 CI，与本机一致）、Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照、`doc-check` **23/23 + A5b**、`licenses` 四项检查与 `tools/check_compliance.py` 通过。本轮前两次运行失败已定位修复：Run `47018248515`（#24）的 `licenses` 因 `pin-project-lite 0.2.17` 被 yank 失败（同轮 Windows `test` 已为 **782 passed**），`b7a206d` 以 `cargo update -p pin-project-lite` 升至 0.2.19；Run `47018727792`（#25）的 `golden` / `licenses` 因 `Cargo.lock` 哈希与合规 manifest 失配失败，`9e837dd` 以 cargo-deny 0.22.2 重生成报告、许可 TSV、manifest 与校验清单后通过。`evidence/ci/` manifest 18 → **19** 轮、`SHA256SUMS.txt` 55 → **58** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项状态。

**第十八轮 CI 归档（2026-12-02，`v0.1.0` 发布后第二轮）**：推送 `73ed8a4`（第十七轮证据与文档级联提交）触发公共 CI Run `46798762513`（#22）五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`，发布 EXE 保持不变）；`evidence/ci/` manifest 17 → **18** 轮、`SHA256SUMS.txt` 52 → **55** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项状态。

**第十七轮 CI 归档（2026-12-02，`v0.1.0` 发布后首轮）**：`v0.1.0` 发布推送（`5a27f5f`，发布记录提交）触发公共 CI Run `46795665466` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**、Ubuntu `golden` 自测 Python **145/145**、`doc-check` **23/23 + A5b**（代码基线仍为 `cc273b7`，发布 EXE 保持不变）；`evidence/ci/` manifest 16 → **17** 轮、`SHA256SUMS.txt` 49 → **52** 项，`tools/check_ci_evidence.py` 通过。项目保持正式结项状态。

**v0.1.0 发布归档与正式结项（2026-12-01，BG-04 关闭）**：PO 于 2026-12-01 授权执行 BG-04。发布版本 **v0.1.0**，annotated Tag `v0.1.0` 指向发布提交（SHA 以 `git rev-parse v0.1.0` 解析）；程序包 `Verilite-0.1.0-windows-x86_64.zip`（EXE `086d12a6…`，22,965,760 字节，含 `RELEASE-NOTES.md`、文档、许可证与 `evidence/{ci,compliance,reference}`）与源码包 `Verilite-0.1.0-src.zip`（`git archive`，不含 `target/` 等本机文件）已生成；外层 SHA-256 清单归档为 `evidence/release/v0.1.0/SHA256SUMS.txt`。closeout/08 的归档前置条件、发布记录、验收结论与介质归档已回填；签字按 DEC-09 不填写，培训与维保登记为不适用（未约定）；GitHub Release 页未创建（PO 未授权）。项目正式结项，剩余登记项仅为已接受的 CO-01—CO-07 限制。

**T4-05 第十五轮 CI 归档（2026-12-01，DEC-09 后首轮）**：DEC-09 提交 `7ff2742` 的公共 CI Run `46573743762` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored** 与本机一致（本轮只改文档与结项材料，代码基线仍为 `cc273b7`、发布 EXE 仍为 `086d12a6…`、验收候选包无需重生），Ubuntu `golden` 自测 Python **145/145** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**；`evidence/ci/` manifest 14 → **15** 轮、`SHA256SUMS.txt` 43 → **46** 项，`tools/check_ci_evidence.py` 与 `tools/check_compliance.py` 均通过。T4-05 / M4 保持关闭，剩余阻塞仅 BG-04 发布归档。

**T4-05 第十三轮 CI 与 `cc273b7` 候选包重生（2026-12-01，未关闭）**：第十三轮公共 CI Run `46560336526` / `cc273b7` 五作业全绿，Windows `test` 54 个测试套件 **777 passed / 0 failed / 0 ignored**（与本机一致），Ubuntu `golden` 自测 Python **144/144** 并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` **23/23 + A5b**；十三轮运行元数据、日志包、统一摘要与 **40** 项 SHA-256 已固化到 `evidence/ci/`，由 `tools/check_ci_evidence.py` 校验。验收候选包重生为 `Verilite-0.1.0-windows-x86_64-cc273b7-acceptance-candidate.zip`（139 个成员，仅收录 Git 跟踪文档与证据；`7c0a306` 包内未被 Git 跟踪的 `docs/build-deploy-user-guide.md` 副本不再收录），其 EXE 含 `F9` 帧计复位（22,965,760 字节、SHA-256 `086d12a6…`）；`7c0a306` 包无 `F9`，降级为历史参考且不得用于新 B1 读数法。B4 自动窗口可见性按新二进制补测 5 次最坏 **598.029ms**、均值 **310.019ms**（证据 `evidence/reference/cc273b7/b4-windows/`，`physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`）。B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍未完成，T4-05 / M4 仍开放。（本段为该轮快照口径；同月 DEC-09 已取消人工签收，见上段。）

**T4-05 第十二轮 CI 与物理验收执行卡（2026-11-30，未关闭）**：第十二轮公共 CI Run `46432356795` / `218a268` 五作业全绿；十二轮运行元数据、日志包、统一摘要与 **37** 项 SHA-256 已固化到 `evidence/ci/`。Windows `test` 维持 54 个测试套件 **776 passed / 0 failed / 0 ignored**，Ubuntu `golden` 自测 Python **144/144**（含 DEC-08 登记的文档回归）并完成七例 Icarus 文本 golden 与 VCD 三源对照，`doc-check` 23/23。closeout 验收方案新增物理验收执行卡，按准备、AC-12、B4、B1、B2/B3/B5、收口六步供 DEC-06 参考机单次上机会话使用；本机无 `ffprobe`，卡内要求记录 ffmpeg 便携版来源与哈希或改用逐帧人工回放，不得以代理数据替代。本轮归档与新执行卡提交留在本地未推送，`physical_window_measured=false`、`human_signoff_complete=false` 保持不变，T4-05 / M4 仍待 B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收。

**B1 物理读数口径修正与帧计复位（2026-12-01，未关闭）**：`FrameMeter` 顶栏读数原本只有启动以来累计的 `peak` / `掉帧`，无法按相位判读；60fps 录屏相邻帧差又有 **16.67ms** 的采样下限，逻辑上无法判定 ≤16ms，本机 180Hz 显示还会把 5.56ms 的真实呈现混叠为 16.67ms。PO 当日选定「加复位帧计」：应用新增 `F9` 复位（`FrameMeter::reset`，含 hover 提示），物理 B1 改为每相位复位后读 `peak` / `掉帧`，与 11.5 节 B1 判据的同一生产仪器一致；`app` 补 1 条复位回归（全部计数器归零），本机 Rust **777/777**。closeout/04 的 6.3 与 6.7 已同步改写；上一段所述 60fps 逐帧口径由本段取代。物理测量与人工签收仍未发生，`physical_window_measured=false`、`human_signoff_complete=false` 保持不变，T4-05 / M4 保持开放。

**T4-05 第十一轮 CI、验收候选包重生与 DEC-08 遗留接受（2026-11-30，未关闭）**：第十一轮公共 CI Run `46427063249` / `7c0a306` 五作业全绿；十一轮运行元数据、日志包、统一摘要与 34 项 SHA-256 已固化到 `evidence/ci/`，Windows `test` 汇总 54 个测试套件 **776 passed / 0 failed / 0 ignored**（含字形回归），Ubuntu `golden` 自测 Python **143/143** 并完成七例 Icarus 文本 golden 与 VCD 三源对照。基于 `7c0a306` 重生 v0.1.0 Windows 内部验收候选包，外部 SHA-256 绑定包内 `SHA256SUMS.txt`；包内文档与证据为工作树归档轮次，由清单哈希约束。PO 于 2026-11-30 按 DEC-08 书面接受 D-09、D-12、TX-04 OQ ③ 与 001 侧伴随缺口 1—5 为 v0.1.0 已登记限制；001 保持 v0.5.13 冻结。B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍未完成，T4-05 / M4 保持开放。

**T4-05 第十轮 CI、DEC-06 参考机代理与 B4 窗口可见性补测（2026-11-30，未关闭）**：第十轮公共 CI Run `46403992353` / `5ac3f81` 五作业全绿，十轮运行元数据、日志包、统一摘要与 31 项 SHA-256 已固化到 `evidence/ci/`。PO 批准当前机器作为正式参考机（DEC-06），干净 `5ac3f81` 基线 B1—B5 自动代理全部达标：B1 mean / peak **1.253 / 3.652ms**、B2 中位数 **735.757ms**、B3 GUI 首帧 **78.630ms**、B4 入口代理 **394.492ms**、B5 RSS **302.200MiB**。新增 `tools/measure_windows_startup.py` 以 ShellExecute、Win32 进程枚举、`IsWindowVisible`、标题与正面积检查补测 B4，绑定 `7f9a0a3` 的 5 次结果为 **308.090 / 255.592 / 277.563 / 246.809 / 269.295ms**，最坏 **308.090ms**；JSON / CSV / SHA-256 归档至 `evidence/reference/7f9a0a3/b4-windows/`，新增 **12** 项回归使 Python **131 → 143**。该证据明确 `physical_acceptance_evidence_complete=false`、`recording_included=false`、`human_signoff_complete=false`，不是人工 Explorer 双击，也不证明首帧绘制或人工可交互。B1 真实呈现、B4 人工双击/录屏与 B1—B5 人工签收仍未完成，T4-05 / M4 保持开放；本轮未提交、未推送。

**T4-05 公共 CI 第四轮与采集器复跑（2026-11-28，未关闭）**：Run `46135524390`（`745d61e`）的 Windows `test` 与 Ubuntu `golden`、`fuzz`、`doc-check`、`licenses` 五作业全部通过；Windows 日志汇总 **54 个测试套件 / 775 passed / 0 failed / 0 ignored**，Ubuntu `golden` 完成 Python 检查器自测、Icarus 安装、七例文本 golden、VCD 三源对照与 T4-05 golden / behavior / counter 回归。Run `46136169923`（`0155ea7`）对参考机型采集器与文档提交复跑，五作业同样全部通过。两轮运行元数据、日志与 SHA-256 已归档到 `target/ci-evidence/`；BG-01 关闭，但 B1 / B4 物理窗口测量与 B1—B5 人工签收仍未完成，T4-05 / M4 保持开放。

**T4-05 公共 CI 第三轮与 B3 代理补记（2026-11-28，未关闭）**：Run `46133700752` 的 `golden`、`doc-check`、`fuzz`、`licenses` 四作业通过；Windows `test` 暴露 `t4_05_behavior.rs` 仍把 Verilog / VCD / CSV 夹具按检出后的 CRLF 原始字节比较。现统一在文本夹具读取处归一化 CRLF，并用真实 CRLF 字节探针验证两条 T4-05 回归通过。B3 新增 `runtime_bench b3`，记录 JSON 解析、GUI 构造、首帧与第二帧累计时间，明确不含进程启动、GPU 呈现和物理窗口可见性。第四轮 CI 与参考机型 B1—B5 物理验收仍待取得。

**T4-05 进展（2026-11-28，未关闭）**：V1—V5、BRAM / DSP 联合夹具、16 tick `.vvec`、Rust 对照、七例独立 Icarus 检查与 VCD / CSV 三源检查已落地；同 tick 过期组合快照缺陷已修复。本机安装 Icarus Verilog 14.0 后，真实执行结果为文本 golden **7/7 PASS**、T4-05 VCD **PASS**、Python 回归 **88/88**（golden **15** / 波形 **58** / 文档 **15**）。真实工具暴露的保留字、`$strobe` 时序、`$finish` 诊断、多行 VCD 头部、`$comment` / `$dumpall`、缩短向量扩展与 tick 对齐问题均已修复并补回归；分行 `$timescale` 取值间空白与 `$end` 终止校验、分行 `$enddefinitions` / `$end`、同一行结束标记水平空白、多行 `$comment` 与 `$comment` 起始水平空白均已兼容，重复 timescale 声明已拒绝，合法分行 `$var` 声明与未闭合声明拒绝已收口，分行 `$var` 起始标记后的制表符等水平空白已兼容，未闭合注释、`string` / `real` 输出声明、real / string 值变化与声明类型错配、畸形向量变化、声明阶段多余字段向量、倒序 golden 样本与未知 VCD dump 指令均被拒绝，`$dumpvars` / `$dumpall` / `$dumpoff` / `$dumpon` 及同行 `$end` 形式均按 VCD 语义放行，golden 起始 UTF-8 BOM 已兼容，golden 临时目录创建失败已收口。全仓 **54 个测试二进制 / 46 个非空套件 / 775 passed / 0 failed / 0 ignored**，fmt、严格 Clippy 与 build 通过。**仍未关闭**：B1 / B4 物理窗口测量和 B1—B5 人工签收。

**验收（已按 DEC-09 自动判据满足）**：golden 回归与第二十八轮 Ubuntu CI 五作业已通过（Windows **794** 条含 `step_delta` 多 delta 收敛回归；第二十七轮 793 条含 DFF 初值次序回归；第二十六轮 792 条含调度键取值表回归；第二十五轮 791 条含仅切 Reset 极性守护、第二十四轮 790 条含运行时 Reset 极性回归）；DEC-06 参考机 B1—B5 自动代理全部达标，B4 自动窗口可见性补测按 `cc273b7` 二进制最坏 598.029ms；**B1—B5 已由 DEC-06 参考机上的自动化工装判定全部达标（人工签收按 DEC-09 取消，CI 门禁不阻塞，口径见 §12.5 与需求 §10 OQ-97 的已登记偏差）**。

---

## 14. 风险与缓解

| 编号 | 风险 | 影响 | 缓解 | 阶段 |
|---|---|---|---|---|
| R-01 | `egui-snarl` 缩放/交互冲突 | 画布体验 | **已 spike，结论见 §14.1：可行，无需外层自定义视口变换**；须关闭 `selectable_labels`、显式设定缩放区间，视口裁剪与撤销语义由 app 侧兜住（C-9 / C-10） | 0 |
| R-02 | `sverilogparse` 对 `always` 支持不足 | FR-VF-02 | **已 spike，结论见 §14.2：其模块 AST 无过程块落点，且依赖链在本机不可构建——缓解措施已执行完毕，技术路线取本行原备选「自写最简子集解析」（§7.6），由 T2-02 起落码** | 2 |
| R-03 | 四态 X / 位宽回传与 Icarus 不一致 | 结果争议 | 严格 IEEE 1364；需求 §4.6.4 文档化；golden 对照 | 1a |
| R-04 | 降级后实例路径错位 | 回显错位 | FR-SIM-12 单测 + golden | 1a |
| R-05 | 大规模图渲染卡顿 | 交互 | 阶段 0 视口裁剪；阶段 1 文本缓存 | 0/1a |
| R-06 | 导出互逆失败 | FR-CG-06 | 需求 §4.6.10 映射表；逐 NodeKind 互逆测试；Resize 两 mode 统一；root 源节点导出名固定；命名连接；不可推断报错；Enable 边界导入未交付报错 | 3 |
| R-07 | PortKind 回读推断漂移 | FR-CG-06 | 需求 §4.6.11 推断算法 + 导出器义务；fixture 覆盖 Clock 边界；root 边界恒 Data | 2/3 |
| R-08 | B4 启动超时 | 首屏体验 | §11.4 后端探测超时 + 不加载上次项目 | 0 |
| R-09 | 成功/失败路径诊断被静默丢弃 | FR-GUI-24 / OQ-50 落空 | `LoadedProject.diagnostics` + `LoadError::InvalidProject(diagnostics)` + `LoadError::Json`/`VersionMismatch` 由 app 转诊断 + `EditorHandle::take_diagnostics` + `SimHandle::take_diagnostics` + §9.2「诊断回传约束（成功与失败路径）」 | 0 |
| R-10 | 阶段验收引用未交付能力 | 阶段无法签收 | §9.2「阶段可行性约束」；每个 `DiagCode`/类型/接口必须在该节交付表（含 prose）字面出现 | 0 |

### 14.1 R-01 spike 结论（T0-10 / T0-11 / T0-12 / T0-13，阶段 0）

**总结论：可行。缩放、平移、节点拖拽、连线均由 `egui-snarl` 0.12 原生提供，不需要外层自定义视口变换。** 但落地必须满足下列 15 项约束，其中 C-1 是 R-01 所指「交互冲突」的真实形态。

**C-1 必须关闭 `selectable_labels`（否则节点拖不动）**：egui 0.36 默认把 `Label` 变成可选中文本，其选区拖拽会吞掉 snarl 的节点拖动——实测抓在节点标题**文字上**拖拽完全无效，抓标题**空白处**才有效。在调用 `Snarl::show` 前置 `ui.style_mut().interaction.selectable_labels = false` 后，标题区域全部可拖。

**C-2 必须显式设定缩放区间**：`SnarlStyle` 默认 `max_scale = 2.0` 过窄，且首帧 auto-fit 会按内容尺寸把 scale 顶到上限（实测 2 节点、世界间距 200 → scale 3.145）。本项目取 `min_scale = 0.1`、`max_scale = 4.0`，覆盖 §7.7 三档阈值 0.4 / 1.2。**首帧 scale 随内容变化**，T0-12 若要稳定的初始档位须显式设定初始视图。

**C-3 LOD 的 scale 只能在 viewer 回调内读取**：`Snarl` 无公开的 scale/transform getter，`SnarlViewer::current_transform` 的 `TSTransform` 也未在 `egui_snarl` 下重导出。初始 spike 使用 viewer 回调内的 `ui.ctx().layer_transform_to_global(ui.layer_id())`；T4-02 核对 0.12.0 源码后改由公开的 `current_transform(&mut to_global, ...)` 记录并覆盖本次变换，`.scaling` 即 LOD 分档用的 scale、`.translation` 即平移。该回调在 snarl 钳制 scale、注册平移缩放之后、持久化与逆变换之前调用，故也是小地图一次性跳转的合法入口。**帧结束后用 `layer_id_at` 查不到该变换**，故 Canvas 仍须在回调里记录，不能在帧末查询。

**C-4 viewer 的 `Ui` 是世界坐标**：`ui.max_rect()` 直接等于节点世界矩形，`ui.pixels_per_point()` 恒为 1.0（snarl 用 layer 变换而非 ppp 实现缩放）。因此 §7.7「命中测试按屏幕像素最小半径 8px」在 viewer 内须换算为 `8.0 / scale` 世界单位。

**C-5 画布内的投放区不能注册 widget（否则收不到调色板载荷）**：`Snarl::show` 已在整个画布矩形上注册背景拖拽交互，之后在同一矩形上 `ui.interact(..., Sense::hover())` 得到的 `Response::hovered()` **恒为 false**，故 `Response::dnd_release_payload` 永不触发（实测载荷确实存在、`any_released()` 为真，只有 hover 位被挡）。正确通道是不注册任何 widget，直接判「本帧有释放 + 释放点落在 `ui.max_rect()` 内」后取 `egui::DragAndDrop::take_payload::<PaletteItem>(ctx)`。另：调色板按钮须显式 `Button::sense(Sense::click_and_drag())`，默认 `ui.button` 只有 click sense，不产生拖拽载荷。

**C-6 断连手势是右键点引脚，不是拖到空白处**：snarl 把「引脚拖拽释放到空白」定义为打开上下文菜单（`has_dropped_wire_menu` / `show_dropped_wire_menu`），**不删线**；真正的断连入口是右键引脚触发 `drop_inputs` / `drop_outputs`。因此 §7.7 的连线交互须按此手势实现，且 snarl→core 的断连回写以「core 有、snarl 无」的差集为准。

**C-7 节点矩形上不得再注册交互 widget，点击要跨两帧判**：在 `final_node_rect` 里对节点矩形 `ui.interact(rect, Sense::click())` 会吃掉引脚右键，断连手势随之失效（与 C-5 同源：snarl 已占用该区域的交互）。该回调只收集矩形、不注册任何 widget，选中判定改由 Canvas 自己在按下帧记 `press`、在释放帧比对命中节点。另注：egui 在**释放帧**就清掉 `press_origin`，所以「按下点」必须上一帧存下来，不能当帧从 `Response` 反查。

**C-8 缩放比逐帧收敛，变换未落定前引脚命中区与绘制位置错位**：一次滚轮之后 snarl 的 scale 还会连续漂好几帧才停（实测两节点夹具：1.545 → 1.803 → 2.062）。漂移窗口内，落在**画出来的**引脚圆心上的释放点不被接受，被接受的落点偏移约 +10 屏幕像素（scale 1.88–2.02 区间实测），圆心四周 ±5px 内全部失败；等 scale 连续两帧不变后，三档任意缩放比下引脚连线都正常。因此：① 无头测试取坐标前必须收束到 scale 稳定；② LOD 档位与视口裁剪用的变换是**上一帧**捕获的（C-3），缩放过程中档位滞后 1–2 帧，人手速下等价于一帧内，不作缺陷处理；③ §7.7「缩放后连线命中准确」的验收口径是收敛后的静止态；④ **无头夹具必须按真实帧率注入 `RawInput::time`**（T2-09 实测）：egui 0.36 只有这一条时间通道（没有 `Event::Time`），而 snarl 的缩放动画与 egui 的点击累计都读它。harness 每帧给 1 秒（`FRAME_DT = 1.0`）实测打红 `graphs_panel` 14 条里的 13 条既有判据与本版全部层次导航判据，改成一帧 1/60 秒后同批立刻复绿——时间步长不是无关变量；它还必须单调递增，回退会撞 `emath::History` 的断言。双击类判据按 `ui::canvas::DOUBLE_CLICK_WINDOW` 造帧，普通单击之间留更大的间隔（§7.7 层次导航条）。

**C-9 snarl 不做视口裁剪，裁剪只能由挂载集合控制**：实测 20 节点（15 个在屏外）仍有 20 次进入 viewer 回调，500 节点全量进入——`Snarl` 不为节点做可见性剔除。由此三条派生约束：① **首帧必须全量挂载**，auto-fit 只看得见已挂载内容且只在首帧发生一次（删掉 36/40 个节点后 scale 仍停在 0.78625，不会重算），首帧就裁会把初始档位钉死在局部；② **挂载集合不得为空**：变换只能在 viewer 回调里读（C-3），一个节点都不挂就读不到新变换，视口永久卡在旧位置，故视口落在空白处时保留离视口中心最近的 1 个节点，且当前选中节点强制保留以免拖拽中途被裁掉；③ 已挂载但出屏的节点**不产生绘制输出**，故「渲染数」是屏内节点数的代理，不能当作挂载数用。

**C-10 画布回写的节点位置必须按手势合并**：snarl 给新插入节点的位置是 `[0.0, 0.0]`，与 core 的「`positions` 无记录」不等价，逐帧按 `Option` 比较会给每个新建节点凭空提交一条 `MoveNode`；一次拖拽逐帧回写更会吃掉几十层撤销栈——实测 core 加一个节点后只收一帧，撤销栈顶就变成 `MoveNode`，Ctrl+Z 撤不掉那个节点。正确口径：与 `positions.get(id).copied().unwrap_or([0.0, 0.0])` 比较，位置先入待提交表，只在松手帧（`pointer.any_down() == false`）一次性提交，一次拖拽恰好一条命令。

**C-11 snarl 的视口状态挂在 `show()` 的 id 上，每张图必须有自己的 id**：多张图共用 `"verilite-canvas"` 时，即便 `Snarl::new()` 已重建、core 侧节点全部挂载（实测 2/2 进回调、引脚圆与节点轮廓照常画出），切过去的那张图也不再 auto-fit——`scale` 恒为 1.0、`layer_transform_to_global` 取不到变换，且**节点标题与端口名一个字都不画**；把 id 改成 `verilite-canvas-{graph}` 后同一夹具首帧即 auto-fit 到 3.34、标题齐全。两条推论：① id 按图分片顺带让每张图保住自己的视口，故 T2-09「返回后父图视口恢复」不得退回共用 id；② 切图时 Canvas 侧缓存的变换必须一并清掉（`transform = None`），否则首帧会拿上一张图的缩放去做 LOD 分档与裁剪。**自本版（T2-09）起 id 的口径是 `verilite-canvas-{epoch}-{graph}`**：`epoch` 随 `Canvas::reset_view()` 自增，把上一份工程留在 egui memory 里的视口键整体作废（§15 D-13 由此关闭）。推论 ① 的「每张图保住自己的视口」因此只在同一份工程内成立——这正是 T2-09「返回后父图视口恢复」要的边界：同一份工程内跨图保留，跨工程一律失效。

**C-12 `egui-snarl` 0.12 的 wire widget 钩子是死代码**：`SnarlViewer::has_wire_widget` 与 `show_wire_widget` 在整个 crate 里**没有任何调用点**（0.12.0 逐文件核对，只有 trait 默认实现），实现它们不会画出一个字，也不会得到任何点击事件。故 §7.7 的连线取值回显只能由 app 自绘：`Snarl::show` 返回后，用 C-7 收集的节点世界矩形 + C-3 记录的视口变换把世界中点换算到屏幕，画进 `Order::Foreground` 图层，命中测试自己按矩形判。**不得改成在 `show_wire_widget` 里画**——那是把一个不存在的通道当依据。连带口径：叠层不注册 widget（C-5 / C-7 同源风险），远档不画片。

**C-13 刚由禁用变亮的按钮，下一帧的点击不被认领**：egui 0.36 的 `Response::clicked()` 由 `clicked_by(PointerButton)` 决定，而 CLICKED 标志要求**按下帧**该 widget 的 id 已被判为悬停，悬停判定用的是**上一帧**的布局结果。于是「同一帧点『运行』让『暂停』由灰变亮，紧接下一帧按下 + 释放」点不着：实测按下帧 `pointer.button_clicked(Primary)` 为真、`interact_pos` 正落在按钮矩形内，而 `clicked_by(Primary)` 为假、该 widget 的 `hovered()` 亦为假。真人操作天然多给一帧，手感无影响；**无头交互测试必须在换态帧之后先跑一帧再取落点点击**（现有 `click_bar` 的取落点帧正好充当该帧）。派生约束：置灰判定与点击判定同帧完成的面板，其状态机跨两帧推进，测试与验收都不得假设「一帧点、下一帧就停」。
**C-14 无头 harness 的修饰键只能经 `Event::ModifiersChanged` 注入**：egui 0.36 的 `RawInput` **没有** `modifiers` 字段——全局修饰键是 `Context` 从事件流里累加出来的，故 `Event::PointerButton { modifiers }` 只改这一条事件自带的那组，`ui.ctx().input(|i| i.modifiers.shift)` 读到的仍是全局那份。Shift+点击类判据必须在同一帧的事件向量**首位**插 `Event::ModifiersChanged(Modifiers { shift: true, .. })`，手势结束后再补一帧 `ModifiersChanged(Modifiers::default())` 清键：不清则 Shift 漏进下一次普通点击，「非 Shift 点击清组」（§7.7 多选与封装条）这类判据会被夹具自己洗掉。T2-10 之前 harness 没有这条通道，故多选封装判据长期只能测到按钮文案。


**C-15 小地图必须读全模型，精确视口只能从 `draw_background` 取得**：C-9 的挂载集合是视口裁剪结果，`final_node_rect` 也只回调已挂载节点，二者都不能充当「全局」来源；小地图因此另遍历当前图的全部节点 / 连线，并用已观察尺寸加估算值补齐离屏节点。`draw_background` 的 `viewport` 是精确世界视口，与 C-9 为保挂载而外扩的裁剪视口不同。点击反算出的世界中心在下一帧 `current_transform` 只改平移，公式为 `translation = 上一帧屏幕视口中心 - 目标世界中心 × scale`；不在该回调改 scale，也不写 core 位置。前景面板是唯一允许的交互 widget，Canvas 点击与调色板投放都要排除它（§7.11）。

**实测帧预算（无头只含 egui UI pass，不含 tessellation 与 GPU 呈现）**：500 节点夹具首帧全量挂载，auto-fit 后 scale 被 min_scale 0.1 钳住，稳定帧挂载 399（余下 101 个在屏外，C-9 的裁剪生效）。本组数值是 1a 的最终布局（两条顶栏 + 右栏三页签 + 诊断与波形两条底栏）下重测，画布仍是 650px 宽。**夹具一**：500 个无连线 Const、未「应用修改」——release 六次运行均值 **2.49—3.41ms** / 峰值 **3.49—5.16ms** / 掉帧 0；同一夹具缩放到近档只挂 1 个节点后均值 0.07—0.11ms；debug 构建均值 26.8—29.4ms / 峰值 30.9—38.9ms，近档 1.22—1.27ms。**夹具二（v0.20 随 T1a-08 新增）**：500 节点两两连成 250 根线、建起仿真句柄并步进四步，停在 scale 0.434 的中档，全 500 节点挂载、**250 张取值片 + 64 条波形迹线**同时在场——release 三次运行均值 **6.09—6.57ms** / 峰值 **8.39—10.82ms** / 掉帧 0—2；debug 均值 46.7ms。两档之差**不能全部归给回显**：夹具二比夹具一多挂 101 个节点、且停在中档（端口名照画），量的是「回显叠层 + 波形 + 中档节点」的合计。即便如此，1a 的全部绘制量仍远在 33ms 内。区间是多次运行的实测散布，不是估计。故 FR-GUI-06 的「500 节点 ≤ 33ms」以 **release 构建 + 生产 `FrameMeter`** 为验收口径（§11.5），debug 数值只作开发参考；端到端含呈现的 B1 仍须真机窗口量。

**版本绑定（R-01 副产物）**：`egui-snarl` 0.12 依赖 egui 0.36，故 `eframe` 锁 0.36（**不是** 0.37）；`egui_plot` 须取 0.37（0.36 会拉入 egui 0.35，导致依赖树出现两份 egui）。

**egui 0.36 破坏性变更（影响 §6.1 app 骨架）**：`App::ui(&mut Ui, &mut Frame)` 取代 `update`；`egui::Panel::{top, bottom, left, right}` 取代 `TopBottomPanel` 等；`.default_size()` 取代 `.default_height()`；`Context::run_ui` 取代 `Context::run`。

**wgpu 30 后端配置（影响 §2.3）**：`InstanceDescriptor` 无 `Default`（需要 display handle），后端优先级须改写 `WgpuConfiguration::default()` 内的 `WgpuSetup::CreateNew`，不能自行构造。

**验证方式与其局限**：开发机桌面处于锁屏状态，无法目视验收窗口外观；spike 改为无头驱动 `Context::run_ui` 并检查 `FullOutput.shapes`，7 条测试落在 `verilite-app/tests/zoom_spike.rs`（缩放增/减、缩放区间覆盖三档、平移、节点拖拽回写、视图变换不污染 `LayoutData`、scale 读取通道）。两条测试基础设施约束：snarl 的节点矩形存在 egui memory 中，**跨帧必须复用同一 `Context`**；连线渲染为嵌在 `Shape::Vec` 内的 `Path`，计数须递归。**窗口外观与真实鼠标手感仍待人工签收。**

### 14.2 R-02 spike 结论（T2-01，阶段 2 开工前）

**总结论：`sverilogparse` 不满足 FR-VF-02，前端技术路线定为本文 §14 R-02 的原备选——自写最简子集解析，落点 T2-02（§7.6）；D-02 随本版关闭（§15）。下面两条证据相互独立，任一条单独成立即足以否掉该 crate；第二条不止针对它，是本机的环境约束。**

**证据一：该 crate 的 AST 形态装不下过程块**（docs.rs `sverilogparse` 0.3 的公开条目，本版抓取）。crate 自述是 "A structural verilog parser written in Rust"，根结构体文档为 "Packages all content in structural verilog, in an unmodified manner"；入口 `SVerilog::parse_str` 返回的 `SVerilog` 只带一个 `modules` 表，元素为 `(Substr, SVerilogModule)`，而 `SVerilogModule` 的公开字段只有四个：`ports`、`defs`、`assigns`、`cells`。需求 §9.1.2 的 V2 / V3 / V5 与 FR-VF-02 要求的 `always @(posedge clk)` 单条非阻塞赋值加同步复位 `if/else` 是过程性构造，这套 AST 里没有任何节点能承载它们。所以「支持不足」的形态不是解析得差，而是解析结果表达不出来——与本文 §14 R-02 的措辞相比，实际结论更强。另有一条次级口径问题：其错误通道给的是自由格式文本，与需求 FR-VF-07 要求的文件 / 行 / 列定位不同源，即便证据一不成立也仍要在它外面再包一层错误转换。

**证据二：该 crate 在本机不可构建，故 spike 的「实测解析」半程未跑成**（本版实测）。把 `sverilogparse` 0.3 加为 `verilite-frontend` 的 dev-dependency 会拉入 19 个包，构建止于其依赖 `stacker` 的 build script：C 工具链把它的 `src/arch/windows.c` 读成密文，报 C4819 编码警告加 C2059 / C2018 / C3872 三个语法错，出错字节是 0x40 / 0x1f / 0x15 一类不可能出现在 C 源码里的值。根因是本机对 vendored crate 源码的静态加密——`rustc` 读得到明文，Read / Bash / Python 与 C 编译器读到的是密文，而本项目约定**不绕过该加密**。由此得到一条比 R-02 宽得多的派生约束：**任何带 C 构建步骤的依赖在本机一律构建失败**。本项目现有依赖树全为纯 Rust，不受影响；后续新增依赖（含 parser generator 一族，`pest` 正经 `stacker` 走 C）须先把这条当硬门槛。**因此本版没有「`sverilogparse` 遇到 `always` 究竟给什么错误」的实测数据**：按需求 §9.1.2 写好的 V1—V5 加一份故意写坏的样例夹具从未执行成功，已随本版删除，不留半截测试。

**自写子集的成本口径**（本文 §14 与 003 §8 的复杂度分级不动，T2-02 仍 L、T2-03 仍 XL 需二次拆分；本版只补判据）：文法取需求 FR-VF-01 / 02 / 03 与 §9.1.2 的闭集——模块声明与端口方向、`parameter`、`wire` / `reg` 及其声明初值、八种门级原语与子模块实例化、`assign`、位选与部分选、`always @(posedge clk)` 内的单条非阻塞赋值与同步复位 `if/else`，超出即拒收并给文件 / 行 / 列（FR-VF-07）。落码形态为词法表 + 递归下降，不引 parser generator（理由见证据二）；行列由 token 自带偏移算出，不靠事后从错误文本里找。规模上有一条反向约束：FR-VF-01 规定该子集**零新增 IR**，即文法每扩张一处，`core` 的 IR 与 `validate` 同批要跟着扩，所以自写解析器的边界与需求 §9.1.2 的样例集是一对一的，不存在「先写通用 Verilog 前端再裁剪」的省事路径。

**依赖树与代码现状**（本 spike 的净效果是不新增依赖）：`sverilogparse` 已从 `verilite-frontend` 的 dev-dependencies 移除，`Cargo.lock` 回到 **314 packages** 且不含 `sverilogparse` / `pest` / `stacker` 条目；`verilite-frontend` 的依赖仍是 `verilite-core` + `thiserror`，`src/lib.rs` 仍是占位实现——阶段 2 的解析器从这里开始写。本版零代码改动（spike 的加依赖与删依赖互相抵消，工作树回到 v0.23 的状态），四道门禁复跑无回归，数值见文末总结断言。

---

## 15. 开放设计点

| 编号 | 问题 | 当前倾向 | 决策期限 |
|---|---|---|---|
| D-01 | 波形库最终选型 | **已确认**：`egui_plot` 0.37 折线画阶梯线（§2.2、§7.7 波形视图）——阶梯不是图元类型，每次变化补「旧电平持续到此刻 + 垂直跳变」两点，折线直连即成；版本锁 0.37 的理由见 §14.1 版本绑定 | **已关闭**（阶段 1a 开工前，T1a-08 落码） |
| D-02 | `sverilogparse` 是否满足需求 | **已确认：不满足**——其模块 AST 无过程块落点，且依赖链在本机不可构建（§14.2 两条证据）；路线取原备选「自写最简子集解析」（§7.6），由 T2-02 起落码 | **已关闭**（阶段 2 开工前，T2-01 spike） |
| D-03 | 仿真线程模型 | P0 主线程；P1 工作线程 | 阶段 1a 结束前评估 B2 |
| D-04 | LOD 阈值 | 远 < 0.4，近 ≥ 1.2 | 阶段 1a 调优 |
| D-05 | 波形历史容量 | 默认 10000 每信号 | 阶段 1a 结束前评估 B5 |
| D-06 | 项目文件 JSON 是否压缩 | P0 不压缩；P2 评估 | 阶段 4 |
| D-07 | 行为级 Verilog 范围 | **已确认（v0.36 阶段 3 开工前评估）**：本期阶段 3 只交付结构化 Verilog 导出与 FR-CG-06 互逆；需求 FR-VF-06（行为级语法降级）与 FR-VF-08（厂商原语识别）继续作为 **P2 可选能力，不纳入本期 70 个任务或 M3 验收**。未来若立项，另走 OQ 明确语法 / 原语范围、降级目标与验收，不把本决定解释为本期已承诺交付 | **已关闭**（阶段 3 开工前；003 §9.1 不交付声明同步） |
| D-08 | 项目文件扩展名 `.verilite.json` | **已确认**：`.verilite.json`（§10.1） | **已关闭**（阶段 0 开工前） |
| D-09 | 非 primary Clock 的沿排产与对齐 | **已确认（v1.24 落码）**：见 §7.2「多时钟排产」——每个运行中 Clock 都排沿，起点在 `new` 为 tick 0、在 `rebuild` 为当前 tick，半周期 = `period_cycles` tick；同一 tick 按「主时钟在前、其余按实例路径」定序，主时钟上升沿提交排队 Input 并推进周期数，其余沿只驱动各自 net；运行时激励按路径原位更新计划并以代际作废已具象化的旧沿。`verilite-sim` 新增 5 条多时钟回归（独立非 primary 排产、双时钟对齐与周期、主时钟提交后非 primary 采样、停止清沿、rebuild / 运行时更新重排），原「非 primary 不排产」回归改写为「排产但不计周期数」；v1.26 另补 1 条运行时提升 primary 的同 tick 次序回归，调度键加入 `rank` 使主时钟上升沿不依赖入桶先后；v1.29 再防御非法多 primary（排序后仅第一条保留 primary 标记，其余按普通时钟排产、不改 `time.cycle`）；第二十轮公共 CI Run `47023096651` / `dae935e` 以 **783 passed**、第二十一轮 Run `47025127206` / `3b1076b` 以 **784 passed**、第二十二轮 Run `47032349909` / `7efddc8` 以 **785 passed** 全绿并归档 | **已关闭**（2026-12-03，v1.24；v1.26 补次序加固；历史结项材料仍按 DEC-08 保留 v0.1.0 已接受记录） |
| D-10 | `run_cycles` 超上限处置：返回值 / 错误变体 / 是否保留剩余计数 | **已确认**：整次请求拒绝 `StepError::RunCyclesLimitExceeded { requested, max }`，**不钳制**、不改 `pending_remaining`；跨帧续跑另有入口 `advance_run`，剩余步数经 `pending_cycles` 只读暴露（§6.6、§6.7、§9.4） | **已关闭**（T1a-06 开工前） |
| D-12 | 需求 §9.3.2「FR-VF-01 导入校验」列的三个导入拒收点，T2-07 实测只有保留名一条能从 `.v` 到达 | `SourceNodeNotRoot`（子图含 Clock）与 `PrimaryClockConflict`（双 primary）两条形状从 `.v` 到不了：子图里的 `always @(posedge clk)` 只建 `Dff`、`Clock` 源节点只落 root；`input clk, input clock` 的两个 Clock 源节点都在 root，而 primary 按需求 FR-VF-11 只给端口声明顺序的第一个——两种形状实测均为 **Ok + 0 诊断**。两条码在 `check_all` 里都活着，core 单测用手工构造的 `Project` 各测两条（`check_all` 与 `check_incremental` 各一），缺的是「哪个入口能给出那个形状」。**T2-11 与 T2-12 均未覆盖这两种 Error，故本版仍不缩小缺口**；触发入口待勘：或归编辑期 GUI 连接 / JSON 载入，或由作者另行指定。**不改需求那条验收行**——改它越过「功能需求零改动」的授权 | **仍开放**：原阶段 2 收尾期限已过，待作者指定入口或另行决策 |
| D-13 | 换工程（打开工程 / 导入 Verilog）时画布视口是否重置 | **已确认（本版 T2-09 落码）**：取原出路一——`show()` 的 id 追加一个随 `Canvas::reset_view()` 自增的工程代际 `epoch`，键由 `verilite-canvas-<graph>` 变 `verilite-canvas-<epoch>-<graph>`（§14.1 C-11 的 id 口径同版改口）；换工程后根图 id 仍是 0，但键里的代际变了，上一份工程的缩放不再被读回，新工程首帧由 snarl 重新 auto-fit。**出路二未取**（在 §7.7 画布段与 §13.1 写明「缩放跨工程保留」是有意的）：那份保住的取景与当前工程无关，而 T2-08 时代实测的代价照旧留档——布局把节点铺到 0..640 的图空间后，残留 `scale = 3.0` 的视口只挂载最左一列的 **2 / 4** 个节点，「不好看」当时已升级为「看不见」。**判据随结论翻转**：原钉现状的 `verilite-app/tests/verilog_import.rs::a_replaced_project_keeps_the_previous_zoom` 改名 `a_replaced_project_gets_a_fresh_viewport`，断言换成「换工程后不得读回上一份工程的缩放、新工程首帧缩放小于残留值、铺开的图空间整张进索引」——钉的是结论而不是现状。**代价如实登记**：本条关掉的同时把 C-11 推论 ① 的「每张图保住自己的视口」限定在同一份工程之内，而这恰是 T2-09「返回后父图视口恢复」需要的边界 | **已关闭**（阶段 2 的 T2-09 落码，早于原期限「阶段 2 收尾（T2-12）前」） |
| D-11 | rebuild 时 Input 的「待生效值」如何保留 | **已确认**：排队值是 `StimulusConfig` 的派生态，rebuild 按**新网表激励**重新排队，不携带旧内核队列（携带会盖掉用户刚写入的目标值）；需求 §4.6.2 该句按此解释，文字零改动（§5.7、§6.3） | **已关闭**（阶段 1a T1a-10） |

> **开工前门**：「决策期限」为**阶段 N 开工前**的条目（D-01 / D-02 / D-07 / D-08 / D-10）是**开工前置**，须在对应阶段第一个任务动工前有结论。**D-08 已关闭**（§10.1 已定 `.verilite.json`），故**阶段 0 无未决的开工前设计点**；**D-10 已关闭**（§6.6 已定 `run_cycles` 超上限处置），故 T1a-06 无未决开工前设计点；**D-01 已关闭**（`egui_plot` 0.37 阶梯线已随 T1a-08 落码，见 §7.7 波形视图；需求 §10 OQ-02 本就标注非阻塞），故**阶段 1a 无未决的开工前设计点**；**D-02 已关闭**（T2-01 spike 结论见 §14.2，路线已落 §7.6），故**阶段 2 无未决的开工前设计点**；**D-07 已关闭**（本期只做结构化导出，FR-VF-06 / FR-VF-08 继续 P2 可选，不纳入本期任务与 M3），故**阶段 3 无未决的开工前设计点**。本表此前无人承接开工前门，v0.16 补本注明确口径；本版按同一口径登记 D-02 的关闭。

---

## 16. FR → 设计落点追溯

### 16.1 追溯表

> 来源：需求 §4 全 71 条现役 FR（FR-VF-04 已退役，不计入表体）。设计落点列引用本文档 § 或接口名。未落地的写「未落地 + 阶段」。
> **表义（T2-12 收口）**：本表是**设计落点与计划阶段覆盖表，不是实时进度表**。「已落地（阶段 2 / 3）」按设计基线登记计划落点与阶段，具体实现和验收进度以 `docs/003_tasks.md` 的交付标记、§14 里程碑与 `docs/CHANGELOG.md` 的实测门禁为准；不得把某一行状态直接当作当前代码已完成。覆盖统计按本表实际状态维护；T4-04 交付后为 **69 / 2**。

| FR ID | 优先级/阶段 | 设计落点 | 覆盖状态 |
|---|---|---|---|
| FR-CG-01 | P0 / 0 | §4.2、§4.3、§4.4、§4.5、§4.8 | 已落地 |
| FR-CG-02 | P0 / 0 | §6.2.1 `GraphEditor`；§7.1 | 已落地 |
| FR-CG-03 | P0 / 0 | §6.2.1 `connect`；§6.2.2 位宽校验 | 已落地 |
| FR-CG-04 | P0 / 0 | §4.8 `LayoutData` | 已落地 |
| FR-CG-05 | P0 / 0 | 需求 §7.8 `SubmoduleRef`；§4.2 `CircuitGraph` | 已落地 |
| FR-CG-06 | P1 / 3 | §6.5 `emit`；§7.4；§12.3 fixture | 已落地（阶段 3 库 API；桌面当前图导出入口已补齐） |
| FR-CG-07 | P0 / 0 | §6.2.1 undo/redo；§7.1 严格等价 | 已落地 |
| FR-CG-08 | P0 / 2 | §6.4 `import` → 自动布局 | 已落地（阶段 2） |
| FR-CG-09 | P0 / 0 | 需求 §7.8 `SubmoduleRef`；§4.4；§6.2.2 接口映射校验 | 已落地 |
| FR-CG-10 | P0 / 0 | 需求 §7.5.2 矩阵；§7.4 端口名 | 已落地 |
| FR-CG-11 | P0 / 0 | §4.2 ID 类型；§6.2.2 校验 | 已落地 |
| FR-CG-12 | P0 / 0 | §4.4 `Boundary`；§6.2.2 root 边界校验；§7.4 | 已落地 |
| FR-CG-13 | P0 / 0 | §6.2.1 `delete_subgraph`；§6.2.2 `SubgraphReferenced` | 已落地 |
| FR-CG-14 | P0 / 0 | §4.2 `CircuitGraph.name`；§6.2.1 `create_subgraph` | 已落地 |
| FR-CG-15 | P0 / 0 | §6.2.1 `add_node` 校验；§6.2.2 | 已落地 |
| FR-CG-16 | P0 / 0 | §6.2.1 `rename_node`；§7.1 `RenameNode` | 已落地 |
| FR-SIM-01 | P0 / 1a | §4.1 `Logic4`/`LogicVec`；§12.1 单测 | 已落地 |
| FR-SIM-02 | P0 / 1a | §7.2 delta cycle；§6.3 `delta_limit` | 已落地 |
| FR-SIM-03 | P0 / 1a | §6.3 `Simulator`；§7.2 原语求值 | 已落地 |
| FR-SIM-04 | P2 / 4 | §7.10 BRAM/DSP 行为契约；§13.6 | 已落地（阶段 4） |
| FR-SIM-05 | P0 / 1a | §6.3 接口；§6.6 `SimHandle`（`run_cycles` 在 app 层；`run_reset_sequence` 待需求侧登记） | 已落地 |
| FR-SIM-06 | P0 / 1a | §6.3 `WaveSlice`；§7.2 波形历史 | 已落地 |
| FR-SIM-07 | P0 / 1a | §4.4 `Dff`；§7.2 DFF 求值 | 已落地 |
| FR-SIM-08 | P0 / 1a | §7.5 多驱动求值 | 已落地 |
| FR-SIM-09 | P0 / 1a | §7.5 Z 语义；§4.6 未连接 | 已落地 |
| FR-SIM-10 | P0 / 1a | §6.3 `TimeCursor`；§4.7 `SimEvent` | 已落地 |
| FR-SIM-11 | P0 / 1a | §5.7 rebuild；§6.6 `EditorHandle::apply` | 已落地 |
| FR-SIM-12 | P0 / 1a | §6.2.3 `lower_to_flat` + `clock_boundary_warnings` | 已落地 |
| FR-SIM-13 | P1 / 2 | §7.5 编辑期多驱动 Warning；§9.2；§6.6 `EditorHandle::take_diagnostics` | 已落地（阶段 2） |
| FR-SIM-14 | P1 / 1b | §13.3 P1 运算节点 | 已落地（阶段 1b） |
| FR-SIM-15 | P0 / 1a | §4.5 `RemovedInstanceKey`；§7.8 | 已落地 |
| FR-VF-01 | P0 / 2 | §6.4 `import`；§5.2 | 已落地（阶段 2） |
| FR-VF-02 | P0 / 2 | §6.4；§7.6 DFF 归一化；需求 §4.6.10 | 已落地（阶段 2） |
| FR-VF-03 | P0 / 2 | §7.6 层次保留 | 已落地（阶段 2） |
| FR-VF-05 | P1 / 2 | §7.6 源码定位（阶段 2 P1） | 已落地（阶段 2） |
| FR-VF-06 | P2 / 3 | §7.6 行为级（阶段 3 P2） | 未落地（阶段 3） |
| FR-VF-07 | P0 / 2 | §6.4 `ImportError::Parse`；§7.6 | 已落地（阶段 2） |
| FR-VF-08 | P2 / 3 | 阶段 3 评估 | 未落地（阶段 3） |
| FR-VF-09 | P0 / 2 | §7.6 声明初值 | 已落地（阶段 2） |
| FR-VF-10 | P0 / 2 | §7.6 Resize 插入 | 已落地（阶段 2） |
| FR-VF-11 | P0 / 2 | §7.6 端口识别与推断（阶段 2） | 已落地（阶段 2） |
| FR-GUI-01 | P0 / 0 | §7.7 节点渲染 | 已落地 |
| FR-GUI-02 | P0 / 0 | §7.7 调色板 | 已落地 |
| FR-GUI-03 | P0 / 0 | §7.7 连线交互 | 已落地 |
| FR-GUI-04 | P0 / 0 | §6.2.1 `set_params`；§7.7 属性面板；§9.2 诊断分派 | 已落地 |
| FR-GUI-05 | P0 / 0 | §7.7 坐标系统 | 已落地 |
| FR-GUI-06 | P0 / 0 | §7.7 视口裁剪；§11.2 阶段 0 自测 | 已落地 |
| FR-GUI-07 | P1 / 1a | §7.7 LOD 三档 | 已落地（阶段 1a） |
| FR-GUI-08 | P0 / 1a | §7.7 仿真回显 | 已落地（阶段 1a） |
| FR-GUI-09 | P0 / 1a | §7.7 控制栏；§6.6 `run_cycles`；§7.7 帧预算 | 已落地（阶段 1a） |
| FR-GUI-10 | P0 / 1a | §7.7 激励面板 | 已落地（阶段 1a） |
| FR-GUI-11 | P0 / 1a | §7.7 波形视图 | 已落地（阶段 1a） |
| FR-GUI-12 | P1 / 2 | §7.7 层次导航（阶段 2） | 已落地（阶段 2） |
| FR-GUI-13 | P1 / 2 | §7.7 聚焦与定位（阶段 2） | 已落地（阶段 2） |
| FR-GUI-14 | P2 / 4 | §7.11 小地图；§13.6 | 已落地（阶段 4，T4-02） |
| FR-GUI-15 | P1 / 1a | §7.7 节点内联查看 | 已落地（阶段 1a） |
| FR-GUI-16 | P0 / 1a | §7.7 诊断面板；§9.3 | 已落地（阶段 1a） |
| FR-GUI-17 | P0 / 0 | §7.7 撤销/重做快捷键 | 已落地 |
| FR-GUI-18 | P1 / 2 | §13.4 封装子模块 | 已落地（阶段 2） |
| FR-GUI-19 | P2 / 4 | §7.12 激励向量序列；§13.6 | 已落地（阶段 4，T4-03） |
| FR-GUI-20 | P0 / 0 | §6.2.1 `create_subgraph`；§7.7 | 已落地 |
| FR-GUI-21 | P1 / 1b | §13.3 P1 运算渲染 | 已落地（阶段 1b） |
| FR-GUI-22 | P0 / 0 | §7.7 StimulusConfig 面板 | 已落地 |
| FR-GUI-23 | P0 / 0 | §7.7 子图管理面板 | 已落地 |
| FR-GUI-24 | P0 / 1a | §7.8 已删除实例键面板；§9.3 孤键诊断可见 | 已落地（阶段 1a） |
| FR-PRJ-01 | P0 / 0 | §6.2.4 `Project::to_json` / `from_json`（返回 `LoadedProject`）；§10.1.1；§5.6 | 已落地 |
| FR-PRJ-02 | P0 / 2 | §6.4 `import`；§7.6 | 已落地（阶段 2） |
| FR-PRJ-03 | P1 / 3 | §6.5 `emit` | 已落地（阶段 3 库 API；桌面当前图导出入口已补齐） |
| FR-PRJ-04 | P1 / 3 | §10.2 版本迁移 | 已落地（阶段 3） |
| FR-PRJ-05 | P2 / 4 | §10.3 波形导出 | 已落地（阶段 4，T4-04） |
| FR-TEST-01 | P0 / 0 | §1.3 断言口径；§6.1 CLI；§12.5 CI；§13.1 交付（**23 条 / 三份文档**）；`tools/check_doc.py` | 已落地 |

**覆盖统计（设计 / 计划口径，非实时进度）**：表内 71 条现役 FR——已落地 **69**、未落地 **2**（FR-VF-06、FR-VF-08）；FR-VF-04 已退役，不计入表体。未落地项均为 P2 阶段 3 或行为级语法。

### 16.2 版本绑定

| 项 | 值 |
|---|---|
| 本文档版本 | v1.26 |
| **绑定需求版本**（头部独立行） | v0.5.13 |
| 绑定校验 | 需求侧断言 **A11**：本文档头部「绑定需求版本」== 需求文档头「版本」。**A11 尚未在需求 §9.5 定义；待定义后启用。** |
| 引用校验 | 需求侧断言 **A12**：本文档引用的每个 FR ID 与 `需求 §x.y` 必须在需求文档中存在。**A12 尚未在需求 §9.5 定义；待定义后启用。** |
| 错误映射校验 | 需求侧断言 **A13**：§6.7 表必须覆盖所有错误枚举的全部变体。**A13 尚未在需求 §9.5 定义；待定义后启用。** |

**引入条件**：A11/A12/A13 必须先在需求 §9.5 + FR-TEST-01 验收列 + CHANGELOG 附录定义，再在本文档引用；在此之前三者**不进入 CI**，本文档只按上表口径描述。

### 16.3 OQ → 设计落点

> 本表穷尽全文引用的 OQ（当前 26 个）。选型类 OQ 的选型依据另见 §2.1 / §2.2。

| OQ | 设计落点 |
|---|---|
| OQ-01 | §2.1、§10.1 |
| OQ-02 | §2.2、§7.7 波形视图 |
| OQ-05 | §2.2、§7.7 |
| OQ-15 | §6.2.1 `remove_node` |
| OQ-17 | §4.4、§4.5、§6.2.3、§7.2 |
| OQ-29 | §4.5、§6.2.3、§7.8 |
| OQ-33 | §4.6、§6.2.3 |
| OQ-34 | §6.2.3 |
| OQ-35 | §4.4 |
| OQ-42 | §4.4、§6.2.2 |
| OQ-44 | §4.5、§7.8 |
| OQ-50 | §4.5、§7.8、§9.3 |
| OQ-51 | §7.8 |
| OQ-52 | §5.2、§7.6 |
| OQ-54 | §7.4 |
| OQ-58 | §5.6、§6.2.2、§6.2.4、§6.4 |
| OQ-59 | §5.4、§6.2.3、§7.2 |
| OQ-61 | §5.2、§7.6 |
| OQ-67 | §7.4 |
| OQ-70 | §6.5、§7.4、§7.6 |
| OQ-72 | §3.4、§7.4 |
| OQ-75 | §7.4 |
| OQ-82 | §4.4、§6.2.2 |
| OQ-83 | §6.5、§7.4 |
| OQ-96 | §1.3、§6.1、§12.5、§13.1 |
| OQ-97 | §12.5、§13.6 |

---

**一句话总结**：设计文档 v1.56 是 **v0.1.0 发布归档与正式结项（BG-04 关闭）、DEC-09 自动验收收口、B1 物理读数复位修正与 `cc273b7` 候选包重生、桌面端当前图 Verilog 导出、属性草稿原子提交、BRAM / DSP GUI 生命周期、VCD / golden 校验、工程视图与诊断状态隔离、二十四轮 CI、二十五轮 CI、二十六轮 CI、二十七轮 CI、二十八轮 CI、二十九轮 CI、三十轮 CI、三十一轮 CI、三十二轮 CI、多 primary 时钟防御、复位释放次序、运行时复位极性、仅切复位极性守护、向量写入优先级双条件、调度键 rank 表补齐、复位初值写入次序、`step_delta` 收敛语义、复位网络默认极性边界、初始化诊断次序、初始化结构自检次序、rebuild 未交付诊断重报、参考机窗口可见性证据与验收候选包收口、closeout 当前态声明校正、第四十九轮 CI 归档与当前态声明同步版、第五十轮 CI 归档与当前态声明同步版、第五十一轮 CI 归档与当前态声明同步版**，与需求 v0.5.13 配套，**001 零改动**。顶栏通过 `bridge::export_verilog_file` 调用已有 `verilite-emit`，按当前图导出；空路径、`EmitError` 与 IO 失败均按 §6.7 出诊断，不修改工程或仿真状态。属性面板一次「应用」仍由 `GraphEditor::update_node` 生成单个 `UpdateNode` 命令，失败整条回滚；成功打开工程或导入 Verilog 时仍统一清理旧工程视图与诊断，失败路径原样保留。桌面导出新增 **3** 条真实 egui 回归与 **2** 条 bridge 回归，Rust 全仓 **54 个测试二进制 / 46 个非空套件 / 本机 799 passed / 0 failed / 0 ignored，第二十轮公共 CI 归档为 783 passed，第二十一轮归档为 784 passed，第二十二轮归档为 785 passed，第二十三轮归档为 787 passed，第二十四轮归档为 790 passed，第二十五轮归档为 791 passed，第二十六轮归档为 792 passed，第二十七轮归档为 793 passed，第二十八轮归档为 794 passed、第二十九轮归档为 795 passed、第三十轮归档为 796 passed、第三十一轮归档为 797 passed、第三十二轮归档为 798 passed、第四十八轮至第五十一轮为 799 passed**；v1.26 以调度 `rank` 加固运行时提升主时钟的同 tick 次序，v1.27 修正运行时重启高电平时钟的相位并立即拉低 net，v1.31 把复位释放排到同 tick 的时钟沿之后，v1.33 让复位判定跟随运行时 `active_low` 并新增 3 条回归，v1.35 明确仅切极性不构成复位事件并补 1 条守护回归，v1.39 让复位序列步骤 1 的 DFF 初值写入按节点 ID 升序，v1.43 明确无 Reset 源直接驱动的复位网络按高有效并补 1 条守护回归，v1.45 让初始化未交付诊断按节点 ID 升序，v1.47 让初始化结构自检的重复驱动信号按信号 ID 升序，v1.49 让 rebuild 后的未交付诊断重新可见，v1.51 让向量写入优先级同时要求顺序号，fmt、严格 Clippy 与 build 通过。本机 Icarus Verilog 14.0 七例文本 golden **7/7 PASS**、T4-05 VCD 三源对照 **PASS**；Python 回归 **205/205**（golden **15** / 波形 **58** / 文档 **20** / 合规 **11** / CI 证据 **25** / 参考机 **11** / 参考机证据 **12** / 发布证据 **13** / Windows 启动 **12** / 文档证据 **25** / 行尾属性 **3**），golden / 波形双检查器 **73** 条。第二十轮公共 CI Run `47023096651` / `dae935e` 五作业全绿，第二十三轮 Run `47036619340` / `e597323` 五作业全绿，第二十四轮 Run `47039512272` / `3a65609` 五作业全绿，第二十五轮 Run `47044098117` / `95d5480` 五作业全绿，第二十六轮 Run `47048697134` / `fab474e` 五作业全绿，第二十七轮 Run `47054987995` / `0777325` 五作业全绿，第二十八轮 Run `47058868719` / `0637e86` 五作业全绿，第二十九轮 Run `47061407188` / `05109f6` 五作业全绿，第三十轮 Run `47064267805` / `ff5bbd1` 五作业全绿，第三十一轮 Run `47067606553` / `18b365f` 五作业全绿，第三十二轮 Run `47077110007` / `278385d` 五作业全绿，五十一场成功运行证据与 154 项 SHA-256 已归档（2026-12-04 补归档 15 场，2026-12-09 再归档 1 场，2026-12-11 再归档 2 场，2026-12-14 再归档 1 场，最新 Run `49189631562` / `f94b46d`），Ubuntu `golden` 自测 Python 205/205；DEC-06 参考机在干净 `5ac3f81` 基线的 B1—B5 自动代理全部达标，B4 ShellExecute 到 Win32 主窗口可见补测 5 次最坏 **308.090ms**，但证据明确不含人工双击、录屏或签收（DEC-09 起该差异不构成缺口）。§7.2 的信号事件落地重解析契约与 §7.10 / §12.2 / §12.3 / §12.5 / §13.6 的对照及失败路径继续有效；新增内嵌 Noto Sans SC（OFL-1.1）中文字体回退与字形覆盖回归，物理窗口抓图确认中文标签正常，发布 EXE 现 SHA-256 `086d12a6…`（含 `F9` 帧计复位）；§16.1 设计覆盖统计仍为 **69 / 2**。v1.17 为 B1 物理读数新增 `F9` 帧计复位（`peak` / `掉帧` 从零累计），物理相位以 `peak` ≤16ms 判定并取代 60fps 录屏相邻帧差。**T4-05 / M4 已按 DEC-09 的参考机自动判据关闭**：B1—B5 五项在 `evidence/reference/cc273b7/acceptance/` 全部达标（B1 peak 4.994ms、B2 822.260ms、B3 105.840ms、B4 379.961ms、B5 302.13MiB，掉帧 0），人工签收按 PO 决定取消；B1 的 GPU 呈现帧时延与 B4 的物理双击手势登记为 CO-06 / CO-07 已接受限制，发布归档已于 2026-12-01 按 PO 授权完成（Tag `v0.1.0` 与程序 / 源码包）。FR-VF-06 / FR-VF-08 仍为 P2 可选；D-09 原按 DEC-08 接受为 v0.1.0 已登记限制，现已实现并关闭（历史接受记录保留）；D-12、TX-04 OQ ③ 与 001 侧伴随缺口 1—5 仍按 DEC-08 接受。文末总结段存在；末尾换行符 True。
