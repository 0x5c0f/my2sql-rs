# Architecture & Quality Audit Report

<!-- AUDIT-META
language: zh-CN
sections: summary, gate-parity, adversarial, issues, risk-plan, passed, skipped, observations
gates: G1=pass G2=pass G3=pass G4=warn G5=warn
-->

> **本报告应作为「观察记录」而非「整改指令」阅读。** 每一条发现都记录了观察到的
> 事实、它所对照的规则，以及一个严重度判断。严重度是审计员对照 `ai-dev-discipline v1`
> 作出的评估——项目所有者可以不同意它，也可以把某条发现视为有意接受的权衡。
> 本报告不会改动仓库中的任何内容。

| 字段 | 值 |
|---|---|
| **项目** | my2sql-rs（目录 `my2sql-rs`） |
| **审计日期** | 2026-12-20 |
| **审计员** | ai-dev-audit |
| **标准** | ai-dev-discipline v1 |
| **Rust Edition** | 2024 |
| **模式** | Multi-Crate Workspace（实际 1 个成员，`[workspace]` 仅用于排除 `fuzz/`） |
| **已运行工具** | `quality-scan.sh`、`security-scan.sh`、`dep-check.sh`（因无 `crates/` 报错，按单成员处理）、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test --no-fail-fast`；`cargo audit` 未安装（S5 跳过） |
| **被审计版本** | 分支 `fix/live-audit-p0`，HEAD `59767c4`（相对 `main` `651211c`：20 文件 +525/−155），工作区干净 |

---

## Executive Summary

**总体健康度：** 🟢 健康（无 Critical / High）

| 类别 | 状态 | 问题数 |
|---|---|---|
| MIGRATE. 架构模式 | N/A（`[workspace]` 存在，§MIGRATE 不适用） | 0 |
| A. Workspace 结构 | 🟢 | 0 |
| B. 依赖方向 | 🟢（单成员，无跨 crate 角色映射） | 0 |
| S. 安全 | 🟡（S5 跳过；S3 降级 Low） | 1 |
| G. CI 门禁一致性 | 🟡（G4 工具链漂移、G5 构建未验证） | 2 |
| C. 代码质量 | 🟡（C1/C2 Medium、C5/C9 Low） | 4 |
| D. 模块组织 | N/A（无 role crate） | 0 |
| E. 前端（SvelteKit） | N/A（无前端） | 0 |

**问题计数**

| 严重度 | 数量 |
|---|---|
| 🔴 Critical | 0 |
| 🟠 High | 0 |
| 🟡 Medium | 4 |
| 🔵 Low | 3 |
| **合计** | **7** |

**一句话结论：** 本轮对修复分支 `fix/live-audit-p0` 复验：确定性门禁 **G1/G2/G3 全绿**
（`fmt` 退出 0、`clippy -D warnings` 0 警告、368 passed / 0 failed / 15 ignored，较上轮 364 +4 个
新增用例）；无 Critical、无 High。4 条 Medium 为既有 C1/C2/G5 复报 + 新增 G4（本机 rustc 1.98
与 CI 钉定 1.96 漂移，且仓库无 `rust-toolchain.toml`）；3 条 Low 为 C5/C9/S3。

**两项未验证（必须声明）：**
1. **S5** —— `cargo-audit` 未安装，依赖 CVE 未扫描；
2. **G4/G5** —— CI 钉定的 1.96 工具链及 3 条构建命令（musl release、fuzz check、release 矩阵）未在本地执行。

---

## CI Gate Parity

**门禁结果：** G1–G3 通过；G4/G5 为 warn
**工具链：** 本地 `rustc 1.98.0 (88d9e12ae 2026-08-18)` vs CI 钉定 `1.96.0`（`.github/workflows/ci.yml`）

| ID | 门禁 | 实际运行命令 | 结果 | 发现数 |
|---|---|---|---|---|
| G1 | 格式化 | `cargo fmt --check` | ✅ pass | 0 |
| G2 | Lint（`-D warnings`） | `cargo clippy --all-targets -- -D warnings` | ✅ pass（0 警告） | 0 |
| G3 | 测试 | `cargo test --no-fail-fast` | ✅ pass（324 单元 + 44 集成 = **368 passed / 0 failed / 15 ignored**） | 0 |
| G4 | 工具链一致性 | `rustc -V` vs CI 钉定版本 | ⚠️ warn（1.98.0 ≠ 1.96.0；无 `rust-toolchain.toml`） | 1 |
| G5 | 门禁覆盖 | CI/release 中 3 条构建命令 | ⚠️ warn（未本地执行） | 1 |

### CI 发现但本次未在本地运行的命令

- `cargo build --release --target x86_64-unknown-linux-musl` —— musl 静态构建未本地验证
- `cargo check --manifest-path fuzz/Cargo.toml` —— fuzz workspace 未本地验证
- `cargo build --release --target ${{ matrix.target }}` —— release 双目标矩阵构建未本地验证

---

## Adversarial Audit Pass

**已审阅输入：** 原始扫描 JSONL（`quality.jsonl` 352 条：C1 180 / C2 162 / S3 9 / C5 1；`security.jsonl` 3 条）、
本报告草稿、`git diff --stat main..HEAD`（20 文件 +525/−155）、适用检查清单章节（§A/§B/§S/§G/§C）。
**结果：** 未发现改变健康度的缺口；新增 G4、补入 3 条 Observation（1GiB 分配面 / README 口径 / 早退测试）。

### 新增或重分类的发现

| ID | 动作 | 严重度 | 位置 | 证据 |
|---|---|---|---|---|
| C1 | 维持 Medium | Medium | `src/flashback/reverse.rs:96,105,118` | `src/` 命中 20 处：3 处为工作线程 `lock().unwrap()`（`h.join()` 收集 `is_err()`，锁临界区无 panic 路径，下调依据同前两轮）；其余 17 处为长度守卫下 `try_into().unwrap()`、`push` 后 `find().unwrap()`、`output_dir.clone().unwrap()`（同函数 `:151-155` 有 `is_none` 守卫） |
| C2 | 维持 Medium | Medium | `src/pipeline/mod.rs:685,688,692`、`src/repl/assembly.rs:613`、`src/output.rs:302` | 5 处运行期 `expect` 均为同函数可自证不变量（`!is_empty` 前后配对、`ckpt_out.is_some()` 前置、match 非重连臂已 break、`entry` 后取 map）；另 `src/config.rs:299,302,316` 属启动/配置期（gotcha 明确可接受），`src/output.rs:43` 为 u32 秒恒有效 |
| S3 | 维持 Low | Low | `tests/e2e_drop_recovery.rs:274`、`src/pipeline/mod.rs:1473` | 9 处 `format!` 全在测试代码（`#[cfg(test)]` 内或 `tests/`）；生产不拼 SQL 查询（产品本身产出 SQL，值转义属业务正确性） |
| C9 | 维持 Low | Low | `src/main.rs:28,32,36,43,53,60`、`src/config.rs:332`、`src/pipeline/mod.rs:270,749` | 9 处 `println!/eprintln!`：CLI 产品输出契约（stdout 仅 SQL / dry-run JSON，诊断走 stderr），非调试残留；另 `benches/`、`fuzz/` 4 处非生产 |
| C5 | 维持 Low（行数增长） | Low | `src/main.rs` | 64 行（上轮 46；增量来自退出码 3 策略、stderr 摘要与注释），仍为纯装配（`Config::from_args` → 分派 → 退出码映射），无业务逻辑 |
| G4 | **新增** | Medium | `.github/workflows/ci.yml` / 根目录 | 本机 `rustc 1.98.0` vs CI 钉定 `1.96.0`；仓库无 `rust-toolchain.toml`；本轮新增代码在 1.98 下 fmt/clippy/test 全绿，但未在 CI 钉定工具链复验 |
| G5 | 维持 Medium | Medium | `.github/workflows/ci.yml`、`release.yml` | 3 条构建命令未本地执行（连续多轮未验证） |
| B/dep-check | FALSE POSITIVE | — | — | `dep-check.sh` 报 "No crates/ directory found"：项目是单成员 workspace（`members=["."]`），无跨 crate 依赖矩阵，不属于 §B 阻断 |
| OBS-1 | Added（Observation） | Medium | `src/binlog/file_reader.rs:278-279` | `MAX_EVENT_SIZE` 由 4MiB 提到 1GiB 后，谎报/损坏头部可先 `vec![0u8; ~1GiB]` 再 EOF（`fill` 失败）；无越界，但存在单文件可用性放大。建议在分配前按文件剩余字节/分块读取校验 |
| OBS-2 | Added（Observation） | Low | `README.md:153` | 特性表仍写「949 单元测试 + E2E 测试通过」；本次只更新了「测试结果」块到 368（文档口径不一致） |
| OBS-3 | Added（Observation） | Low | `tests/e2e_drop_recovery.rs:397-409` | `test_dryrun_summary_format` 硬编码 `/home/cxd/...`，文件不存在即 `return`（恒绿）；`--dry-run` 现已真实实现，该用例仍不计入有效覆盖 |

