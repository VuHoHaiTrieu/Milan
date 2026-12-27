# Kế hoạch phát triển

Máy Windows của dự án chạy các tác vụ phát triển qua [chính sách ổ D và Drive C Protection Guard](DRIVE_D_DEVELOPMENT.md).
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

## Android Foundation track
Android Foundation là track được chủ dự án phê duyệt để chuyển Milan sang định hướng mobile-first, không phải Phase 2 và không thay thế các phase sản phẩm hiện hành. A0–A6 bao gồm toolchain trên ổ D, Tauri Android project, shared typed IPC/platform boundary, read-only diagnostics trong capability Android, mobile UI adaptation, APK build và regression/security review. Gate cuối chỉ đạt khi artifact được xác minh và runtime Android được nghiệm thu trên thiết bị thật hoặc emulator; compile/build không thay thế runtime acceptance. Không triển khai cleaner, mutation, remote management, AI hoặc iOS trong track này.

## Universal Device Agent V11

V11 mở rộng roadmap theo task có quan sát, phê duyệt, thực thi, hậu kiểm và khả năng dừng. Phase 2–7 và các gate Android Foundation tiếp tục được nghiệm thu theo phạm vi riêng.

1. Hoàn thiện luồng cục bộ có thể thử ngay. Đọc native audio, foreground của Milan, timer có consent và cặp đọc theo kết quả nguồn. Ghi receipt cho từng bước và giữ profile D theo cấu hình Windows.
2. Trên VM có snapshot, thêm target resolver tin cậy và activation theo từng đích có phép. Sau đó thử semantic control ở một cửa sổ fixture phù hợp. Đo wrong target, drift, dialog, cancellation và hậu điều kiện trước khi mở scope.
3. Trên Android đã chỉ định, nghiệm thu audio, timer, SAF và UX. Mở rộng official Intent theo từng effect có phép. Device bridge, quyền quan sát và scheduler được đánh giá theo giới hạn nền tảng.
4. Bổ sung whole-scope metadata search, reminder và automation draft typed. App integration, visual perception và voice có benchmark và scope riêng. Cleanup/restore production tiếp tục đợi P3/P4 và review độc lập.

[Hồ sơ và 18 workstreams](V11_UNIVERSAL_DEVICE_AGENT.md) · [Ma trận V11](UNIVERSAL_CAPABILITY_MATRIX.md)

V11 Advanced ưu tiên nghiệm thu hai pilot Windows theo [ADR](V11_HOST_ACCEPTANCE_ADR.md) và đối chiếu lựa chọn Qwen với read-back trên cửa sổ ghi chú. Resolver app tổng quát, primitive UI bổ sung, Android runtime và automation nền có gate nghiệm thu riêng. Android đọc thêm phạm vi và khả năng điều chỉnh âm lượng media. Gói ký thử vẫn cần chạy trên thiết bị.

Nhánh Visual Use khảo sát Windows Graphics Capture bằng picker hệ thống, kết hợp OCR cục bộ theo ngôn ngữ Windows đã cài. Một phiên thử nên chỉ lấy khung hình trong RAM từ cửa sổ đã chọn, kiểm kích thước/DPI và bỏ khung khi cửa sổ đổi. OCR chỉ tạo ứng viên vùng có thể quan sát. Điều khiển tọa độ cần gate riêng và read-back độc lập. Đo thời gian OCR VI/EN, tỷ lệ nhận sai và bộ nhớ trước khi chọn runtime. Qwen hiện tại chỉ nhận văn bản có cấu trúc. Android MediaProjection cần consent từng phiên và giữ gate thiết bị. [Windows Graphics Capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture) · [Windows OCR](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine) · [Android MediaProjection](https://developer.android.com/media/grow/media-projection)

Nhánh Android đặt hẹn giờ hệ thống sẽ dùng intent và phân biệt mở Clock, yêu cầu tạo timer và đọc xác nhận. `ACTION_SET_TIMER` cần `SET_ALARM` và có thể bắt đầu hẹn giờ ngay khi dispatch. Milan dùng timer nội bộ theo phiên trong checkpoint hiện tại. Thay đổi âm lượng Android cần review chế độ fixed volume và Do Not Disturb theo thiết bị. [Android AlarmClock](https://developer.android.com/reference/android/provider/AlarmClock) · [AudioManager](https://developer.android.com/reference/android/media/AudioManager)

## Milan V12+

Đi từ checkpoint Lưu trữ, App Center và form Atlas Core. Kiểm tìm tệp bằng picker thật, dấu vết ngoài mẫu top, partial, cancel và SAF. Sau đó ưu tiên độ đúng của dung lượng, resolver đọc danh tính, registry và permission. File mutation tiếp tục theo các gate P3/P4. [Master roadmap](MASTER_ROADMAP.md) · [Kiểm toán baseline](FULL_SYSTEM_AUDIT.md)
