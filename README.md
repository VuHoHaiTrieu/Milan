# Milan
## Phase 2 Android SAF implementation

The Android read-only storage analyzer uses `ACTION_OPEN_DOCUMENT_TREE`, persisted read-only URI access, and `ContentResolver`/`DocumentsContract` metadata traversal. The URI remains opaque and is never converted to a filesystem path. Milan does not request broad storage permission, read file contents, upload data, or mutate files.

Current ARM64 test APK: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`.

SHA-256: `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.

Automated checks and APK build pass. Physical-device/emulator runtime acceptance and GitHub Actions verification remain pending. The APK is debug-signed for local testing only.
Nền tảng quản lý thiết bị miễn phí, local-first. Phase 0 hiện có app shell Tauri chạy trên Windows; các tính năng quản lý thiết bị chưa được triển khai.
## Bắt đầu
Windows: cần Git, Node.js/npm, Rust stable/Cargo, MSVC C++ Build Tools/Windows SDK và WebView2. Các lệnh phát triển hiện tại:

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
$env:TEMP = 'D:\MilanTools\temp'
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

Phase 2 đang được triển khai theo hướng mobile-first và read-only. Windows hiện có typed scan lifecycle, opaque scope registration, bounded traversal, cancellation, partial-result reporting và bỏ qua symbolic links. Android không nhận filesystem path; Storage Access Framework picker/ContentResolver runtime vẫn là phần cần hoàn thiện và xác minh trên thiết bị. Không có chức năng xóa, sửa, di chuyển hoặc upload dữ liệu.


## Bắt đầu nhanh
Đọc [START_HERE.md](START_HERE.md). Website công khai dự kiến qua GitHub Pages, installer qua GitHub Releases. Xem [WEBSITE_AND_GITHUB_PAGES.md](docs/WEBSITE_AND_GITHUB_PAGES.md). Chưa có URL hoặc bản phát hành chính thức. Không chạy lệnh build dự kiến khi chưa scaffold.
