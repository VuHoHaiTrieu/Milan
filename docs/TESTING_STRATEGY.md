# Kiểm thử
Unit: domain, rule matching, policy, intent, DTO validation. Integration: temp fixtures, SQLite migrations, journal/reconcile, platform adapters. UI: Vitest, Playwright cho web UI mock IPC; desktop native smoke riêng trên Windows, không coi web test là native E2E.
## Ma trận bắt buộc trước cleanup
Denied path, traversal, symlink/junction/reparse point, đổi file giữa preview/execution, hard link, sparse/compressed file, Unicode/long path, locked file, cloud placeholder, disk full, cancel, crash giữa journal và mutation, approval replay/expiry, restore collision, partial failure. Test trên fixture/VM disposable, không file thật. Nếu race không thể kiểm soát thì feature bị chặn.
## Gate
P0 thiết lập lệnh test thực tế; CI chạy lint/typecheck/unit/build trên runner phù hợp. P4 cần VM smoke, review security và recovery. Benchmark scan trên tập nhỏ/lớn, CPU/RAM/latency/cancel, ghi cấu hình và kết quả; không bịa số. Test không chạy phải ghi NOT RUN và lý do. Không release nếu có lỗi mất dữ liệu hoặc bypass quyền.


## Website
Kiểm tra relative links tại /milan/, responsive, keyboard, nội dung download trung thực, không secret/network ngoài dự kiến. W1 kiểm tra URL deploy thật. Website test không chứng minh native safety.
