# Architecture & Quality Audit Report

<!-- AUDIT-META
language: zh-CN
sections: summary, gate-parity, adversarial, issues, risk-plan, passed, skipped, observations
gates: G1=pass G2=pass G3=pass G4=fail G5=warn
-->

> **本报告应作为「观察记录」而非「整改指令」阅读。** 每一条发现都记录了观察到的
> 事实、它所对照的规则，以及一个严重度判断。严重度是审计员对照 `ai-dev-discipline v1`
> 作出的评估——项目所有者可以不同意它，也可以把某条发现视为有意接受的权衡。
> 本报告不会改动仓库中的任何内容。

| 字段 | 值 |
|---|---|
| **项目** | my2sql-rs（目录 `my2sql`） |
| **审计日期** | 2026-12-20 |
| **审计员** | ai-dev-audit |
| **标准** | ai-dev-discipline v1 |
| **Rust Edition** | 2024 |
| **模式** | Multi-Crate Workspace（实际 1 个成员，`[workspace]` 仅用于排除 `fuzz/`） |
| **已运行工具** | `quality-scan.sh`、`security-scan.sh`、`dep-check.sh`、`ci-gate.sh`（fmt/clippy/test）、`cargo audit` |
| **被审计版本** | 分支 `fix/live-audit-p0`，HEAD `69aead3`（相对 `main` `651211c`：27 文件 +1171/−657），工作区干净 |

---

## Executive Summary

**总体健康度：** 🟢 健康（无 Critical / High）

| 类别 | 状态 | 问题数 |
|---|---|---|
| MIGRATE. 架构模式 | N/A（`[workspace]` 存在，§MIGRATE 不适用） | 0 |
| A. Workspace 结构 | 🟢 | 0 |
| B. 依赖方向 | 🟢（单成员，无跨 crate 角色映射） | 0 |
| S. 安全 | 🟢（S3/S5 均降级 Low） | 2 |
| G. CI 门禁一致性 | 🟡（G4 工具链漂移、G5 构建未验证） | 2 |
| C. 代码质量 | 🟡（C1 Medium、C5/C9 Low） | 3 |
| D. 模块组织 | N/A（无 role crate） | 0 |
| E. 前端（SvelteKit） | N/A（无前端） | 0 |

**问题计数**

| 严重度 | 数量 |
|---|---|
| 🔴 Critical | 0 |
| 🟠 High | 0 |
| 🟡 Medium | 3 |
| 🔵 Low | 4 |
| **合计** | **7** |

**一句话结论：** 本轮对被审计分支 `fix/live-audit-p0`（HEAD `69aead3`，在上一轮报告基线
`59767c4` 之上又追加了一个收口提交）复验：确定性门禁 **G1/G2/G3 全绿**（`fmt --check` 退出 0、
`clippy --all-targets -- -D warnings` 0 警告、`cargo test --no-fail-fast` 370 passed / 0 failed /
15 ignored）；无 Critical、无 High。3 条 Medium 为 C1（复报）与 G4/G5（工具链漂移复报 + 构建未本地验证）；
4 条 Low 为 C5/C9/S3（复报）与 S5（`cargo audit` 新增的一条 unmaintained 警告）。
上一轮的 C2 与 OBS-1/OBS-2/OBS-3 共 4 项在本次基线中已收口（详见审计日志）。

**两项未完全验证（必须声明）：**
1. **G4** —— 本次本地门禁在 `rustc 1.96.0` 下产出，而仓库 CI 钉定 `1.98.0`（分支本轮改钉），
   在 CI 钉定工具链上的结果**待推送后确认**；
2. **G5** —— CI 中 3 条构建命令（musl release 编译门、fuzz workspace check、release 双目标矩阵）
   本次未在本地执行。

---

## CI Gate Parity

**门禁结果：** G1–G3 通过；G4 fail、G5 warn
**工具链：** 本地 `rustc 1.96.0 (ac68faa20 2026-05-25)` vs CI 钉定 `1.98.0`（`.github/workflows/ci.yml`）

