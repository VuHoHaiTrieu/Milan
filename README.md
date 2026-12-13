# Milan
## Phase 2 Android SAF implementation

UI hiện tại theo hướng Milan Device Atlas và dùng Atlas Core làm master icon.
Các số liệu hiển thị trong ứng dụng luôn lấy từ backend typed read-only; ảnh
tham chiếu trong `docs/design-reference/` không được nhúng làm dữ liệu runtime.

The Android read-only storage analyzer uses `ACTION_OPEN_DOCUMENT_TREE`, persisted read-only URI access, and `ContentResolver`/`DocumentsContract` metadata traversal. The URI remains opaque and is never converted to a filesystem path. Milan does not request broad storage permission, read file contents, upload data, or mutate files.

Current ARM64 test APK: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`.

SHA-256: `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.

**Acceptance review — 2026-12-10: Phase 2 is NOT ACCEPTED.** The prior local APK build succeeded, but this does not prove runtime acceptance. GitHub Actions [run 48380028206](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48380028206) for commit `33d73520afc76f116fcebfb4f7f8ce3859898318` completed with failure: Windows checks passed; Android SDK setup failed and Android compilation/build steps were skipped. Device/emulator runtime is NOT RUN.

Remediation on 2026-12-10 adds bounded traversal/jobs, live progress, per-job cancellation, explicit SAF failures, Windows handle-based scope checks and regression fixtures. Windows symbolic-link creation now passes with Developer Mode; Android device/emulator runtime and a new APK build are NOT RUN. See the latest remediation matrix in [PROJECT_STATUS.md](docs/PROJECT_STATUS.md). The APK above is the unchanged, debug-signed checkpoint and **does not contain these source fixes**. Phase 2 remains NOT ACCEPTED.

The remediation checkpoint was pushed as `e4389e5c184a0e77b85e227b143c296e71e33781`, followed by CI package-ID fix `7c4ab08452f004624f2bb7667aabf9809889ed31`. The latest [GitHub Actions run 48507404036](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48507404036) passes Windows checks and Android SDK/dependency/Rust checks, but the Android ARM64 APK build fails; the job log is required before diagnosing Gradle/Tauri.

### Remediation checks using existing tools on D:

```powershell
# Process-only environment; no registry or global environment changes.
. ./scripts/Use-MilanDevEnvironment.ps1
npm run lint
npm run typecheck
npm test
npm run build
npm audit --audit-level=moderate
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --offline --locked --all-targets --all-features -j 1 -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --offline --locked -j 1
./scripts/Test-WindowsConfinement.ps1
./scripts/Test-SafCore.ps1 -CompileActivity
```

The environment helper uses existing local D: directories, `.cargo-target` for new Rust output and `.gradle-home` for existing project Gradle caches. It does not move or delete anything. Heavy native packaging is deferred while C: has approximately 1 GiB free. Do not overwrite checkpoint artifacts; after approval and sufficient capacity, use Tauri packaging, not a subsequent `cargo build --release`.

The Windows helper creates a private temporary junction fixture on D: and runs it explicitly. Its symbolic-link test currently fails at fixture creation without the necessary existing Windows privilege; do not elevate or skip it to claim acceptance. The JVM helper uses cached Kotlin/Android classes and preverified JUnit 4.13.2/Hamcrest 1.3 jars in `D:\MilanTools\downloads\phase2-test-jars`. It tests the SAF metadata seam and optionally compiles the real activity, **not** Android instrumentation, an APK or runtime. Missing caches are reported, not installed automatically.

Nền tảng quản lý thiết bị miễn phí, local-first. Phase 0/1 Windows đã hoàn thành theo hồ sơ nghiệm thu; Android Foundation và Phase 2 chưa được nghiệm thu runtime. Không có chức năng cleanup hoặc mutation.
## Bắt đầu
Windows: cần Git, Node.js/npm, Rust stable/Cargo, MSVC C++ Build Tools/Windows SDK và WebView2. Các lệnh phát triển hiện tại:

