# Trạng thái dự án
Baseline v0.2: đã scaffold app shell Tauri 2 + React/TypeScript/Vite và Rust stable cho Phase 0. Chưa có tính năng P1 trở lên.
Phase hiện tại: P0 — triển khai xong phần mã nguồn và kiểm thử local, chưa đạt hoàn toàn gate installer/release smoke test.
Blockers: thông tin OS vẫn không nhất quán (registry báo Windows 10 Home 25H2, build 10.0.26200.9445; WMI/systeminfo bị Access Denied); chưa có WiX Toolset/NSIS để tạo installer; release executable chưa xác minh launch ổn định; license chưa được phê duyệt.
## Nhật ký nhiệm vụ (cập nhật sau mỗi task)
- ID / ngày / phạm vi / trạng thái
- Files thay đổi / quyết định / test command và kết quả thật
- Rủi ro / blockers / việc tiếp theo
Không ghi completed nếu chưa đạt gate. Không ghi test passed nếu chưa chạy.


## P0 — 2026-12-09

### Trạng thái công việc

| ID | Trạng thái | Kết quả |
|---|---|---|
| P0-001 | PASS có giới hạn | Rust stable/Cargo/rustup, MSVC, Windows SDK và WebView2 đã kiểm tra. OS label/build còn cần xác minh với quyền phù hợp. |
| P0-002 | PASS | Tauri 2 + React + TypeScript strict + Vite app shell Milan đã tạo; giữ nguyên tài liệu hiện có. |
| P0-003 | PASS | Không có command IPC, shell, filesystem hoặc mutation; capability chỉ `core:default`; CSP local đã cấu hình. |
| P0-004 | PASS | Frontend lint/typecheck/test/build và Rust fmt/clippy/test đều PASS. |
| P0-005 | PASS local / NOT RUN remote | Đã tạo `.github/workflows/ci.yml`; workflow GitHub chưa chạy vì chưa push/commit theo phê duyệt. |
| P0-006 | PARTIAL | `npm run tauri dev` launch được app debug trên Windows và NSIS installer đã build được; release executable vẫn thoát ngay với `0xC0000409`, chưa đạt smoke gate. |
| P0-007 | PASS | README và file trạng thái này đã cập nhật theo kết quả thực tế. |

### Môi trường đã xác minh

- `cmd /c ver`: `10.0.26200.9445`.
- Registry: Windows 10 Home Single Language, DisplayVersion 25H2.
- Git `2.55.0.windows.2`, Node `22.19.0`, npm `10.9.3`.
- Rust `1.100.1`, Cargo `1.100.1`, toolchain `stable-x86_64-pc-windows-msvc`.
- MSVC `14.44.35207`, Windows SDK `10.0.26100.0`.
- Microsoft Edge WebView2 Runtime `157.0.4341.60`.
- `npm audit --audit-level=moderate`: 0 vulnerabilities sau khi nâng Vitest lên `5.1.2`.

### Lệnh và kết quả

- `npm install`: PASS; tạo `package-lock.json`.
- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS, 1 test.
- `npm run build`: PASS.
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test`: PASS, 0 test Rust.
- `npm run tauri dev`: launch app shell debug thành công trên Windows.
- `cargo build --release`: PASS.
- `npm run tauri build -- --bundles nsis --verbose --ci --no-sign`: PASS, tạo `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe` (1.40 MiB); NSIS có 1 warning `choowHowToInstall`.
- Release smoke `milan.exe`: FAIL, thoát ngay với mã `-1073740791` (`0xC0000409`), không có window handle.
- `npm audit --audit-level=moderate`: NOT RUN trong lần finalization này vì npm audit endpoint không truy cập được; lần kiểm tra trước đó đã ghi nhận 0 vulnerabilities.
- GitHub Actions CI: NOT RUN; chưa commit/push.

### Files chính đã tạo

`package.json`, `package-lock.json`, `tsconfig.json`, `tsconfig.node.json`, `vite.config.ts`, `index.html`, `.gitignore`, `.github/workflows/ci.yml`, `src/`, `src-tauri/`.

Không tạo `LICENSE`, website, release, database, cleaner, scanner, AI hoặc module rỗng.

### Git và bước tiếp theo

Working tree có các file scaffold chưa commit; không có commit hoặc push được thực hiện. Đề xuất commit message sau khi owner nghiệm thu: `feat: scaffold Milan Phase 0 app shell`.

P0 chỉ được đóng sau khi owner quyết định cách xác minh OS, bổ sung installer toolchain nếu cần, xác minh release launch và nghiệm thu thủ công trên Windows.

## Baseline v0.2
Tên Milan, repository GitHub và mục tiêu GitHub Pages do chủ dự án xác nhận. W0/W1 chưa bắt đầu; chưa có website hoặc release. License vẫn chưa được phê duyệt.

## Phase 0 finalization verification — 2026-12-09

- `npm run tauri build -- --bundles nsis --verbose --ci --no-sign`: PASS for native build and NSIS bundling. Artifact: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe` (1.40 MiB). NSIS emitted one untranslated-resource warning (`choowHowToInstall`); no build failure.
- Tauri CLI used its user-local cache. Attempts to obtain a portable NSIS archive under the approved D-drive tools directory were rejected because downloaded responses were HTML and failed the published SHA-256 check; no unverified archive was extracted or used.
- Release smoke test: FAIL. `milan.exe` exited immediately with code `-1073740791` (`0xC0000409`) and no window handle. Therefore the native release launch gate remains open even though debug launch was previously observed.
- `cargo build --release --features tauri/custom-protocol`: PASS. Direct release smoke after this build reproduced the immediate exit, so the runtime failure needs focused diagnosis.
- Security search: no shell/fs/opener plugin, IPC command, process execution, WebSocket or secret assignment found in source/config; capabilities remain `core:default` only. The documentation-only `token` match is policy text, not a secret.
- `git diff --check`: PASS (only normal LF/CRLF conversion warnings from Git).

