# Milan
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

License Apache-2.0 đề xuất, chưa phê duyệt. Không có binary/release.


## Bắt đầu nhanh
Đọc [START_HERE.md](START_HERE.md). Website công khai dự kiến qua GitHub Pages, installer qua GitHub Releases. Xem [WEBSITE_AND_GITHUB_PAGES.md](docs/WEBSITE_AND_GITHUB_PAGES.md). Chưa có URL hoặc bản phát hành chính thức. Không chạy lệnh build dự kiến khi chưa scaffold.