Lệnh native chính thức cho development là:

```powershell
npm run milan
```

Lệnh này nạp môi trường D:, kiểm tra toolchain và cổng 1420 rồi chạy Tauri
development mode với Rust backend thật. Nó không fallback sang browser và không
tự dừng process khác. Dùng `npm run dev` riêng cho browser visual preview; preview
không có native IPC.

Launcher tự động tìm `D:\MilanTools` khi layout phát triển hợp lệ. Có thể cấu hình
root khác bằng biến môi trường process-only `MILAN_TOOLS_ROOT`, hoặc bằng file máy
cục bộ ngoài Git `%LOCALAPPDATA%\Milan\dev-environment.json`:

```json
{"toolsRoot":"D:\\MilanTools"}
```

Kiểm tra fresh session mà không mở cửa sổ:

```powershell
npm run milan -- -ValidateOnly
```

Nếu root explicit không hợp lệ, launcher dừng với lỗi actionable thay vì fallback
im lặng. `npm run milan` không thay đổi environment hệ thống và không dùng
`ExecutionPolicy Bypass`; các cache/build output hợp lệ vẫn nằm trên ổ D.

```powershell
# Mở terminal mới sau khi đã cấu hình toolchain; các đường dẫn này ưu tiên ổ D
$env:CARGO_HOME = 'D:\MilanTools\cargo-home'
$env:RUSTUP_HOME = 'D:\MilanTools\rustup'
$env:Path = 'D:\MilanTools\cargo-home\bin;D:\BuildTools\Common7\Tools;D:\Node;' + $env:Path

npm ci
npm run tauri dev
```

### Android Foundation

Android Foundation hiện được xây dựng trên branch `feat/android-foundation`. Toolchain local dùng JDK 21, Android SDK/NDK và Gradle cache trên `D:\MilanTools`; không cần Android Studio hoặc emulator cho bước build APK.

```powershell
$env:JAVA_HOME = 'D:\JDK 21'
$env:ANDROID_HOME = 'D:\MilanTools\android\sdk'
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
$env:NDK_HOME = 'D:\MilanTools\android\sdk\ndk\28.1.13356709'
$env:GRADLE_USER_HOME = 'D:\MilanTools\gradle-home'
$env:TEMP = 'D:\io\TroLyThietBi\Milan\.milan-test-temp'
$env:TMP = $env:TEMP

npm run tauri android build -- --debug --apk --target aarch64
```

APK debug ARM64 được tạo tại `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`. APK này dùng debug signing để nghiệm thu nội bộ, chưa phải release artifact và chưa được cài tự động lên thiết bị.

### Mobile-first Android test artifact

Android là nền tảng ưu tiên hiện tại; Windows vẫn được duy trì. Bản APK ARM64 release thử nghiệm đã ký bằng debug keystore trên ổ D và có thể lấy trực tiếp tại:

`D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`

Artifact này có version `0.2.0`, min SDK `24`, target/compile SDK `37`, chỉ chứa ABI `arm64-v8a`, kích thước `7,719,168` bytes và SHA-256 `2003904D97631F50D857E60BE5DBBC75B2E6F4DB594DEF4033F7C2B9CFB705EC`. Bản này bao gồm Android Device/Battery Diagnostics native bridge. Đây là bản thử nghiệm, không phải production release; chưa publish và chưa được xác nhận runtime trên thiết bị thật.

Quy trình nghiệm thu không cần Android SDK, ADB, USB debugging, Vite hoặc máy tính: chép APK sang điện thoại, mở file, cho phép cài từ nguồn này nếu Android hỏi, cài Milan rồi mở ứng dụng. Kiểm tra chi tiết và giới hạn được ghi trong `docs/PROJECT_STATUS.md`.

## Phase 1 device diagnostics — 0.2.0

Phase 1 (`0.2.0`) reads operating-system, CPU, memory, storage and Windows DXGI GPU adapter information locally through a typed Tauri IPC command. GPU usage remains explicitly unavailable because the current DXGI description query does not provide a safe usage counter. The dashboard refreshes at a bounded five-second interval and never performs mutations, telemetry or remote requests.