Current conclusion: Phase 0 is NOT ACCEPTED yet. Remaining blocker is release-runtime launch failure (`0xC0000409`), plus OS identification ambiguity and the fact that remote CI has not run. No commit, push, deploy, installer installation, or system-wide change was performed.

## Runtime recovery and storage relocation — 2026-12-09

- Root-cause evidence: the original release profile used `strip = true`; that executable exited immediately with `0xC0000409`. Removing only `strip = true` made the release process create a Milan window, remain responsive for 60 seconds, and close gracefully. No dependency, framework, capability, CSP, or architecture change was made.
- Release smoke after the fix: 60-second run PASS; three additional open/close cycles PASS. Each run reported title `Milan`, a non-zero window handle, `Responding=True`, and graceful close.
- Windows Event Viewer/WER did not provide a Milan faulting-module record. The available WER record was unrelated (`TiWorker.exe`). No debugger or ProcDump was installed.
- C: had 0 bytes free. Rust/Cargo caches and toolchains were copied to `D:\MilanTools\cargo-home` and `D:\MilanTools\rustup`; user environment variables were updated. npm cache is now `D:\MilanTools\npm-cache`. Old Cargo/Rustup caches were removed from C; most npm cache was removed, with one locked Node file left in place.
- C: now has approximately 3.26 GB free; D: approximately 189 GB free. Tauri's managed cache remains on C because the CLI owns that location by default.
- New NSIS build: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1.40 MiB. Rebuild completed from the unstripped source; installer was not installed.

Current conclusion: the runtime crash blocker is resolved by removing `strip = true`, subject to owner/manual visual acceptance. Phase 0 remains NOT ACCEPTED until the owner confirms the app visually and the remaining OS/remote-CI gates are addressed.

- Final post-bundle smoke: PASS. The executable created by the latest NSIS build showed a `Milan` window, non-zero handle, and `Responding=True`; it remained alive for 60 seconds and closed gracefully. Earlier three consecutive open/close cycles also PASS.

## Phase 0 final acceptance review — 2026-12-09

- Owner manual acceptance evidence: NOT PROVIDED. The submitted review still contains placeholders such as `[điền kết quả thực tế]`; no manual result is inferred.
- Automated/native evidence available: release launch, visible window title/handle, responsive state, 60-second run, three open/close cycles, and latest NSIS artifact all PASS as recorded above.
- Fresh-terminal toolchain check: user-level `CARGO_HOME`, `RUSTUP_HOME`, and D-based PATH are present in Windows user environment. The current managed Codex shell does not reload changed user environment variables, so `cargo`/`rustc` were not discoverable without explicitly setting the D paths. Fresh Windows terminal verification remains PENDING until performed outside this session.
- Repository-local Git identity was verified; the email is intentionally not recorded in public project documentation.
- GitHub CI: NOT RUN. The workflow exists but no commit/push was authorized or performed.

Acceptance conclusion: Phase 0 is NOT ACCEPTED in this review because owner-provided manual results and fresh-terminal verification are still pending. No acceptance criterion was changed.

## Release frontend recovery — 2026-12-09

- Owner manual verification found the previous executable showed `ERR_CONNECTION_REFUSED` / `localhost refused to connect`; the earlier process/window smoke result was insufficient and is not treated as frontend PASS.
- Root cause confirmed for the artifact under test: the executable timestamp `16:28:46` was later than the Tauri/NSIS build at `16:24:43`, proving it had been overwritten by a subsequent `cargo build --release`. The production artifact must be produced last by `npm run tauri build`.
- Production frontend configuration was hardened with `base: "./"` when `TAURI_ENV_PLATFORM` is set. The production `dist/index.html` now references `./assets/...`, not `/assets/...`.
- Final build command: `npm run tauri build -- --bundles nsis --ci --no-sign`. No Cargo release build was run afterward.
- Final executable: `src-tauri/target/release/milan.exe`, 4,480,000 bytes, modified `2026-12-09 16:48:00`, SHA-256 `92A711808434CD20EEAB7211F366E6A973C14ECA7F15099319DAC55A4E655D8C`.
- Final NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1,468,490 bytes, modified `2026-12-09 16:48:00`, SHA-256 `B81C171A7693002110584327B5A1CB973CC8CF8B42468682EB740D884106A72C`.
- No Vite server was listening on port 1420 during final release smoke. Native smoke showed a Milan window, non-zero handle, `Responding=True`, 60-second lifetime, and graceful close; three additional open/close cycles also passed. WebView content itself remains `PENDING OWNER VISUAL VERIFICATION` because Codex cannot inspect the desktop pixels.
- Regression: lint/typecheck/test/build/fmt/clippy/cargo test PASS. `npm audit --audit-level=moderate` was NOT RUN/blocked in this run because the npm audit endpoint failed and npm could not write its log; no old audit result is reused.

Current conclusion: Phase 0 remains NOT ACCEPTED until the owner verifies that the final executable displays the React interface without `ERR_CONNECTION_REFUSED`, and confirms the final installer hash/install behavior. The exact production build procedure is now documented above.

## Phase 0 closure and Phase 1 readiness — 2026-12-09

Owner-confirmed manual acceptance:

- Fresh Windows terminal: Rust/Cargo/npm work; Rust toolchain is on D.
- Final release executable: React interface displayed correctly; no `ERR_CONNECTION_REFUSED`.
- Installer SHA-256: matched the reported value.
- Milan 0.1.0: installed successfully at the owner-confirmed local application directory and launched with the correct interface.

