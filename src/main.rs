//! my2sql-rs：MySQL binlog 解析 / 还原 SQL 工具（入口装配，逻辑在库层）。

/// P4b-T3（spec §3 固定项）：mimalloc 全局分配器——P1 musl 悬崖（3.4 MiB/s，
/// musl malloc arena 竞争）候选解 + glibc 侧 A/B 实测定方向。收益裁定入档。
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use std::process::exit;
use std::sync::atomic::Ordering;

use my2sql_rs::config::{Config, WorkType};
use my2sql_rs::pipeline::{REPL_INTERRUPT, run_flashback, run_repl, run_stats, run_to_sql};

fn main() {
    let cfg = Config::from_args();
    // 日志/诊断一律走 stderr：stdout 只保留产品产物（--to-stdout 的 SQL / dry-run 的 JSON）。
    // 历史缺陷：fmt 订阅器默认写 stdout + 摘要 println!，导致 `--to-stdout | mysql`
    // 管道直接把 WARN/摘要行喂进 MySQL（ERROR 1064）。
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    // P2 T5：三子命令按 work_type 分派（validate_* 已保证与子命令一致）。
    // 摘要行改写 stderr（语义字段不变："to-sql done:"/"flashback done"/"stats done"/"repl done"）。
    // 退出码：0 完整；1 硬错误；2 参数校验；3 完成但有跳过（产物不完整）。
    let incomplete = std::cell::Cell::new(false);
    let rc = match cfg.work_type {
        WorkType::ToSql => run_to_sql(&cfg).map(|s| {
            eprintln!("{s}");
            incomplete.set(s.is_incomplete());
        }),
        WorkType::Flashback => run_flashback(&cfg).map(|s| {
            eprintln!("{}", s.display_with("flashback done"));
            incomplete.set(s.is_incomplete());
        }),
        WorkType::Stats => run_stats(&cfg).map(|s| {
            eprintln!("{s}");
            incomplete.set(s.summary.is_incomplete());
        }),
        // P3 T1：repl dispatch 面定稿；P3 T5 起真装配。Ctrl-C 优雅收尾后
        // 退出码 130（128+SIGINT，spec §6 文档口径——数据面 Ok：末事务
        // 完整落盘 + checkpoint 已写，见 REPL_INTERRUPT）。
        WorkType::Repl => run_repl(&cfg).map(|s| {
            eprintln!("{}", s.display_with("repl done"));
            if REPL_INTERRUPT.load(Ordering::Relaxed) {
                exit(130);
            }
            incomplete.set(s.is_incomplete());
        }),
    };
    match rc {
        Ok(()) => {
            if incomplete.get() {
                eprintln!(
                    "warning: run finished with skipped events/files; output may be incomplete (see diagnostics above)"
                );
                exit(3);
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            exit(1);
        }
    }
}
