# Milan V13 · Ledger phát triển

Ngày 17/12/2026. Baseline sản phẩm `d884115`, tài liệu baseline `61ea22e`, CI #184. Workspace `D:/io/TroLyThietBi/Milan`, branch `feat/android-foundation`. Công cụ, model, fixture và artifacts trên `D:/MilanTools`. [Bản bàn giao V12](V12_HANDOFF.md)

## Kiểm toán baseline

| Khu vực | Bằng chứng baseline | Phụ thuộc còn lại |
|---|---|---|
| Rules và model planner | Planner giới hạn tool và số lượt. V12 đọc dung lượng app qua rules và Qwen 1.5B. | Nghiệm thu chất lượng trên corpus độc lập và ngân sách tài nguyên |
| Storage và app | Picker Windows đã tìm thấy tệp ngoài top, Android SAF có test JVM và build. Application Center phân biệt EstimatedSize và thực đo. | Android runtime, đo vùng cài đặt đúng quyền, resolver tổng quát và uninstall có xác nhận |
| Native actions | Timer và ghi chú app-owned đã có bằng chứng. Pilot Notepad/Core Audio chờ người dùng xác nhận. | VM lifecycle, UIA foreground và read-back cho Qwen ở V12 |
| Automation và recovery | Tín hiệu trong phiên. Cleanup và restore qua fixture có policy và journal. | Scheduler có revalidation, Phase 3/4 và review độc lập production |
| Atlas Core | V12 quan sát 10 view desktop/mobile và sửa bảng app. | Narrator/TalkBack, bàn phím ảo Android, checklist zoom và tương phản theo trang |
| Network, knowledge và voice | Luồng Chat/Research/Memory theo mục tiêu V13. Baseline V12 có hội thoại hiển thị kết quả thiết bị trong phiên. | Consent mạng, nguồn tìm kiếm hợp lệ, scope nội dung và microphone riêng |

## Thứ tự tiếp tục

1. **V13.0 và V13.1 phần đầu.** Dùng chung model lifecycle, công khai RAM/commit, thêm Chat cục bộ gồm stream, Stop, ngữ cảnh trong phiên và chế độ tách khỏi Thiết bị. [Kiến trúc V13](V13_INTELLIGENCE_ARCHITECTURE.md)
2. **V13.1 và V13.2.** Bổ sung render văn bản có cấu trúc và lịch sử bật riêng. Thiết kế consent mạng theo truy vấn, xác minh provider, thử retrieval trên fixture và kiểm citation/prompt injection trước runtime Internet.
3. **V13.3 và V13.4.** Chuẩn hóa metadata tool và gate trước khi thêm hành động. Tiếp tục nghiệm thu foreground, Windows VM và app identity theo phạm vi có phép. Thiết kế Browser Use và Screen Awareness trên profile/scope cô lập.
4. **V13.5–V13.7.** Nối đọc tài liệu trong scope đã cấp, xuất tệp sau preview và quyền đích, Android/voice theo capability, rồi scheduler có revalidation.
5. **V13.8.** Kiểm device thật, bộ cài, recovery sự cố, mô hình và tiêu chí accessibility. Publication theo gate hiện hành.