Phase 0 closure: ACCEPTED by owner. No commit, push, release publication or deployment has been performed.

Phase 1 readiness plan only — no Phase 1 implementation started:

1. P1-001 — Define typed read-only device-information DTOs and IPC contract for OS, CPU, RAM, GPU-when-supported, and storage. Acceptance: schema validation, unavailable fields represented explicitly, no shell or generic command execution.
2. P1-002 — Implement Windows read-only platform adapters for OS, CPU, memory, GPU capability detection, and storage. Acceptance: real values with units/timestamps, bounded errors, unsupported metrics reported as unavailable, no Administrator requirement.
3. P1-003 — Implement typed Rust application/use-case boundary and React IPC client. Acceptance: UI never calls native APIs directly; malformed/unknown requests rejected; no remote endpoint.
4. P1-004 — Build the dashboard/navigation and Vietnamese/English basics using only returned real data. Acceptance: loading, error, unavailable and stale-data states; accessible keyboard/focus/contrast behavior; no fabricated metrics.
5. P1-005 — Add unit/integration/native Windows tests and fixtures. Acceptance: DTO validation, adapter error paths, unavailable sensors, timestamp/units, IPC failures, and Windows smoke checks pass.
6. P1-006 — Run performance/security review and update status/ADR only for approved architectural decisions. Acceptance: no new privilege, telemetry, broad capability or mutation; build and CI remain green.

Phase 1 scope is limited to R01/R08 and the P1 gate in `docs/DEVELOPMENT_PLAN.md`: dashboard, settings/i18n basics, real CPU/RAM/storage metrics and unavailable handling. GPU is best-effort only. Disk analysis, cleanup, AI, mutation and remote pairing remain out of scope.

## Phase 1 implementation — 2026-12-09

Phase 0 remains COMPLETED by owner acceptance. GitHub Actions run `48312019154` was reported by the owner as Success (job `checks` PASS; 1/1 Vitest file and 1/1 test result). A fresh API recheck from this session was unavailable because the remote endpoint could not be reached; the owner-provided result is recorded, not independently re-labelled.

### P1-001 to P1-006 status

- P1-001: PASS — versioned-in-practice typed Rust/TypeScript DTO contract with explicit metric status, optional value, reason, units by field name, and Unix-millisecond collection timestamp.
- P1-002: PASS — read-only `sysinfo` adapter reads OS name/version/architecture, CPU brand/core/thread/usage, memory bytes and mounted volumes. GPU is explicitly unavailable because no GPU adapter is included in this scope.
- P1-003: PASS — frontend uses `@tauri-apps/api` `invoke` for the single typed command `get_system_snapshot`; no shell executor or direct native API access exists.
- P1-004: PASS — dashboard displays returned values, loading/error/stale states, bounded five-second refresh, responsive layout, keyboard-focusable controls, VI/EN toggle and explicit unavailable/future-feature labels.
- P1-005: PASS — frontend 2 files/3 tests; Rust adapter test passes with real OS data; clippy, fmt and cargo test pass. Native release smoke passed outside the restricted GUI sandbox.
- P1-006: PASS — no telemetry, cloud, remote endpoint, Administrator requirement, mutation, or broad capability was added. `npm audit --audit-level=moderate` reports 0 vulnerabilities.

### Verified checks

- `npm install @tauri-apps/api@2.13.0 --save-exact`: PASS; aligned with Rust Tauri `2.13.0`.
- `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`: PASS; 2 Vitest files and 3 tests pass.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`: PASS; adapter unit test passes.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- Latest release smoke outside restricted GUI sandbox: PASS; title `Milan`, valid window handle, `Responding=True`, graceful close. No Vite server was started.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS; no installer installation performed.
- `git diff --check`: PASS; only Git's normal LF/CRLF conversion warnings were emitted.

### Current artifacts

- Executable: `src-tauri/target/release/milan.exe`, 4,523,008 bytes, SHA-256 `939FC1671A625DFC54DF80234D65A70D1249D793DB7593CC65B13729EC3121E5`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1,486,470 bytes, SHA-256 `1EA049C2C1E6CDE5479360C146A0947C330D7C96F68CC0362630A907960BE7F9`.
- Neither artifact is tracked by Git; no installer was installed over the existing application.

### Changed files

`package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/domain.rs`, `src-tauri/src/platform.rs`, `src/App.tsx`, `src/App.css`, `src/app/device.ts`, `src/app/format.ts`, `src/app/format.test.ts`, `src/app-shell.test.ts`, and this status document.

### Limitations and next acceptance

- GPU enumeration remains unavailable and is not replaced with fake data.
- Manual visual acceptance of the new Phase 1 dashboard, including values and language toggle, remains the owner’s step.
- No Phase 2+ functionality was implemented. No commit, push, tag, release, deployment or installer publication was performed.
- The requested feature branch could not be created because the managed environment denied writing the `.git/refs` directory; work remains on `main` with no commit.

## Phase 1 final refinement — 2026-12-09

Owner authorized refinement after opening the Phase 1 production executable. The existing Phase 0/Phase 1 changes were preserved; no framework or architecture reset was performed.

### GPU adapter

- Added a Windows-only DXGI adapter using the official `CreateDXGIFactory1` / `IDXGIFactory1::EnumAdapters1` / `IDXGIAdapter1::GetDesc1` APIs.
- Reports all enumerated adapters, adapter name, software-adapter flag and dedicated video memory when DXGI reports a non-zero value.
- GPU usage remains `unavailable` with an explicit reason because this adapter query does not expose a reliable usage counter.
- DXGI factory/enumeration/description failures are represented as `error`; no adapters are represented as `unavailable`; non-Windows builds are represented as `unsupported`.
- No shell command, Administrator permission, telemetry or device identifier collection was added.

### Dashboard and localization

- CPU and RAM usage progress bars added with accessible `progressbar` semantics.
- Each drive now shows used percentage, total, available capacity, binary IEC units and a progress bar.
- The documented nearly-full threshold is 85% used; warning uses icon, text and contrast treatment, not color alone.
- GPU adapter cards, group icons, responsive spacing and clearer typography added.
- Vietnamese and English text is localized, including timestamps and unavailable/error states. Raw backend technical errors are not shown in the Vietnamese UI.
- Future navigation items are explicitly marked `Chưa triển khai` / `Coming soon` and are non-interactive.

### Version and dependencies

- Application version synchronized to `0.2.0` in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`.
- Added direct `windows 0.61.3` dependency with `Win32_Graphics_Dxgi` feature; license: MIT/Apache-2.0. It is used only for Windows DXGI read-only enumeration.
- Existing `sysinfo 0.37.2` and `@tauri-apps/api 2.13.0` remain pinned through lockfiles; their published licenses are MIT/Apache-2.0.