Phase 1 implementation is complete and has passed the local regression checks and GitHub Actions workflow on Windows. The baseline commit is `cac4e8b47b545eb4b79b2e6ae90817c5be0d29fb`. Installation, upgrade and uninstall are separate release-operations checks; they are not represented as passed here unless manually verified.

Storage uses binary IEC units (`KiB`, `MiB`, `GiB`, `TiB`). A drive is marked nearly full at 85% or more used capacity; the threshold is documented and covered by frontend tests. The warning includes text and an icon, not color alone.

For a release build, use the Tauri production command below and do not run a Cargo release build afterward, because that can overwrite the Tauri production artifact:

```powershell
npm run tauri build -- --bundles nsis --ci --no-sign
```

Kiểm tra chất lượng và build:

```powershell
npm run lint
npm run typecheck
npm test
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Để tạo release Windows, dùng `npm run tauri build -- --bundles nsis --ci --no-sign`. Không chạy `cargo build --release` sau lệnh này vì có thể ghi đè executable production bằng binary chưa được Tauri đóng gói frontend.

Installer Windows chưa được phát hành công khai; bản build local và giới hạn nghiệm thu được ghi trong `docs/PROJECT_STATUS.md`.
## Tài liệu
- [PROJECT_REQUIREMENTS.md](docs/PROJECT_REQUIREMENTS.md)
- [SYSTEM_ARCHITECTURE.md](docs/SYSTEM_ARCHITECTURE.md)
- [DEVELOPMENT_PLAN.md](docs/DEVELOPMENT_PLAN.md)
- [AI_ACTION_POLICY.md](docs/AI_ACTION_POLICY.md)
- [PLATFORM_SUPPORT.md](docs/PLATFORM_SUPPORT.md)
- [UI_UX_GUIDELINES.md](docs/UI_UX_GUIDELINES.md)
- [UI_UX_DESIGN_SYSTEM.md](docs/UI_UX_DESIGN_SYSTEM.md)
- [CODING_STANDARDS.md](docs/CODING_STANDARDS.md)
- [TESTING_STRATEGY.md](docs/TESTING_STRATEGY.md)
- [PROJECT_STATUS.md](docs/PROJECT_STATUS.md)
- [ARCHITECTURE_DECISIONS.md](docs/ARCHITECTURE_DECISIONS.md)
- [RELEASE_POLICY.md](docs/RELEASE_POLICY.md)
- [REPOSITORY_STRUCTURE.md](docs/REPOSITORY_STRUCTURE.md)
- [Security](SECURITY.md)
- [Contributing](CONTRIBUTING.md)

License Apache-2.0 đề xuất, chưa phê duyệt. Không có binary/release công khai; APK thử nghiệm cục bộ không được publish.

## Phase 2 Storage Analyzer checkpoint

Phase 2 đang được triển khai theo hướng mobile-first và read-only. Windows có typed scan lifecycle và opaque scope registration; Android có mã SAF picker/ContentResolver và không nhận filesystem path. Không được coi giới hạn bộ nhớ, tiến độ trực tiếp, cancellation, xử lý quyền hoặc chống link/race là đã đạt chỉ vì build thành công. Các lỗi và test còn thiếu được ghi trong biên bản review mới nhất; không có chức năng xóa, sửa, di chuyển hoặc upload dữ liệu.


## Bắt đầu nhanh
Đọc [START_HERE.md](START_HERE.md) cùng trạng thái mới nhất trong [PROJECT_STATUS.md](docs/PROJECT_STATUS.md); phần onboarding documentation-only là lịch sử. Website công khai dự kiến qua GitHub Pages, installer qua GitHub Releases. Xem [WEBSITE_AND_GITHUB_PAGES.md](docs/WEBSITE_AND_GITHUB_PAGES.md). Chưa có bản phát hành chính thức.