| ID | 门禁 | 实际运行命令 | 来源 | 结果 | 发现数 |
|---|---|---|---|---|---|
| G1 | 格式化 | `cargo fmt --check` | `.github/workflows/ci.yml` | ✅ pass | 0 |
| G2 | Lint（`-D warnings`） | `cargo clippy --all-targets -- -D warnings` | `.github/workflows/ci.yml` | ✅ pass（0 警告） | 0 |
| G3 | 测试 | `cargo test --no-fail-fast` | `.github/workflows/ci.yml` | ✅ pass（370 test(s)） | 0 |
| G4 | 工具链一致性 | `rustc -V` vs CI 钉定 | `.github/workflows/ci.yml` | ❌ fail（1.96.0 ≠ 1.98.0） | 1 |
| G5 | 门禁覆盖 | CI 中已发现但未执行的构建命令 | `.github/workflows/ci.yml` | ⚠️ warn | 1 |

### CI 发现但本次未在本地运行的命令

- `cargo build --release --target "${MUSL_TARGET}"` —— musl release 编译门未本地执行；
  它未被执行意味着「musl 目标在 release 档下的编译」这一面在本次审计中**没有证据**
- `cargo check --manifest-path fuzz/Cargo.toml` —— fuzz workspace 未本地执行
- `cargo build --release --target "$TARGET"` —— release 双目标矩阵构建未本地执行

### Gate failures

#### G4: 工具链漂移（本地 1.96.0 vs CI 钉定 1.98.0）

- **Observed:** `ci-gate.sh` 报告 —
  ```
  G4 fail :: local rustc 1.96.0 differs from pinned 1.98.0 (.github/workflows/ci.yml)
  — gate results may not match CI; re-run with: cargo +1.98.0 (edition=2024)
  ```
  CI 钉定见 `.github/workflows/ci.yml` 中两处 `dtolnay/rust-toolchain@1.98.0`（ci job 与 build job）。
  本机无 `rust-toolchain.toml`，`rustc -V` 为 `rustc 1.96.0 (ac68faa20 2026-05-25)`。
- **Standard:** `G4` —— 本地门禁工具链须与项目为 CI 钉定的版本一致；不一致时本地绿不能作为 CI 绿的证据。
- **Command:** `cargo fmt --check` / `cargo clippy --all-targets -- -D warnings` / `cargo test --no-fail-fast`
  均在 `rustc 1.96.0` 下退出 0。
- **Assessment:** Medium —— G1–G3 均通过，但通过发生在与 CI 钉定不同的工具链上；按 gotcha，这一偏离必须声明，不能宣称 CI 一致。
- **Cause:** 未确定。已知事实：CI 钉定被本轮改动从 1.96.0 改为 1.98.0，而本次审计环境只装有 1.96.0。
- **Suggested response (advisory):** 安装/切换到 `1.98.0` 后在钉定工具链上复跑三门；或推送本分支让 CI 在 1.98.0 下给出证据。
- **Effort (rough, advisory):** XS

---

## Adversarial Audit Pass

**已审阅输入：** 原始扫描 JSONL（`quality.jsonl` 56 条：C1 22 / C2 7 / C5 1 / C9 15 / S3 10 / C4 1(info)；
`security.jsonl` 1 条；`gate.jsonl` 7 条）、本报告草稿、`git diff 651211c..HEAD` 的 27 文件变更摘要、
适用清单 §A/§B/§S/§G/§C。
**结果：** 未发现改变健康度的缺口；对 5 项脚本原始严重度按 gotcha 重分类，并识别 1 条脚本误报。

### Added or Reclassified Findings