### Acceptance status

- Source changes and tests are complete for this refinement. Final regression tests and the `0.2.0` production build are recorded below.
- Owner visual acceptance of GPU values, drive progress/warnings, language toggle, resize/minimize behavior and keyboard navigation remains pending. Phase 1 is not self-closed.

### Final verification — 2026-12-09

- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS; 2 files, 3 tests.
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities (verified with network access).
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test -- --nocapture`: PASS; native DXGI test reported `Intel(R) Iris(R) Xe Graphics` and `Microsoft Basic Render Driver`.
- Windows CIM/Storage cross-check: NOT RUN; `Get-CimInstance`/`Get-Volume` returned `Access denied` in the managed shell and no Administrator escalation was used.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- Release smoke outside restricted GUI sandbox: PASS; title `Milan`, responsive, valid window handle, graceful close, no Vite server.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS; installer was not installed.
- `git diff --check`: PASS; only normal LF/CRLF conversion warnings.

Final artifacts for `0.2.0`:

- Executable: `src-tauri/target/release/milan.exe`, 4,529,152 bytes, SHA-256 `E4EF1B569C91A4AB5274902541DD0B794603F21E82AE5296698CE870C60B02C5`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, 1,487,652 bytes, SHA-256 `834F9F61CDCD4B2C99B15D0CCE2130C85715DE20B32B1472041CE736B9F399EB`.

Phase 1 remains awaiting the owner's final manual acceptance; it is not marked completed by this session.

## Phase 1 final acceptance review — 2026-12-09

Owner-provided manual evidence: production `0.2.0` opened successfully; Dashboard showed CPU, RAM, Windows, storage, Intel Iris Xe Graphics, Microsoft Basic Render Driver classification, CPU/RAM/storage bars, near-full C: warning and preserved Milan branding. The owner accepted the overall Phase 1 UI direction. Installer acceptance remains pending.

### Minor corrections verified

- GPU label now explicitly says `Dedicated video memory` / `Bộ nhớ đồ họa chuyên dụng`; no total GPU-memory inference is performed.
- GPU usage is explicitly shown as `Unavailable` with the DXGI limitation.
- Near-full drive progress uses the same warning color as its text/icon; the 85% threshold remains documented and tested.
- RAM values and percentage use the same binary-byte basis; displayed units are IEC.
- Remaining user-visible strings are localized VI/EN; backend technical errors are not exposed raw in the UI.
- Storage navigation remains functional; future items are explicitly non-interactive `Chưa triển khai` / `Coming soon`.

### Final verification results

- `npm ci`: PASS.
- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS; 2 files, 3 tests.
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities when endpoint is reachable.
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test -- --nocapture`: PASS; DXGI test reported 2 adapters: Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- `git diff --check`: PASS; only normal LF/CRLF conversion warnings.
- C:/D free-space command: NOT RUN successfully; `fsutil`, CIM and Storage cmdlets returned Access denied in the managed shell. No Administrator escalation and no cleanup were performed.
- Runtime smoke: PASS outside restricted GUI sandbox; executable ran without Vite, title `Milan`, responsive, valid handle and graceful close. No `ERR_CONNECTION_REFUSED` or `0xC0000409` observed.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS.
- Installer install, upgrade, launch-after-upgrade and uninstall: NOT RUN by instruction; existing application was not modified.

### Final `0.2.0` artifacts

- Executable: `src-tauri/target/release/milan.exe`, 4,529,152 bytes, SHA-256 `2375EE7A0A500C2C92EEC618D8BE3A2C66FC3BFFFB4A27FC33F61A61A5055E30`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, 1,487,251 bytes, SHA-256 `38DEB31F014CCCCECDAEB2182D8F95BCDB673A80244726AA429441C95A3D8F19`.

### Git readiness

- Branch remains `main`; baseline commit is `7c290aaa5686560fe54d53ff34a70e9bf760c237`.
- Working tree contains the Phase 1 changes and is not committed.
- The feature branch could not be created because the managed environment denied writing `.git/refs/heads`; ACLs were not changed and Git metadata was preserved.
- Expected commit excludes `node_modules`, `dist`, `src-tauri/target`, installers, executables, caches and user data; ignore checks and secret scan found no tracked forbidden artifacts or secret patterns.
- Suggested commit message: `feat: complete Milan Phase 1 device diagnostics`

Phase 1 is implementation-complete and ready for owner installer/manual acceptance, but is not marked `COMPLETED` by this session because installer upgrade/install/uninstall and final owner acceptance remain outstanding.

## Official Phase 1 closure and Phase 2 readiness — 2026-12-09

