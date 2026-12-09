# Kiến trúc hệ thống
Đề xuất: modular monolith, Windows-first, Tauri 2 + Rust stable + React/TypeScript strict/Vite. Tailwind, shadcn/ui, i18next, Recharts, Zustand khi cần. SQLite chỉ khi cần persistence. Không cloud bắt buộc.
## Biên và phụ thuộc
UI → typed IPC → application/use cases → domain + safety policy → ports; platform adapters triển khai ports. Composition root nối dependencies. Domain không phụ thuộc Tauri/SQLite. UI không truy cập shell hoặc filesystem trực tiếp. Module giao tiếp qua use case/DTO, không đọc bảng của nhau tùy ý.
## Hợp đồng IPC đề xuất
`get_capabilities`, `get_system_snapshot`, `start_scan(scope)`, `cancel_job(job_id)`, `get_job_result(job_id)`, `preview_action(action)`, `approve_plan(plan_id)`, `execute_plan(approval_id)`, `restore_operation(id)`. Đây là thiết kế, chưa có API chạy thật. DTO có version, validation backend, lỗi typed (permission_denied, unsupported, stale_plan, cancelled, partial_failure). Events job_progress/job_finished có job_id và sequence; UI có thể truy vấn lại snapshot. Không gửi toàn bộ cây tệp qua một event.
## Luồng mutation
Discovery → immutable plan → policy check → UI confirmation → approval một lần, có hạn → revalidate identity/scope → execute → journal → result/restore. Backend không tin đường dẫn hoặc risk do UI/model cung cấp. Fail closed nếu không thể chống race.
## Persistence
SQLite local: settings(key,value), jobs(id,type,status,created_at), operations(id,plan_id,status,time), operation_items(id,operation_id,status,restore_ref), schema_migrations(version). Scan index tùy nhu cầu, có TTL. Không lưu nội dung tệp hoặc secret. Transaction cho metadata; journal trước thao tác filesystem, reconcile sau crash; không giả định DB transaction rollback được filesystem. Approval chỉ giữ trong phiên, hết hạn khi restart. Migration có test và backup phù hợp.
## Cấu trúc và runtime
Xem REPOSITORY_STRUCTURE.md. Worker pool giới hạn, cancellation cooperative, batch kết quả, pagination. sysinfo/API native, walkdir khi phù hợp, BLAKE3 cho ứng viên trùng. Không thêm Tokio hay crate khác nếu chưa cần. Capability adapter riêng từng OS; unsupported là kết quả rõ ràng.


## Website boundary
website/ là static site độc lập, không kết nối IPC hoặc database local, không có backend. GitHub Pages phục vụ nội dung; Releases phục vụ installer. Tauri chỉ load UI local đã đóng gói. Xem WEBSITE_AND_GITHUB_PAGES.md và REPOSITORY_STRUCTURE.md.
