# Nhật ký quyết định (ADR)
Tất cả mục dưới đây là đề xuất chờ chủ dự án duyệt.
| ID | Quyết định | Lý do / đánh đổi |
|---|---|---|
| ADR-001 | Tauri 2/Rust/React | Native hiệu năng tốt; Rust khó hơn, cần MSVC/WebView2 |
| ADR-002 | Modular monolith | Ít vận hành; cần kỷ luật module |
| ADR-003 | Windows-first | Khả năng hệ thống tốt; mobile không parity |
| ADR-004 | Local-first, SQLite khi cần | Không server; không đồng bộ mặc định |
| ADR-005 | Typed actions + policy | Giảm quyền AI; hạn chế lệnh tự do |
| ADR-006 | Recoverable cleanup | An toàn hơn; không luôn giải phóng dung lượng |
| ADR-007 | Apache-2.0 đề xuất | Permissive; cần duyệt license và notices |
Mỗi ADR mới: ID, date, status, context, alternatives, decision, consequences, security/cost, approval. Không sửa lịch sử để che thay đổi; supersede ADR cũ.


## Bổ sung v0.2
- ADR-008 (confirmed requirement): tên Milan, website công khai GitHub Pages.
- ADR-009 (proposed implementation): website/ HTML/CSS/JS tĩnh, Pages Actions, Releases cho binary; tách native boundary. Không cần hosting riêng; cần chủ dự án duyệt trước triển khai/publish.