| ID | 动作 | 严重度 | 位置 | 证据 |
|---|---|---|---|---|
| C1 | Reclassified（high→Medium） | Medium | `src/binlog/*` 等 17 处 | 脚本把全部 `unwrap()` 报 high；17 处在长度守卫之后：`body.len() < 8` 后 `try_into().unwrap()`（`src/repl/source.rs:261,265`）、`slice(data, 0, 2)?` 后 `try_into().unwrap()`（`src/binlog/json.rs:338,341,344`）、`is_none` 守卫后 `output_dir.clone().unwrap()`（`src/pipeline/mod.rs:153,161`）、`push` 后 `iter_mut().find().unwrap()`（`src/metadata/store.rs:271,274`）。上轮 3 处工作线程 `lock().unwrap()` 已改 `unwrap_or_else(into_inner)`（`src/flashback/reverse.rs:96,105,118`），本轮不再命中 |
| C2 | Reclassified（→ 已收口，非发现） | — | `src/pipeline/mod.rs`、`src/repl/assembly.rs`、`src/output.rs` | 上轮 5 处运行期 `expect` 已改显式错误分支（`git show 69aead3`：`ckpt_drain` 两处、repl 循环、sink map、report 取用）。剩余 4 处：`src/config.rs:299,302,316`（配置解析期/常量）与 `src/output.rs:43`（`u32` 秒恒有效），按 gotcha 属可接受例外 |
| C5 | Reclassified（high→Low） | Low | `src/main.rs:1` | 脚本按 30 行启发式报 high；`main.rs` 共 64 行，内容为 `Config::from_args` + tracing 初始化 + 四路分派 + 退出码映射，无业务逻辑（gotcha：纯装配式 main.rs 从轻） |
| C9 | Reclassified（medium→Low） | Low | `src/main.rs:28,32,36,43,53,60`、`src/config.rs:332`、`src/pipeline/mod.rs:270,752` | 9 处真实命中属 CLI 产品输出契约：stdout 仅 SQL / dry-run JSON（`src/pipeline/mod.rs:270` `println!` 输出 dry-run JSON），诊断与摘要走 stderr（`src/main.rs`），配合退出码 3；非调试残留 |
| S3 | Reclassified（high→Low） | Low | 8 处 `tests/` + 2 处 `#[cfg(test)]` | 10 处 `format!` 全在测试代码（`tests/repl.rs` 7、`tests/e2e_drop_recovery.rs:274`、`src/binlog/file_reader.rs:797`、`src/pipeline/mod.rs:1476`），插值为本地常量；生产不拼查询 SQL。上一轮 9 处 → 本轮 10 处（新增 1 条分块读测试） |
| S5 | Reclassified（critical→Low） | Low | `Cargo.lock` chrono 0.4.46 | 脚本按 `RUSTSEC-` 正则报 critical；`cargo audit` 原文为 `Warning: unmaintained` / `Title: chrono is unmaintained` / `Date: 2026-09-14` / `ID: RUSTSEC-2026-0543` / `Solution: No fixed upgrade is available!`，不是漏洞公告、无版本可升级。chrono 为直接依赖（`Cargo.toml:7` `chrono = "0.4.45"`，解析到 0.4.46） |
| C9（main.rs:17） | False positive | — | `src/main.rs:17` | 命中行是注释（`// 历史缺陷：fmt 订阅器默认写 stdout + 摘要 println! ...`），非 `println!` 调用；已按注释排除 |
| OBS-1 | Resolved | — | `src/binlog/file_reader.rs:278-290` | 事件体改 64KiB 分块读入（`BODY_CHUNK`），不再按 header 声称的长度一次性 `vec![0u8; body_len]`；新增 2 条测试：跨块边界完整读、256MiB 头部 + 截断文件报 `UnexpectedEof` |
| OBS-2 | Resolved | — | `README.md:153` | 特性表已改为「370 测试通过（公开仓库口径…）」；§测试块同步为 326+44=370 / 15 ignored 并注明 949 旧口径 |
| OBS-3 | Resolved | — | `tests/e2e_drop_recovery.rs:394-...` | 用例已改为仓库 fixture（`tests/fixtures/capture_8.0_rows`）驱动，`assert!(binlog.exists())` 等真值断言，不再硬编码 `/home/cxd` 路径或早退 |

### Pass 覆盖

