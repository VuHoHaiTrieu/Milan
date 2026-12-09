# Bắt đầu Milan với Codex
Bộ tài liệu v0.2, chưa có mã nguồn ứng dụng. Giải nén, mở chính thư mục Milan (chứa AGENTS.md) bằng Codex. Nếu đã có repository, so sánh diff và hợp nhất tài liệu, không ghi đè code hoặc lịch sử Git.

## Prompt lần đầu
```text
Đọc AGENTS.md và toàn bộ tài liệu Milan trong docs/, README.md, SECURITY.md, CONTRIBUTING.md. Kiểm tra tính nhất quán, Git và môi trường Windows (Git, Node/npm, Rust/Cargo, MSVC/SDK, WebView2). Chỉ lập kế hoạch P0, liệt kê thiếu sót, tiêu chí nghiệm thu và file dự kiến tạo. Không sửa code, cài đặt, nâng quyền, push hoặc deploy. Chờ tôi duyệt. Báo cáo tiếng Việt.
```
## Prompt tiếp tục
```text
Tiếp tục Milan theo AGENTS.md. Đọc docs/PROJECT_STATUS.md, DEVELOPMENT_PLAN.md và tài liệu liên quan, kiểm tra Git/diff. Đề xuất task nhỏ tiếp theo, chờ duyệt; sau khi duyệt triển khai, kiểm thử thực tế và cập nhật trạng thái. Không tự chuyển phase hoặc publish.
```
## Quy trình
Mỗi task có ID, phạm vi, acceptance, test và handoff. Không cần dán lại 18 file mỗi phiên. AGENTS.md hướng dẫn agent, không phải sandbox; quyền thực thi vẫn do Codex và hệ điều hành kiểm soát. Nếu Codex cloud không có Windows, ghi blocked cho native build/test và chạy trên máy Windows trước khi nghiệm thu.