### Pass 覆盖

- G1：`cargo fmt --check` 退出 0
- G2：`cargo clippy --all-targets -- -D warnings` 退出 0
- G3：`cargo test --no-fail-fast` 退出 0（368 passed / 0 failed / 15 ignored）
- G4：`rustc -V` = 1.98.0 vs CI 1.96.0 → 不一致（warn）
- G5：逐条列出 CI/release 中未本地执行的 3 条构建命令
- S1：`grep -rn "unsafe" src/` 零命中
- S2：保守密钥模式（password/secret/token/key 字面量）`src/` 零命中
- S3：9 处逐处核对插值来源（全部测试本地常量）
- S6/S7：security-scan 报 clippy clean、cargo check 无错误（对应 G2/G3 复核）
- C1/C2：对 `src/` 31 条原始命中逐条回读（20 C1 + 9 C2 + 1 S3(测试) + 1 C5）
- C5：回读 `src/main.rs` 全文 64 行
- C7：`Cargo.toml` 无 `anyhow`（使用 `thiserror`/CLI 校验）
- C10：`src/` 无 TODO/FIXME/HACK（唯一 `XXXX` 在 `#[cfg(test)]` 内）
- A1/A2：`[workspace] members = ["."] exclude = ["fuzz"]` 存在
- B1：不适用（无 `crates/`），人工确认无跨 crate 依赖

