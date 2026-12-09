# Milan — Cấu trúc repository chuẩn

Baseline v0.2. Một repository, một ứng dụng desktop, một website tĩnh độc lập. Không tạo monorepo nhiều package khi chưa cần. Các đường dẫn dưới đây là đích thiết kế, không phải mã đã tồn tại.

## P0: cấu trúc tối thiểu sau scaffold
```text
Milan/
├── AGENTS.md
├── README.md
├── SECURITY.md
├── CONTRIBUTING.md
├── docs/                       # toàn bộ tài liệu thiết kế hiện có
├── src/                        # React scaffold
├── src-tauri/                  # Tauri scaffold
├── package.json
├── package-lock.json
├── tsconfig.json
├── vite.config.ts
├── .gitignore
└── .github/workflows/ci.yml    # khi kiểm tra local đã chạy
```
Website được tạo trong nhiệm vụ W0 riêng, không cản P0.

## Cấu trúc mục tiêu
```text
Milan/
├── AGENTS.md
├── README.md
├── SECURITY.md
├── CONTRIBUTING.md
├── LICENSE                    # sau duyệt
├── CHANGELOG.md
├── .gitignore
├── .editorconfig
├── .github/
│   ├── workflows/
│   │   ├── ci.yml
│   │   ├── pages.yml
│   │   └── release.yml
│   └── ISSUE_TEMPLATE/
├── docs/                      # tài liệu kỹ thuật, không phải web root
├── website/                   # GitHub Pages, HTML/CSS/JS tĩnh
│   ├── index.html
│   ├── download/index.html
│   ├── guide/index.html
│   ├── privacy/index.html
│   ├── assets/
│   │   ├── css/site.css
│   │   ├── js/site.js
│   │   └── images/
│   └── .nojekyll
├── src/
│   ├── main.tsx
│   ├── app/                   # shell, routes, providers
│   ├── components/ui/         # primitives dùng chung
│   ├── features/
│   │   ├── dashboard/
│   │   ├── system-info/
│   │   ├── resource-monitor/
│   │   ├── disk-analyzer/
│   │   ├── cleaner/
│   │   ├── history/
│   │   ├── settings/
│   │   ├── duplicate-finder/  # P5
│   │   ├── assistant/         # P5
│   │   ├── app-manager/       # P6+
│   │   ├── process-manager/   # P6+
│   │   └── device-manager/    # tương lai
│   ├── lib/ipc/               # typed client, DTO, errors
│   ├── i18n/locales/{vi,en}/
│   ├── styles/
│   └── assets/
├── src-tauri/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   ├── build.rs
│   ├── tauri.conf.json
│   ├── capabilities/
│   ├── icons/
│   ├── migrations/            # SQLite khi cần
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs             # composition root
│   │   ├── commands/          # IPC boundary, DTO validation
│   │   ├── application/
│   │   │   ├── jobs/          # progress, cancellation
│   │   │   └── actions/       # registry, orchestration
│   │   ├── domain/            # shared types, errors, ports
│   │   ├── modules/
│   │   │   ├── system_info/
│   │   │   ├── resource_monitor/
│   │   │   ├── disk_analyzer/
│   │   │   ├── cleaner/
│   │   │   ├── recovery/
│   │   │   ├── settings/
│   │   │   ├── duplicate_finder/
│   │   │   ├── assistant/
│   │   │   ├── app_manager/
│   │   │   ├── process_manager/
│   │   │   └── device_manager/
│   │   ├── safety/            # policy, plan, approval, scope
│   │   ├── platform/          # windows; other OS after ADR
│   │   └── infrastructure/    # database, logging, optional AI
│   └── tests/                 # Rust integration/security fixtures
├── tests/                     # UI integration/e2e, synthetic fixtures
├── scripts/                   # repeatable development tasks
├── package.json
├── package-lock.json
├── tsconfig.json
└── vite.config.ts
```

## Quy tắc đặt mã
- Một feature frontend có components/, hooks/, api.ts, types.ts, tests khi thực sự cần; không tạo tất cả mặc định. IPC transport chung ở lib/ipc; không gọi native tùy ý từ component.
- Module Rust có mod.rs, model.rs, service.rs, tests khi cần; use case riêng feature nằm trong module, application chỉ điều phối liên module. Không nhân đôi nghiệp vụ trong domain và modules.
- commands → application/modules → domain ports; safety là cổng bắt buộc trước mutation. Adapter platform/infrastructure triển khai ports; chỉ composition root nối concrete adapters. Domain không import Tauri, SQLite hay UI. Không phụ thuộc vòng.
- Ví dụ disk analyzer: src/features/disk-analyzer/api.ts → commands/storage.rs → modules/disk_analyzer/service.rs → domain port → platform/windows. Tên file cụ thể có thể tinh chỉnh trong task, ghi ADR nếu thay đổi boundary.
- Mọi mutation native chỉ qua executor được kiểm soát; không cung cấp generic delete/shell IPC. Website không import native code, không chứa IPC bridge.
- Rust integration tests ở src-tauri/tests; UI tests ở tests/ hoặc cạnh feature; fixture không chứa dữ liệu thật. Không commit target, dist, node_modules, DB, log, quarantine, secrets.
- Runtime data ở app-data OS; website chỉ xuất bản website/. Mobile native project/adapter riêng sau nghiên cứu quyền và ADR, không tạo placeholder. Không tạo file/thư mục rỗng chỉ để giống cây mục tiêu.