This section is the current authoritative closure record for the implementation baseline. Earlier sections remain historical records and are not rewritten.

### Phase status

- Phase 0: `COMPLETED` by owner acceptance.
- Phase 1: `COMPLETED` for the documented P1 implementation gate P1-001–P1-006.
- Version: `0.2.0`.
- Baseline commit: `cac4e8b47b545eb4b79b2e6ae90817c5be0d29fb`.
- Completion date: 2026-12-09.
- GitHub Actions: run `48326180292`, job `checks`, `completed / success`.
- Workflow: https://github.com/VuHoHaiTrieu/Milan/actions/runs/48326180292

### P1-001 to P1-006 final result

- P1-001: `PASS` — typed read-only DTO and IPC contract with explicit metric status, value, reason and timestamp.
- P1-002: `PASS` — Windows read-only OS, CPU, RAM, storage and DXGI adapter collection without Administrator permission.
- P1-003: `PASS` — typed Tauri IPC through `get_system_snapshot`; no generic shell or remote endpoint.
- P1-004: `PASS` — real-data dashboard, VI/EN localization, loading/error/unavailable/stale states, bounded refresh and accessible progress indicators.
- P1-005: `PASS` — frontend tests, Rust tests, clippy, fmt and Windows runtime smoke checks.
- P1-006: `PASS` — security/performance baseline reviewed; no telemetry, cloud, mutation, broad capability or new privilege.

### Final verification evidence

- `npm ci`: `PASS`.
- `npm run lint`: `PASS`.
- `npm run typecheck`: `PASS`.
- `npm test`: `PASS`, 2 files and 3 tests.
- `npm run build`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, 0 vulnerabilities when endpoint was available.
- `cargo fmt --check`: `PASS`.
- `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- `cargo test -- --nocapture`: `PASS`; DXGI reported Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- `git diff --check`: `PASS`.
- Runtime smoke: `PASS`; standalone release executable, responsive window, graceful close, no Vite server and no `ERR_CONNECTION_REFUSED`.
- CIM, Storage API and `fsutil`: `NOT RUN`; managed shell returned `Access denied`, with no Administrator escalation.
- GPU usage: `UNAVAILABLE`; the current DXGI query does not expose a reliable usage counter.

### Final artifacts

- Executable: `src-tauri/target/release/milan.exe`; 4,529,152 bytes; SHA-256 `2375EE7A0A500C2C92EEC618D8BE3A2C66FC3BFFFB4A27FC33F61A61A5055E30`.
- Installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`; 1,487,251 bytes; SHA-256 `38DEB31F014CCCCECDAEB2182D8F95BCDB673A80244726AA429441C95A3D8F19`.
- Installer installation, upgrade and uninstall: `NOT RUN` in this closure review; no claim of PASS is made and the existing installation was not modified.

### Phase 2 scope from the current roadmap

Phase 2 is the read-only disk analyzer. Its documented scope is limited to R02/R03:

1. Directory selection restricted to an explicitly selected local scope.
2. Background scan job lifecycle with progress and cooperative cancellation.
3. Largest-file and storage statistics reporting, distinguishing logical size from physical/reclaimable estimates.
4. Per-item permission errors and partial-result reporting.
5. No link following by default; explicit handling for symlinks, junctions, reparse points, Unicode and long paths.

Proposed implementation order, pending owner approval:

1. P2-001 — Define versioned scan DTOs, scope validation, job states and typed errors.
2. P2-002 — Implement Windows read-only directory traversal adapter with bounded concurrency and cancellation.
3. P2-003 — Implement application service and typed IPC commands/events for start, progress, cancel and result retrieval.
4. P2-004 — Implement dashboard navigation and scan results UI using real results only.
5. P2-005 — Add fixture tests for denied paths, links, Unicode, long paths, cancellation, partial results and logical-size reporting.
6. P2-006 — Run Windows runtime, performance, security and accessibility review; update ADR/status only when required.

Dependencies and risks: reuse the existing typed IPC boundary, status/error conventions, Windows platform adapter boundary and dashboard localization. New traversal code must not follow links by default, must not mutate files, must not expose generic filesystem or shell access, and must bound memory, concurrency and event volume. No new dependency is approved by this closure record. `walkdir` or another traversal dependency requires a separate compatibility/license review before installation.

Phase 2 is not started. Implementation requires separate owner approval. No tag, release, website, GitHub Pages deployment or installer publication was performed.

## Android Foundation implementation — 2026-12-09

Android Foundation was approved before Phase 2. Work is on local branch `feat/android-foundation`; no commit or push has been performed.

### A0 — Toolchain

- Android Command-line Tools `22.0` installed at `D:\MilanTools\android\cmdline-tools\latest`; official archive SHA-256 verified as `90AE805D20434428BFFCB699C290860F19BB5F66A67E6B330067E3DE801FB04C`.
- JDK `21.0.8` at `D:\JDK 21`.
- Android Platform Tools/ADB `37.0.3`.
- Android SDK Platform `35` and Tauri-generated build requirements `36`/`37.0` installed on D.
- Android Build Tools `35.0.1` and `36.0.0`.
- Android NDK `28.1.13356709` (r28b).
- Rust targets installed: `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android`.
- Gradle Wrapper `9.9.2` downloaded to `D:\MilanTools\gradle-home`; no global Gradle installation was added.
- Google TV/XR licenses were not accepted. Only licenses needed by the selected Android build packages were accepted after owner confirmation.

Disk free-space evidence:

- Before SDK installation: C: `1,557,565,440` bytes; D: `182,377,426,944` bytes.
- After APK build: C: `1,523,105,792` bytes; D: `169,786,707,968` bytes.
- SDK, NDK, Gradle cache, npm cache, temporary files and Android build output were directed to D. No C: cleanup or Administrator elevation was used.