### 假设

- 审计对象为分支 `fix/live-audit-p0` HEAD `59767c4`，未合并 `main`；工作区干净。
- G2/G3 结果由本地 1.98.0 产出；CI 钉定 1.96.0 的构建结果待推送后确认（见 G4）。
- `quality-scan.sh` 352 条命中中 182 条因 Windows 路径反斜杠产生非严格 JSON，已按正则重解析并核实计数（不影响分类）。
- `src/` 之外的 321 条 C1/C2 命中（`tests/`、`benches/`、`examples/`、`fuzz/`）按 gotcha（测试代码可 `unwrap/expect`）与 fuzz 为独立非生产 workspace 的既有口径不计为发现。

---

## Issues

### 🟡 Medium

#### C1: 生产代码中的 `unwrap()`（工作线程锁路径 + 17 处守卫转换）

- **Location:** `src/flashback/reverse.rs:96,105,118`（风险集中点）；其余 17 处见上表
- **Rule:** `C1` —— 生产代码不应有测试外 `unwrap()`
- **Finding:** 三处 `Mutex::lock().unwrap()` 位于 `std::thread::spawn` 工作线程内（`q.lock().unwrap().pop_front()`、`*e.lock().unwrap() = Some(ioe)`、主线程 `err.lock().unwrap().take()`）。`reverse.rs:110-116` 显式 `h.join()` 收集 `is_err()`，线程 panic 会转为 `Err` 上抛而非静默死亡；锁临界区仅队列弹出/赋值，无 panic 路径。
- **Why it matters:** 当前无真实触发路径；风险是「锁从不跨 panic 路径持有」不变量未文档化，未来改动破坏不变量时以 panic 暴露。
- **Recommended response:** 改用 `lock().map_err(...)` 或沿用 `src/repl/assembly.rs:595` 的 `unwrap_or_else(|p| p.into_inner())`，或注释固化不变量。
- **Effort:** S（1 文件 3 处）

#### C2: 运行期 `expect()`（内部不变量断言）