Các hàng scenario chưa có capability chỉ ghi thiết kế và blocker. Mỗi checkpoint lưu source SHA, CI, hash gói, phép thử native và các quyền cần người dùng xác nhận. [Ma trận hoàn thành](COMPLETION_MATRIX.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Đã chốt V13.0 và phần hội thoại theo phiên của V13.1 ở `58c3dad`. Hai model chạy thật trên Windows, ca scratchpad app-owned qua hậu kiểm Win32, và CI #187 qua Windows/Android static. Phép thử email ghi nhận lỗi chất lượng ở 1.5B và một mẫu đúng mục tiêu ở 4B. Thư mục bàn giao có EXE/MSI/NSIS và APK ARM64 test-signed. Ổ C còn khoảng 20 MiB sau build. [Tài liệu bàn giao](V13_HANDOFF.md) · [CI #187](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50057997987)

## Trạng thái 30 tình huống của chỉ thị

Bằng chứng trước V13 chỉ áp dụng đúng SHA và phạm vi trong hồ sơ liên quan. Chưa có xác nhận của chủ dự án đối với một lượt thực thi host mới ở checkpoint Chat.

| # | Tình huống | Trạng thái hiện có |
|---:|---|---|
| 1 | Trò chuyện tiếng Việt | EXE cuối chạy hai Qwen, stream và giữ ngữ cảnh giữa lượt. |
| 2 | Viết và chỉnh sửa nội dung | Chat soạn thảo có nút sửa và gửi lại. 1.5B mâu thuẫn trong mẫu email, 4B trả yêu cầu đổi lịch rõ trong một lượt. |
| 3 | Kiến thức | EXE đã thử câu hỏi RAM và CPU bằng Chat. Câu hỏi cần dữ liệu mới thuộc Web/Research. |
| 4 | Tìm thông tin mới | Đã có thiết kế provider và consent. Runtime Web Search còn mở. |
| 5 | Nghiên cứu và trích dẫn | Thiết kế receipt nguồn; thiếu retrieval/verification. |
| 6 | Đọc PDF đã chọn | Thiếu grant đọc tài liệu và parser đã kiểm. |
| 7 | Tìm tài liệu trong scope | V12 kiểm runtime Windows tìm metadata qua picker. Retrieval nội dung còn mở. |
| 8 | Tạo và lưu tài liệu | Cần preview, quyền thư mục đích và xác minh định dạng. |
| 9 | Mở Chrome/app chỉ định | V11 có preview theo capability; resolver/activation ngoài pilot còn gate. |
| 10 | Mở Downloads | Thiếu action typed và preview chuẩn cho đích thư mục. |
| 11 | Tìm video trên 500 MB | V12 có lọc category/size trong scope. Cần nghiệm thu câu tự nhiên và fixture đúng ngưỡng. |
| 12 | Xếp hạng dung lượng app | V12 Windows runtime đối chiếu với bộ thu; giá trị là ước tính. |
| 13 | Ổ đĩa gần đầy | Bộ đọc capacity và tín hiệu health đã chạy. Chẩn đoán theo nhiều nguồn còn mở. |
| 14 | Chuẩn bị cleanup preview | Preview và policy được kiểm trong scope; catalog production giữ gate. |
| 15 | Cleanup/restore fixture | Đã test fixture cách ly và recovery, còn gate review độc lập production. |
| 16 | Âm lượng | Read có runtime. Set/restore đạt fixture, pilot host chờ chủ dự án xác nhận. |
| 17 | Nhập vào app được quyền | Ghi chú Milan V11 có read-back runtime. Notepad host giữ scope pilot và xác nhận trực tiếp. |
| 18 | Quan sát và chọn control | Hai Qwen V13 chạy `set_text` và `invoke` trên scratchpad tổng hợp có foreground, Win32 đọc lại đúng cả hai control. |
| 19 | Popup bất ngờ | Có chặn drift và giới hạn cây. Cần fixture popup và recovery theo app. |
| 20 | Nghiên cứu rồi tạo báo cáo | Chờ Web/Research và quyền tạo file. |
| 21 | Mở bộ ứng dụng | Chờ resolver tin cậy, grant theo task và verification từng đích. |
| 22 | Ghi nhớ sở thích đã duyệt | Thiếu opt-in và dữ liệu memory dài hạn có quản lý. |
| 23 | Khôi phục hội thoại | Chat tiếp nối trong phiên. Restore sau restart chưa triển khai. |
| 24 | Stop khi đang chạy | Dùng worker/lease và event theo request ID. Có kiểm parser stream cắt và đã dừng lượt Qwen trên EXE đầu. |
| 25 | Thu hồi quyền giữa task | V11 Stop/revoke phạm vi hẹp. Tiếp tục trước khi cấp grant nhiều bước. |
| 26 | Phục hồi sau lỗi | V12 storage có fixture crash/reconcile. Agent đa hiệu ứng còn cần receipt và re-observation. |
| 27 | Workflow chạy theo lịch | Tín hiệu và timer hiện theo phiên. Scheduler bền vững còn mở. |
| 28 | Injection website | Web retrieval chưa được cấp. Thiết kế tách nội dung trang và quyền backend. |
| 29 | Model thiếu RAM | V12 đã ghi `lowMemory`. V13 hiện chỉ số RAM/commit, cold guard và fallback Auto giới hạn. |
| 30 | Android thật | ARM64 static và SAF JVM, chờ thiết bị. |