### A1/A2 — Project and platform boundary

- Tauri Android project generated at `src-tauri/gen/android` with application ID `com.vuhohaitrieu.milan`.
- Windows configuration and Phase 1 baseline were preserved.
- Windows DXGI dependency is now target-specific under `target.'cfg(windows)'.dependencies`.
- Android compiles through the shared typed DTO/IPC path and uses the non-Windows platform adapter; DXGI is not compiled for Android.
- ADR-010 records the cross-platform boundary and Android sandbox constraints.

### A3/A4 — Diagnostics and mobile UI

- Android backend uses the shared read-only `sysinfo` diagnostics path for OS, memory and storage values available to the platform.
- GPU is explicitly unsupported on Android; no fake GPU value is shown.
- Battery, CPU usage and other metrics without a verified safe source remain unavailable/not implemented.
- Mobile layout adds a bottom navigation treatment at narrow widths, safe-area padding, touch-sized navigation targets, responsive cards and no hover dependency.
- UI copy now refers to the current device instead of assuming a computer. Vietnamese and English remain available.
- No mutation, telemetry, cloud endpoint, root permission, broad filesystem permission or personal identifier collection was added.

### A5 — First APK

- Debug APK: `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.
- Size: `269,320,089 bytes`.
- SHA-256: `581AF704F1421A9B0D251048A29135282CACD40B02A539D1B29B1D1F6ABF2337`.
- Application ID: `com.vuhohaitrieu.milan`.
- Version: `0.2.0`, version code `2000`.
- ABI: ARM64 (`arm64-v8a`) inside the universal-named APK.
- Minimum SDK: `24`; target/compile SDK: `37`.
- Debug APK signature: APK Signature Scheme v2 verified; no release signing key was created.
- The release unsigned APK was also generated during the build process but is not presented as installable release output.

Manifest permissions verified in the merged debug manifest:

- `android.permission.INTERNET` — Tauri WebView/local development transport.
- `android.permission.ACCESS_LOCAL_NETWORK` — debug local development transport on newer Android versions.
- Application-scoped non-exported AndroidX startup permission generated by dependencies.
- No storage, contacts, location, phone, SMS, accessibility, device-admin or all-files permission.

### A6 — Verification

- `npm ci`: `PASS`.
- `npm run lint`: `PASS`.
- `npm run typecheck`: `PASS`.
- `npm test`: `PASS`, 2 files and 3 tests.
- `npm run build`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, 0 vulnerabilities.
- Windows `cargo fmt --check`: `PASS`.
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- Windows `cargo test -- --nocapture`: `PASS`; DXGI test reported Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- `npm run tauri android build -- --debug --apk --target aarch64`: `PASS`.
- `git diff --check`: `PASS`; only normal Windows LF/CRLF conversion warnings.
- `adb devices -l`: `NOT RUN` as a runtime acceptance; ADB daemon started but no physical device or emulator was connected.
- APK installation, launch, pause/resume, back behavior, refresh and real-device data verification: `NOT RUN` because no device/emulator was available and no personal phone was modified.

### Current acceptance status

Android Foundation is implementation/build complete but not marked `COMPLETED`. Real Android runtime acceptance remains pending on a physical ARM64 device or approved emulator. Phase 2 remains paused and no Phase 2 code was implemented.

## Mobile-first transition and Android artifact finalization — 2026-12-10

### Product direction

- Mobile-first, cross-platform is now the product direction: Android is the current priority, Windows remains supported, and iOS/Linux/macOS remain capability-gated.
- The direction is documented in `AGENTS.md`, `docs/PROJECT_REQUIREMENTS.md`, `docs/DEVELOPMENT_PLAN.md` and ADR-011. Phase 0/1 history and the Phase 2 gate were preserved.

### Android Foundation review

- A0–A4: `PASS` for the installed toolchain, generated Android project, typed shared boundary, read-only diagnostics path and responsive mobile UI implementation.
- A5: `PASS` for optimized ARM64 release APK generation. `NOT RUN` for physical-device installation/runtime acceptance.
- A6: local frontend, Rust Windows, Rust Android target, security and APK verification checks passed as listed below. Windows native runtime was not rerun in this task; the previously accepted Phase 1 baseline remains unchanged.

### Optimized APK

- Tauri command: `npm run tauri android build -- --target aarch64 --split-per-abi --apk --ci`.
- Unsigned build output: `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release-unsigned.apk`, `7,608,233` bytes, SHA-256 `D7F94B4615D05102A2F7E65626FCC907C6DB6D15583729442B3F2A62D36A0F41`.
- Test artifact: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`, `7,670,016` bytes, SHA-256 `F0C007E032451FFD04849BE9633EB4DAC37279F619E3616361EC1EB89994D23F`.
- Signing: debug keystore on `D:\MilanTools\android\user-home\debug.keystore`; `apksigner verify --verbose` confirmed v2 and v3 signatures. No production signing key was created or published.
- APK metadata: application ID `com.vuhohaitrieu.milan`, version `0.2.0` / version code `2000`, min SDK `24`, target/compile SDK `37`, native code `arm64-v8a`.
- Size comparison: debug APK `269,320,089` bytes versus signed ARM64 release test APK `7,670,016` bytes. The difference is attributable to debug symbols/debug packaging and ABI/build profile; no security control was disabled to obtain the release size.

### Manifest and offline boundary

- Release manifest contains `android.permission.INTERNET` and the application-scoped non-exported AndroidX startup permission.
- No storage, all-files, location, contacts, SMS, phone, accessibility, device-admin or other sensitive permission was added.
- Release `usesCleartextTraffic` is false. No remote endpoint or telemetry was added. Offline runtime is `NOT RUN` until a phone/emulator test is completed.