- G1：`cargo fmt --check` 退出 0
- G2：`cargo clippy --all-targets -- -D warnings` 退出 0
- G3：`cargo test --no-fail-fast` 退出 0（370 passed / 0 failed / 15 ignored）
- G4：`rustc -V` = 1.96.0 vs CI 钉 1.98.0 → 不一致（fail）
- G5：逐条列出 CI 中未本地执行的 3 条构建命令
- A1/A2：`[workspace] members = ["."] exclude = ["fuzz"]` 存在（`Cargo.toml`）
- B1：`dep-check.sh` 无 forbidden 依赖方向（`{"check":"B1","severity":"info","status":"pass"}`）
- S1：`rg -n "unsafe" src/` 零命中
- S2：`quality-scan.sh` 无 S2 命中（`src/` 无凭据字面量）
- S5：`cargo audit` 1 条 unmaintained 警告（chrono），无漏洞公告
- C3：不适用（无 domain role crate）；C7：`Cargo.toml`/`src/` 无 `anyhow`
- C8：存在 `#[cfg(test)]`（30 个文件）与 `tests/` 目录
- C10：`rg -n "TODO|FIXME|HACK" src/` 零命中
- C4：无 domain crate，DTO 泄漏检查不适用（脚本 info：skipped）

### 假设

- 审计对象为分支 `fix/live-audit-p0` HEAD `69aead3`，未合并 `main`；工作区干净；审计期间未修改任何源码。
- G1/G2/G3 结果由本地 `rustc 1.96.0` 产出；`1.98.0` 上的 CI 结果待推送后确认（见 G4）。
- 分支相对 `main` 的 diff 统计取自 `git diff --stat 651211c..HEAD`（27 文件 +1171/−657）。
- 脚本 `C1`/`C2`/`C5`/`C9`/`S3`/`S5` 的原始严重度未经修改，报告中的降级均为按 gotcha 的评估。

---

## Issues

### 🟡 Medium

#### C1: 生产代码中的 `unwrap()`（长度守卫转换与不变量，17 处）

- **Observed:** `src/` 17 处非测试 `unwrap()`，全部为「长度/存在性守卫之后的转换」或同函数可自证不变量：
  - `try_into().unwrap()` 15 处：`src/binlog/json.rs:260,261,338,341,344`、`src/binlog/int.rs:129,140`、
    `src/binlog/event.rs:72,79,126,138`、`src/binlog/time.rs:161`、`src/binlog/proto.rs:32,40`、
    `src/repl/source.rs:265`
  - 其余 2 处：`src/pipeline/mod.rs:161`（`:153` 已 `is_none` 守卫）、`src/metadata/store.rs:274`
    （`:271` 刚 `push` 的键）
  - 另 4 处 `benches/decode.rs` 与 1 处 `fuzz/src/bin/seedgen.rs` 属 bench/fuzz 非生产目标，不计
- **Standard:** `C1` —— 生产代码不应有测试外 `unwrap()`
- **Assessment:** Medium —— 每处都有前置守卫或同函数不变量，无已知触发路径；风险在于不变量未逐处文档化，
  未来改动破坏守卫时会以 panic 暴露。上轮 3 处 `lock().unwrap()`（风险集中点）本轮已闭。
- **Suggested response (advisory):** 维持，或在守卫处补注释固化不变量；也可改为显式 `Err` 分支。
- **Effort (rough, advisory):** S

#### G4: 工具链漂移（本地 1.96.0 vs CI 钉定 1.98.0）

- **Observed:** `rustc -V` = `1.96.0`；`.github/workflows/ci.yml` 两处 `dtolnay/rust-toolchain@1.98.0`；
  仓库无 `rust-toolchain.toml`。完整命令与输出见上文 CI Gate Parity 的 G4 小节。
- **Standard:** `G4` —— 本地门禁工具链须与 CI 钉定一致
- **Assessment:** Medium —— G1–G3 在 1.96.0 下全绿，但 CI 钉 1.98.0，落在 CI 上的结果未经本地证实
- **Suggested response (advisory):** 安装 1.98.0 后复跑三门，或推送分支以 CI 结果闭环
- **Effort (rough, advisory):** XS

#### G5: 3 条 CI 构建命令未本地验证

- **Observed:** `ci-gate.sh` 报 3 条未执行的 CI 构建命令（见上文「CI 发现但本次未在本地运行的命令」）
- **Standard:** `G5` —— CI 中发现的每条构建/测试命令都应被本地门禁覆盖
- **Assessment:** Medium —— 连续多轮未验证；本次仍未执行，不能宣称与 CI 完全一致
- **Suggested response (advisory):** 补齐 musl-tools 后补跑，或推送后以 CI 结果确认
- **Effort (rough, advisory):** XS