- **Location:** `src/pipeline/mod.rs:685,688,692`、`src/repl/assembly.rs:613`、`src/output.rs:302`
- **Rule:** `C2` —— `expect()` 仅用于启动/配置期 fail-fast
- **Finding:** 均为同函数内可自证不变量（`!is_empty()`→`front()`、`ckpt_out.is_some()` 前置、match 非重连臂已 `break`、`entry` 插入后取 map）。`src/config.rs:299,302,316` 为配置解析期（可接受），`src/output.rs:43` 恒有效。
- **Recommended response:** 改为显式错误分支，或保留并在注释固化不变量。
- **Effort:** S–M（5 处）

#### G4: 工具链漂移（本地 1.98 vs CI 钉定 1.96）

- **Location:** `.github/workflows/ci.yml`（`dtolnay/rust-toolchain@1.96.0`）；根目录无 `rust-toolchain.toml`
- **Rule:** `G4` —— 本地门禁工具链须与 CI 钉定一致
- **Finding:** 本轮所有门禁在 `rustc 1.98.0` 下通过（含修复旧 1.98 新 lint 2 处）；CI 钉定 `1.96.0`，未在本机复验 1.96 行为。
- **Recommended response:** 增加 `rust-toolchain.toml` 钉 1.96.0，或升级 CI 到 1.98.0；推送后确认 CI 全绿。
- **Effort:** XS

#### G5: 3 条 CI 构建命令未本地验证

- **Location:** `.github/workflows/ci.yml:32-36`、`release.yml:29-31`
- **Finding:** musl release 构建、fuzz workspace `cargo check`、release 双目标矩阵构建均未在本地执行。
- **Recommended response:** 在具备 musl-tools 的环境补跑，或推送后查看 CI 结果。
- **Effort:** XS（环境就绪后）

---

### 🔵 Low

#### C5: `main.rs` 64 行（超 30 行启发式）

- **Location:** `src/main.rs`
- **Finding:** 64 行，含注释；代码为 `Config::from_args` + tracing 初始化 + 四路分派 + 退出码 3 映射，无业务逻辑。行数较上轮 46 增长，来自退出码策略。
- **Recommended response:** 可选；可将摘要/退出码映射抽到 `pipeline` 的 `run_and_report()`，或维持现状（gotcha：纯装配 `main.rs` 可接受）。
- **Effort:** XS

#### C9: `println!`/`eprintln!`（CLI 输出契约）

- **Location:** `src/main.rs:28,32,36,43,53,60`、`src/config.rs:332`、`src/pipeline/mod.rs:270,749`（加 benches/fuzz 4 处）
- **Finding:** 非调试残留：stdout 仅输出 SQL 或 dry-run JSON，诊断/摘要走 stderr 是产品契约。
- **Recommended response:** 维持现状。
- **Effort:** —

#### S3: 测试代码中的 `format!()` SQL

- **Location:** `tests/e2e_drop_recovery.rs:274`、`src/pipeline/mod.rs:1473`（`#[cfg(test)]` 内）及其它 7 处 `tests/repl.rs`
- **Finding:** 全为测试本地常量插值；生产消费 binlog 走 `mysql` crate 参数化连接；本工具的产品本身就是生成 SQL 文本，不在清单所防的「拼接用户输入查询自身 DB」风险面。
- **Recommended response:** 维持现状。
- **Effort:** —

---

## Risk Priority Plan

**仅咨询性质**——由所有者决定是否行动及顺序。

| 优先级 | ID | 标题 | 建议响应 | 备注 |
|---|---|---|---|---|
| 1 | C1 | 工作线程锁 `unwrap()` | `map_err`/`into_inner` 或注释固化 | Medium，3 处生产路径 |
| 2 | C2 | 运行期 `expect()` | 显式错误分支或注释固化 | Medium，5 处不变量 |
| 3 | G4 | 工具链漂移 | `rust-toolchain.toml` 钉 1.96 或 CI 升 1.98 | Medium，推送后确认 |
| 4 | OBS-1 | 1GiB 预分配面 | 分配前按文件剩余长度/分块校验 | Medium Observation，建议跟踪 |
| 5 | G5 | 3 条构建命令未验证 | 补跑或看 CI | Medium |
| 6 | C5 | `main.rs` 64 行 | 可选抽 `run_and_report` | Low |
| 7 | C9 / S3 / OBS-2 / OBS-3 | CLI 输出契约 / 测试 SQL / 文档口径 / 早退测试 | 维持或随手修 | Low |