### Verification performed in this task

- `npm run tauri android build -- --target aarch64 --split-per-abi --apk --ci`: `PASS`; Tauri/Gradle produced ARM64 release APK.
- `aapt2 dump badging`, `aapt2 dump permissions`: `PASS`; metadata and permissions verified.
- `apksigner verify --verbose`: `PASS`; v2/v3 signatures verified.
- `zipalign -c -P 16 4`: `PASS`.
- `cargo check --target aarch64-linux-android`: `PASS` (previously verified and unchanged by this task).
- `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`, Windows `cargo fmt --check`, `cargo clippy`, `cargo test`: `PASS` (previously verified and re-run where applicable).
- `npm audit --audit-level=moderate`: `PASS`, `found 0 vulnerabilities`, after retrying through the official endpoint with a writable cache at `D:\MilanTools\npm-audit-cache`.
- `adb devices -l`: `NOT RUN` as runtime acceptance; no physical device or emulator is connected.
- APK installation, launch, refresh, navigation, back behavior, pause/resume, offline operation and real-device diagnostics: `NOT RUN`.
- C/D free-space query: `NOT AVAILABLE`; `Get-CimInstance Win32_LogicalDisk` and `fsutil volume diskfree` returned Access denied in the restricted environment. No disk-free value was inferred.

### Handoff and limitations

- Owner handoff file: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`.
- The owner can copy this file to an ARM64 Android phone, open it, allow installation from the selected source if prompted, install Milan and perform the mobile acceptance checklist.
- No commit, push, merge, tag, release, public publication, Windows reinstall or Phase 2 implementation was performed.
- Android Foundation remains pending owner runtime acceptance; it is not marked `COMPLETED`.

## Continuous mobile-first development — Android Device Diagnostics — 2026-12-10

### Implementation

- Extended the shared typed `DeviceSnapshot` contract with Android device information and battery diagnostics.
- Added Android-only `jni`/`ndk-context` bridge to read framework-owned, read-only values from `Build`, `Build.VERSION` and the sticky `ACTION_BATTERY_CHANGED` broadcast.
- New dependencies: `jni 0.21.1` (MIT/Apache-2.0) and `ndk-context 0.1.1` (MIT OR Apache-2.0), both used only for Android target compilation.
- Device fields: manufacturer, brand, model, Android version, API level, supported ABI list and Rust CPU architecture.
- Battery fields: level percentage, charging status, charging source, temperature and voltage.
- Windows keeps the same native behavior and reports Android-only fields as `unavailable`; no fake values are generated.
- Dashboard now displays Device and Battery cards with Vietnamese/English labels, unavailable states and responsive layout.
- No IMEI, serial number, Android ID, advertising ID, phone number, location or sensitive permission was added.

### Verification

- Frontend `npm run lint`, `npm test`, `npm run build`: `PASS`.
- Windows `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test -- --nocapture`: `PASS`.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- Tauri Android release build for ARM64: `PASS`.
- APK manifest, metadata and permission review: `PASS`.
- APK v2/v3 signature verification and `zipalign`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, `found 0 vulnerabilities`, using the writable D: audit cache.
- Android emulator/physical-device runtime and manual acceptance: `DEFERRED` / `NOT RUN` by owner direction.

### Current test artifact

- Path: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`.
- Size: `7,719,168` bytes.
- SHA-256: `2003904D97631F50D857E60BE5DBBC75B2E6F4DB594DEF4033F7C2B9CFB705EC`.
- Application ID: `com.vuhohaitrieu.milan`.
- ABI: `arm64-v8a`; min SDK `24`; target/compile SDK `37`; version `0.2.0` / code `2000`.
- Test signing uses the existing debug keystore on D; no production signing key was created or committed.

### Scope status

- Android Device Diagnostics implementation: `IMPLEMENTED`, automated verification `PASS`, runtime acceptance pending.
- Battery Diagnostics implementation: `IMPLEMENTED`, automated verification `PASS`, runtime acceptance pending.
- Phase 2 Storage Analyzer: not started in this checkpoint; remains the next approved milestone after this diagnostics checkpoint.
- Checkpoint commit: `f914127a47e5aec51a5099c485f7fe693db6ec8a`, message `feat: establish Milan mobile-first Android foundation`.
- Pushed to `origin/feat/android-foundation`. No merge, release or public APK publication was performed.
- GitHub CI was not triggered by the feature-branch push because the current workflow triggers only on `main` pushes and pull requests; no pull request was created in this task.

## Phase 2 Storage Analyzer & CI checkpoint — 2026-12-10

### Baseline and implementation

- Baseline branch: `feat/android-foundation`, working tree was clean before this task, origin points to the Milan GitHub repository.
- Added shared serializable scan contracts: opaque `ScanScope`, `ScanRequest`, `ScanProgress`, `ScanEntry`, `ScanResult`, `ScanStatus` and `ScanJob`.
- Added read-only storage lifecycle commands: capability query, scope registration, start, status query and cancellation.
- Windows traversal uses the standard library, an explicit canonical directory scope, a bounded stack, top-N limits, bounded error retention, saturating byte aggregation and cooperative cancellation. Symlinks are skipped and permission/metadata errors become partial-result diagnostics.
- Added a frontend Storage Analyzer panel with real scan results, progress counters, cancellation, partial-result and error states. No cleaner or mutation action was added.
- Android rejects filesystem paths at the storage boundary. SAF picker/ContentResolver traversal remains `PARTIAL` and requires a native Android implementation plus runtime verification; no broad storage permission was added.

### CI