### 🔵 Low

#### C5: `main.rs` 64 行（超 30 行启发式）

- **Observed:** `src/main.rs` 共 64 行（上轮 64 行），内容为 `Config::from_args` + tracing 初始化 +
  四路分派 + 退出码 3 映射，无业务逻辑
- **Standard:** `C5` —— `app/src/main.rs` ≤ 30 行，仅装配
- **Assessment:** Low —— 纯装配式 main.rs 属 gotcha 允许的形态；行数增长来自退出码策略
- **Suggested response (advisory):** 可选将摘要/退出码映射抽到 `pipeline`
- **Effort (rough, advisory):** XS

#### C9: `println!`/`eprintln!`（CLI 输出契约，9 处真实命中）

- **Observed:** `src/main.rs:28,32,36,43,53,60`、`src/config.rs:332`、`src/pipeline/mod.rs:270,752`；
  另 `benches/` 3 处、`fuzz/` 2 处非生产；`src/main.rs:17` 为注释误报
- **Standard:** `C9` —— 测试外不应有 `println!`/`eprintln!`
- **Assessment:** Low —— stdout 只保留产物（`--to-stdout` SQL / dry-run JSON），诊断/摘要走 stderr，属产品契约
- **Suggested response (advisory):** 维持现状
- **Effort (rough, advisory):** —

#### S3: 测试代码中的 `format!()` SQL

- **Observed:** 10 处均在测试：`tests/repl.rs:222,691,692,693,740,1215,2614`、
  `tests/e2e_drop_recovery.rs:274`、`src/binlog/file_reader.rs:797`（`#[cfg(test)]`）、
  `src/pipeline/mod.rs:1476`（`#[cfg(test)]`）
- **Standard:** `S3` —— 生产代码不应使用 `format!()` 拼 SQL
- **Assessment:** Low —— 全为测试本地常量插值；生产消费 binlog 走 `mysql` crate，产品本身产出 SQL
- **Suggested response (advisory):** 维持现状
- **Effort (rough, advisory):** —

#### S5: `cargo audit` 1 条 unmaintained 警告（chrono）

- **Observed:** `cargo audit`（0.23.0，240 个依赖）输出
  ```
  Crate:     chrono
  Version:   0.4.46
  Warning:   unmaintained
  Title:     chrono is unmaintained
  Date:      2026-09-14
  ID:        RUSTSEC-2026-0543
  Solution:  No fixed upgrade is available!
  ```
- **Standard:** `S5` —— `cargo audit` 应无 `RUSTSEC-` 公告
- **Assessment:** Low —— 该公告类型为 `unmaintained` 警告而非漏洞公告，且无可用修复版本；
  `chrono` 为直接依赖（`Cargo.toml:7`），用于时间格式化/解析。按 gotcha「先读公告详情再定严重度」不按脚本默认 critical 处理
- **Suggested response (advisory):** owner 决定：维持现状跟踪，或评估替换 chrono（后续迁移非本报告范围）
- **Effort (rough, advisory):** S（若选择迁移）

---

## Risk Priority Plan

**仅咨询性质**——由所有者决定是否行动及顺序。

| 优先级 | ID | 标题 | 建议响应 | 备注 |
|---|---|---|---|---|
| 1 | G4 | 工具链漂移 | 装 1.98.0 复跑三门，或推送让 CI 闭环 | Medium，证据方向本轮反转 |
| 2 | G5 | 3 条构建命令未验证 | 补齐 musl-tools 补跑或看 CI | Medium，连续多轮 |
| 3 | C1 | 生产 `unwrap()`（17 处守卫转换） | 注释固化守卫不变量或改显式错误 | Medium，3 处锁 unwrap 已闭 |
| 4 | S5 | chrono unmaintained 警告 | 维持跟踪或评估迁移 | Low，无修复版本 |
| 5 | C5 / C9 / S3 | main.rs 行数 / CLI 输出契约 / 测试 SQL | 维持或随手修 | Low，延续上轮口径 |

