# Kế hoạch phát triển
Mỗi phase cần chủ dự án duyệt, test thực tế và cập nhật PROJECT_STATUS.md. Không ước lượng thời gian khi chưa biết môi trường.
| Phase | Công việc | Gate |
|---|---|---|
| P0 | Kiểm tra toolchain, Git, scaffold, CI/lint/test, app shell | Build và launch thật trên Windows |
| P1 | Dashboard, settings, VI/EN, metrics | R01/R08, dữ liệu thật, unavailable |
| P2 | Scan read-only, job lifecycle, tệp lớn | R02/R03, fixture link/permission/cancel |
| P3 | Rule scanner, policy, preview, journal | R04, test deny/expired/race; chưa mutation thật |
| P4 | Recoverable cleanup và restore | R05/R06, VM test, crash/partial failure, review độc lập trước release |
| P5 | Trợ lý rule-based, báo cáo duplicate | R07, injection/ambiguity/approval tests |
| P6 | App/process manager, Android feasibility | ADR và threat model riêng trước triển khai |
| P7 | Local AI, automation, OS khác | Chỉ khi có capability, benchmark và approval |
## Nhiệm vụ đầu tiên
Kiểm tra git/node/npm/rust/cargo/MSVC/WebView2; báo thiếu, không tự cài system tools. Đọc repo, lập kế hoạch scaffold, xin duyệt. Chỉ P0. Không tạo module rỗng hàng loạt. Mỗi task nhỏ có ID, acceptance, test, diff review, status.


## Luồng website độc lập
W0: sau duyệt, xây website tĩnh local và kiểm thử R09. W1: duyệt public/license, kiểm tra secrets, cấu hình Pages, deploy và kiểm tra URL. Không cần đợi P4 để công bố tài liệu trung thực; không công bố binary chưa qua gate. Xem WEBSITE_AND_GITHUB_PAGES.md.