- Updated `.github/workflows/ci.yml` to run on `main`, `feat/**` and pull requests.
- Added concurrency cancellation and an Android static check/build job for `aarch64-linux-android`. No Android emulator or real-device runtime is claimed by CI.
- Draft PR creation and CI execution remain pending the post-change push; no merge, release, tag or publication was performed in this checkpoint.

### Verification in this checkpoint

- `npm run lint`: `PASS`.
- `npm test`: `PASS`, 2 files / 3 tests.
- `npm run build`: `PASS`.
- `cargo fmt`: `PASS` (run with the D: toolchain).
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- Windows `cargo test --all-targets`: `PASS`, 3 tests.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- Android emulator and real-device storage acceptance: `NOT RUN`; no device/emulator was connected.
- Performance measurements on a large fixture, Android SAF runtime, and Windows packaged runtime: `NOT RUN` in this checkpoint.

### Local artifacts

- Android ARM64 unsigned APK: `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release-unsigned.apk`, `7,706,769` bytes, SHA-256 `E6E2D2C4DD66F8E67E38177ED9F5127AE885F199D807F187BB4962ADD56B34C5`.
- Windows production executable: `src-tauri/target/release/milan.exe`, `4,586,496` bytes, SHA-256 `9A3B21E31D3ED7D616441C96291F3AEF5101502D59AE25EEEAB1374972D1244C`; Tauri production compilation `PASS`.
- Windows NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, `1,508,921` bytes, SHA-256 `5A8E5F1BCEA1D41C1792961E650E43D9AE8894AAFAA425E20D74A224A953F8C4`; build `PASS`, not installed or published.
- Windows MSI bundling: `FAIL` in WiX `light.exe` with `LGHT0001` filename/volume syntax error; the executable itself was already built successfully. The NSIS path is the verified installer path for this checkpoint.

### Known limits and next task

- The current UI still accepts a user-entered Windows directory path; the backend canonicalizes and validates it before creating an opaque scope. A native folder picker should replace this input before release acceptance.
- Android Storage Access Framework picker and provider traversal must be implemented before P2-002/P2-006 can be marked complete.
- Next task: implement the Android SAF scope adapter and add provider/fixture tests, then create/reuse a Draft PR and verify CI.

### Git checkpoint after implementation

- Commit: `90f1195b263e1b38bfb7d003ec7d0445c620f564` (`feat: implement Phase 2 read-only storage analyzer`).
- Push: `PASS` to `origin/feat/android-foundation`.
- GitHub Actions: `NOT VERIFIED` from this environment because GitHub web/API access was unavailable after push. Do not treat this as CI PASS.
- Draft PR: not created; GitHub CLI is not installed. Manual URL: `https://github.com/VuHoHaiTrieu/Milan/compare/main...feat/android-foundation?expand=1&title=Phase%202%20Storage%20Analyzer`.

## Phase 2 Android SAF implementation checkpoint - 2026-12-10

### Implementation status

- Android Storage Access Framework is now implemented for the approved read-only scope: `ACTION_OPEN_DOCUMENT_TREE`, persisted read permission, opaque `content://` scope, cancellation request, and activity-result polling.
- Traversal uses `ContentResolver` and `DocumentsContract` metadata only. Milan does not convert the URI to a filesystem path, request broad storage permission, read file contents, upload data, or mutate provider state.
- Provider results are mapped to the shared typed scan lifecycle with progress, bounded top-N files/directories, unknown sizes, duplicate document protection, partial results and bounded errors.
- Windows behavior remains the existing canonical, read-only adapter. Android filesystem paths are rejected at the backend boundary.
- Android cancellation is cooperative: it is checked between provider operations and cannot interrupt a provider call that is blocked by the OS/provider.

### Verification

- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS (2 files, 3 tests).
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS, 0 vulnerabilities (previously verified).
- Windows `cargo fmt --check`: PASS.
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- Windows `cargo test --all-targets`: PASS (3 passed, 0 failed).
- Android `cargo check --target aarch64-linux-android`: PASS.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: PASS.
- Tauri Android ARM64 release build: PASS; Gradle 9.9.2 downloaded to a D: cache. Kotlin daemon emitted a Windows filename-syntax error and Gradle completed with the fallback compiler.
- APK `apksigner verify --verbose`: PASS (v2/v3); `zipalign`: PASS.
- Android device/emulator runtime, SAF provider traversal, picker cancellation and manual acceptance: NOT RUN; no device/emulator was connected.
- GitHub Actions: NOT VERIFIED from this environment; GitHub web/API access is unavailable.

### Current Phase 2 test artifact

- Path: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`.
- Size: `7,809,280` bytes.
- SHA-256: `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.
- Application ID: `com.vuhohaitrieu.milan`; ABI: `arm64-v8a`; min SDK: `24`; target/compile SDK: `37`; version: `0.2.0` / code `2000`.
- The artifact uses the existing Android debug keystore for local testing only. It is not a production release and is not tracked by Git.

### Security and acceptance

- Manifest review remains PASS: only the existing `INTERNET` and AndroidX-generated non-exported startup permission are present; no storage/all-files permission was added. Cleartext traffic remains disabled by configuration.
- No telemetry, cloud endpoint, generic shell executor, cleaner, deletion, mutation or Phase 3 source was added.
- Phase 2 implementation status: `IMPLEMENTED_STATIC`; Phase 2 acceptance status: `DEFERRED` until owner device/emulator runtime verification and CI evidence are available.
- The earlier Windows MSI WiX `LGHT0001` issue remains a known packaging limitation; NSIS is the verified Windows installer path.

### Environment limitation

- The existing `D:\MilanTools\gradle-home` cache could not be opened by this execution context. A project-local `D:\io\TroLyThietBi\Milan\.gradle-home` cache was used instead and is excluded by `.gitignore`; no ACL or Administrator change was made.