**建议分诊：**
- 立即所有者评审：无（无 Critical/High）
- 计划性修复：G4、G5
- 跟踪与复查：C1、S5
- 积压：C5、C9、S3

---

## Passed Checks

✅ A1/A2：`[workspace] members = ["."]` + `exclude = ["fuzz"]` 存在；单成员 workspace
✅ B1：`dep-check.sh` `status=pass`，无 forbidden 依赖方向（无 crates/ 角色映射）
✅ S1：`rg -n "unsafe" src/` 零命中
✅ S2：无硬编码凭据（`quality-scan.sh` 无 S2 命中）
✅ S6/S7：由 G2/G3 覆盖（clippy 退出 0、test 退出 0）
✅ C3/C7：无 domain role crate；`Cargo.toml`/`src/` 无 `anyhow`
✅ C8：存在 `#[cfg(test)]`（30 个文件）与 `tests/` 目录
✅ C10：`rg -n "TODO|FIXME|HACK" src/` 零命中
✅ C2（收口）：5 处运行期 `expect` 已改显式错误分支；剩余 4 处属配置期/常量例外（见 Adversarial 表）
✅ G1：`cargo fmt --check` 退出 0
✅ G2：`cargo clippy --all-targets -- -D warnings` 退出 0（0 警告）
✅ G3：`cargo test --no-fail-fast` 退出 0（370 passed / 0 failed / 15 ignored）

---

## Skipped / Not Applicable

- **C4：** 无 `domain` role crate，DTO 泄漏检查不适用（脚本 `info`：skipped）
- **D1–D5：** 无 domain/server/api/infra role crate，不适用
- **E1–E6：** 无前端（0 个 Svelte 文件）
- **MIGRATE-1/2/3：** `[workspace]` 存在，§MIGRATE 不适用
- **G4（未能闭环）：** 本地无 1.98.0 工具链，CI 钉定版本上的结果未验证
- **G5（未跑命令）：** musl release 构建、fuzz workspace check、release 双目标矩阵 —— 未本地执行

---

## Observations

- **上一轮基线到本轮基线的收口面（`59767c4` → `69aead3`）：** C2 的 5 处运行期 `expect`、
  3 处工作线程 `lock().unwrap()`、OBS-1/OBS-2/OBS-3 均已关闭；本轮为**修复轮复验**，
  故 Medium 由 4 降到 3、Low 由 3 增到 4（新增 S5 警告 1 条）。
- **新增 64KiB 分块读入经人工审阅：** `src/binlog/file_reader.rs:278-290` 依赖 `read_up_to`
  的「循环读满或遇 EOF」语义（`src/binlog/file_reader.rs:199-210`），`n < chunk` 仅在 EOF 触发，
  未发现对合法大事件的行为回归；两条新增回归测试覆盖跨块边界与截断大事件。
- **15 个 `#[ignore]`：** 13 条 `tests/repl.rs` 实库用例、`tests/e2e_drop_recovery.rs` 1 条、
  `src/metadata/store.rs` 1 条。CI `cargo test --no-fail-fast` 同样跳过它们。
- **`dry-run` 输出约定：** `--dry-run` 在 stdout 输出 JSON（`src/pipeline/mod.rs:270`），
  摘要/告警改走 stderr（`src/main.rs`），新增退出码 3 表示「完成但有跳过」；
  本轮 C9 判 Low 即基于该契约。
- **单成员 workspace 与角色映射：** `[workspace] members=["."]` 仅用于排除 `fuzz/`，
  `crate_roles` 为空 → `my2sql-rs` 属 `unmapped`；按清单 A3「unmapped 只报告不判失败」与既有口径，
  不记为发现。
- **`README.md` 测试口径已统一：** 特性表与 §测试块均为 370 passed / 15 ignored，
  并注明历史「949」为作者本地完整环境旧口径（OBS-2 已闭）。
- **分支 HEAD 未合并 `main`：** 本轮审计对象为分支 HEAD `69aead3`，`main` 仍为 `651211c`。

---

*Report generated by ai-dev-audit. Standards: ai-dev-discipline v1.*
*File: docs/AUDIT_REPORT.md*