**建议分诊：**
- 立即所有者评审：无（无 Critical/High）
- 计划性修复：C1、C2、G4、OBS-1
- 跟踪与复查：G5、S5
- 积压：C5、C9、S3、OBS-2、OBS-3

---

## Passed Checks

✅ A1/A2：`[workspace] members = ["."]` + `exclude = ["fuzz"]` 存在
✅ B1：`dep-check.sh` 不适用（无 `crates/`）；人工确认无跨 crate 依赖方向问题
✅ S1：`grep -rn "unsafe" src/` 零命中
✅ S2：`src/` 无硬编码凭据（保守模式零命中）
✅ S6/S7：`cargo clippy --all-targets -- -D warnings` 退出 0；`cargo check` 通过
✅ C7：无 `anyhow` 依赖（`thiserror` 分层）
✅ C8：存在 `#[cfg(test)]` 与 `tests/`（368 passed）
✅ C10：`src/` 生产路径无 TODO/FIXME/HACK
✅ G1：`cargo fmt --check` 退出 0
✅ G2：`cargo clippy --all-targets -- -D warnings` 退出 0（0 警告）
✅ G3：`cargo test --no-fail-fast` 退出 0（368 passed / 0 failed / 15 ignored）

---

## Skipped / Not Applicable

- **S5（已知 CVE）**：`cargo-audit` 未安装 → 未验证（非通过），部署前应安装并复检。
- **G4/G5 的未跑命令**：CI 钉定 1.96 工具链、musl release、fuzz check、release 双构建 —— 未本地验证。
- **C4 / D1–D5**：无 domain/server/api/infra role crate，不适用。
- **E1–E6**：无前端（0 个 Svelte 文件）。
- **MIGRATE-1/2/3**：`[workspace]` 存在，§MIGRATE 不适用。

---

## Observations

- **本次分支修复面（20 文件 +525/−155）已通过 3 项门禁与四版本真机矩阵**：8.0.46 全区间 to-sql 21 条、flashback 14 条重放逐行一致；5.6.51/5.7.44/8.0.46/8.4.13 四版本全部 IDENTICAL；repl 与 file mode 7 文件 `cmp=0`。该部分属业务正确性，不属本审计清单范围，仅作上下文。
- **OBS-1（Medium）**：`MAX_EVENT_SIZE` 提到 1GiB 后，`src/binlog/file_reader.rs:278-279` 在 `fill` 验证前先 `vec![0u8; body_len]`。恶意/损坏 header 可令进程申请 ~1GiB 内存后以 `UnexpectedEof` 失败。建议先比对文件剩余字节（`Seek`/`metadata`）或分块读入，避免大预分配。
- **OBS-2（Low）**：`README.md:153` 特性表仍写「949 单元测试 + E2E 测试通过」；`README.md` §测试块本次已更新为 368 passed / 15 ignored 并注明 949 为作者本地完整环境旧口径。同一文档内两处口径不一致。
- **OBS-3（Low）**：`tests/e2e_drop_recovery.rs:397-409` 的 `test_dryrun_summary_format` 仍硬编码 `/home/cxd/...` 路径且缺失即 `return`（恒绿）；`--dry-run` 已真实实现并输出 JSON，建议改为仓库内 fixture 驱动并断言 `summary.recovery_rate` 等字段。
- **测试覆盖口径**：15 个 `#[ignore]`（13 条 `tests/repl.rs` 实库用例、`tests/e2e_drop_recovery.rs:192`、`src/metadata/store.rs` 1 条）；其中 repl 实时拉流本轮用真机脚本独立验证（非仓库门禁）。CI 中 `repl` live 仍不在门禁面。
- **单成员 workspace 包装**：`[workspace] members=["."]` 只为排除 `fuzz/`，`dep-check.sh` 因无 `crates/` 直接报错。这不影响单包 CLI 的可维护性结论（上轮报告已作为 Observation 记录），不记为发现。
- **quality-scan 的测试代码噪声**：352 条命中里 321 条在 `tests/`、`benches/`、`examples/`、`fuzz/`，按 gotchas 均为测试/非生产代码；真正进入报告的 `src/` 类命中为 C1 20 处、C2 9 处、C5 1 处、S3 1 处（位于 `#[cfg(test)]`）。

---

*Report generated by ai-dev-audit. Standards: ai-dev-discipline v1.*
*File: docs/AUDIT_REPORT.md*
