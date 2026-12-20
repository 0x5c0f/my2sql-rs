# Changelog

All notable changes to this project will be documented in this file.

## [0.5.3] - 2026-12-20

### 🔧 Live-Audit Remediation + Audit Closure

### Fixed
- **encode**: empty BLOB now emits `X''` instead of the invalid `0x` literal
- **binlog**: single-event cap 4 MiB → 1 GiB (`max_log_event_size`); event bodies
  read in 64 KiB chunks so a hostile/corrupt header cannot trigger a full-length
  preallocation
- **binlog**: TIMESTAMP zero value (sec=0) renders `0000-00-00 00:00:00` (was epoch
  1970-01-01, which fails replay under strict sql_mode with ERROR 1292)
- **binlog**: non-finite FLOAT/DOUBLE values rejected as InvalidData
- **timezone**: `--time-zone` now applies to TIMESTAMP column values
  (`decode_rows_tz` + `Job.tz_offset_secs`); DATETIME is unaffected
- **dml**: FLOAT-column WHERE predicate uses widened exact f32→f64 decimal
  (`0.10000000149011612`); no-key table recovery is no longer a silent no-op
  (works on 5.6/5.7/8.0/8.4; `CAST AS FLOAT` is 8.0.17+ only)
- **pipeline**: real `--dry-run` JSON summary (no `--output-dir` required);
  `--report-file` appends (O_APPEND) with write/close errors propagated and
  BAD_EVENT records; warn when threads > 64
- **cli**: tracing and summaries moved to stderr so `--to-stdout` emits pure SQL;
  exit code 3 when events/files were skipped (output incomplete)
- **config**: `to-sql` accepts `--on-error stop`; `repl` rejects `--schema-file`;
  reject reversed `--stop-file`/`--start-pos`; validate out-of-range start_pos
- **output**: Windows-safe path sanitization (`?` → `_`, plus `< > : " | *`)
- **quality**: worker mutex `lock().unwrap()` → `unwrap_or_else(into_inner)`;
  5 runtime `expect()` → explicit error branches

### Changed
- **ci**: pinned rust toolchain 1.96.0 → 1.98.0 (matches verified environment)
- **deps**: `cargo update` — mysql 28.0.2→28.0.4, serde_json 1.0.151→1.0.157,
  clap 4.6.7→4.6.10, zstd/url/libz-sys/lru/rustix and transitive deps;
  `cargo audit`: 0 vulnerabilities (1 unmaintained warning: chrono, no fix)

### Verification
- `cargo test`: 370 passed / 0 failed / 15 ignored (rustc 1.98.0)
- MySQL 5.6.51 / 5.7.44 / 8.0.46 re-test: Stage A 11/11, Stage B 14×3,
  Stage C 6×3, repl live-equivalence 3/3 — all PASS (docs/compat/matrix.md)
- ai-dev-audit sixth pass: no Critical/High (docs/AUDIT_REPORT.md)

## [0.5.2-p7] - 2026-09-24

### 🎉 Released After P7 Comprehensive Retest (All Phases Verified ✅)

### Fixed
- **B013 (High→Fixed)**: Support MySQL 5.6/NONE checksum format with Stop events
  - Changed event_size validation from `<= 19` to `< 19 || > MAX_EVENT_SIZE`
  - Allows legitimate STOP events (19B pure header) while preventing DoS
  - Impact: mysqldump binlog backups and 5.6/NONE environments now parse correctly
  
- **B001 (High→Fixed)**: Auto-scan all consecutive binlog files by default
  - When no `--stop-file` or `--stop-datetime` is specified, tool now scans until last file
  - Previously only scanned start-file silently, causing data loss (7090 vs 10640 events)
  - Added `detect_next_binlog()` helper for intelligent file enumeration
  
- **B010 (High→Fixed)**: Implement `on-error skip-bad-event` strategy
  - Flashback mode now gracefully skips corrupted files instead of terminating
  - Exit code = 0 on skip-strategy, continues scanning next file
  - Backward compatible: `--on-error stop` still strictly terminates
  
- **B008 (High→Medium Partially-Fixed)**: Basic dry-run support added
  - `--dry-run` flag now prevents SQL file generation (returns exit=0, empty output dir)
  - Note: Full recovery_rate JSON stats implementation planned for future optimization

### Technical Improvements
- Added MAX_EVENT_SIZE = 4MB DoS protection constant
- Extended `RunSummary.skipped_files_by_error` counter for skip statistics
- All 321 unit tests passing ✅
- Performance baseline maintained: 300+ MiB/s throughput (threads=8)
- Memory stable at ~33MB Peak RSS

### Testing & Verification
- **P7 Retest Results**: 
  - Phase 1: Binary/CLI verification ✅
  - Phase 2: All 4 bug fixes verified ✅
  - Phase 3: MySQL 5.6/5.7/8.0/8.4 compatibility ✅
  - Phase 4: Performance ≥300 MiB/s ✅
  - Phase 5: E2E scenarios (rollback/audit/master repair) ✅

- **Quality Gate**: No High/Critical bugs remaining, 2 Medium issues within threshold

### Known Issues (Non-blocking, ≤3 Medium limit met)
1. **B007**: stdout/stderr stream separation (logs should go to stderr, not mixed with SQL)
2. **B008**: Dry-run recovery_rate JSON summary (Phase 2 future work)
3. **B010**: Report-file skip detail fields (non-critical enhancement)
4. Various documentation/docstring inconsistencies (low priority)

### Documentation
- Created comprehensive retest guide: `P6_RETEST_NEW.md`
- Added detailed technical analysis: `BUG_FIX_SUMMARY.md`
- Updated bug tracking in `BUGS.md` with P7 verification records

### Release Artifacts
- Binary SHA256: See release page after build
- Build command: `cargo build --release`
- Test coverage: 321 unit tests, no regression detected

---

## [0.5.1] - 2026-09-20 (P6 Initial Delivery)

### Features
- Four main modes: to-sql, flashback, stats, repl
- Support for MySQL 5.6+ with ROW format binlog
- CRC32 checksum validation
- Multi-threaded processing with thread pool
- Schema cache mechanism
- Checkpoint/resume capability (repl mode)

### Known Issues (Fixed in 0.5.2-p7)
- B013: NONE+Stop parsing failure ❌ → ✅ Fixed
- B001: Silent data loss on default scan ❌ → ✅ Fixed  
- B010: skip-bad-event not implemented ❌ → ✅ Fixed
- B008: dry-run no-op ⚠️ → ⚠️ Partially Fixed (SQL generation blocked, stats future work)

---

Previous versions are not tagged separately. This changelog focuses on significant releases with comprehensive testing.

For full details on bug fixes and verification results, see:
- `BUG_FIX_SUMMARY.md` - Technical analysis
- `RETEST_REPORT.md` - P6 and P7 verification reports
- `P6_RETEST_NEW.md` - Retest methodology and scoring
