# Ma trận năng lực Universal Device Agent

Cập nhật 17/12/2026. Bảng áp dụng cho V11 Advanced. Chứng cứ và SHA ở [Project status](PROJECT_STATUS.md). Gói Android build và test-signed có gate runtime cấp thiết bị.

| Hành động | Cách tích hợp | Windows | Android | Quyền và xác minh | Giới hạn |
| --- | --- | --- | --- | --- | --- |
| `system.audio.volume.read` | Native API | Core Audio endpoint mặc định, phần trăm và mute. Đã chạy EXE V11. | Adapter `AudioManager.STREAM_MUSIC` đọc index, max, min theo API, mute và fixed-volume. | Tier 0, không xin quyền mới. Sample thời điểm đọc, báo unavailable nếu thiếu dữ liệu. | Chưa có output selector, điều chỉnh theo app hoặc mute/unmute. |
| Thử âm lượng 20% | Windows Core Audio | Preview đầu ra mặc định, mức gốc, mức 20% và điều kiện khôi phục. Fixture kiểm đọc lại, drift, khôi phục và dừng. Trạng thái host ở [Project status](PROJECT_STATUS.md). | Pilot Windows. | Tier 1, xác nhận trực tiếp, một lượt, cùng endpoint và giá trị trước khôi phục. | Core Audio đọc và ghi riêng. Kết quả bất định cần người dùng kiểm tra. |
| Thử nhập văn bản trong Notepad | Win32 image identity và UI Automation | Pilot chọn image System32 theo digest, PID/HWND mới và editor trống. Trạng thái host ở [Project status](PROJECT_STATUS.md). | Pilot Windows. | Tier 1, xác nhận trực tiếp, một lượt. Chỉ chuỗi tổng hợp, không thao tác tệp. | Profile classic theo binary đã đo. Gói Store và image khác chưa được nghiệm thu. |
| `milan.window.foreground.read` | Win32 identity observation | EXE V11 đọc được trạng thái của Milan. | Platform unsupported. | Tier 0, HWND + PID của Milan, kiểm lại foreground. | Kết quả có/không/không khả dụng. Không có tên hay nội dung app khác. |
| `milan.timer.start`, `milan.timer.cancel` | App-owned execution | Đã thử start/cancel/elapsed qua UI trên EXE. | Shared typed IPC và UI, runtime cần thiết bị. | Tier 1, confirmation ngoài chat, TTL 120s, một lần, timer ID khi hủy, đọc lại trạng thái. | Một timer theo phiên, 1s–24h, không lịch nền/âm thanh thông báo OS. |
| `milan.scratchpad.write` | Native execution và UI Automation | Mở tiến trình riêng, kiểm Value/Invoke pattern và đọc lại hai control. Khi bật Qwen, model chọn từ verb được cấp ở từng trạng thái, receipt ghi provider và lựa chọn. | Trả unsupported. | Tier 1, preview nêu đích và văn bản, mã một lần trong 120 giây, đối chiếu PID/HWND, foreground, control ID và loại control. Stop chặn bước kế tiếp. | Một cửa sổ ghi chú mỗi phiên Milan, một dòng 160 đơn vị UTF-16. Nội dung sống cùng cửa sổ. |
| Cặp đọc có điều kiện | Rule planner hoặc planner V10 | V11 EXE đọc âm lượng trước RAM/CPU khi sample đủ. | Rules dùng adapter theo khả năng, chờ thiết bị. | Tier 0, hai action khác nhau, chỉ đọc, outcome điều kiện kiểm từ Rust. | Predicate “đọc được” và mẫu typed; task nhiều hiệu ứng còn thiếu. |
| Quan sát thiết bị, processes, network và apps | Native adapter | V10 runtime có bằng chứng, giữ hành vi. | Hỗ trợ theo adapter, inventory giới hạn visibility, process hệ thống không hỗ trợ. | Tier 0, local read. | App inventory metadata không cấp quyền kích hoạt. |
| Mở ứng dụng, mở Settings | Native OS API adapter | Pilot Notepad có profile riêng. Calculator/AUMID và URI Settings có preview đã chạy. | Explicit Intent adapter và Settings, static. | Cần grant bất biến theo đích và VM/thiết bị cho target mới. | Dispatch IPC dùng chung, resolver tổng quát và hậu kiểm Settings còn mở. |
| Tìm tệp và quét | Windows picker + SAF | Metadata scan, top entries, filter trong kết quả đã giữ, duplicate consent có runtime Windows fixture. | SAF adapter và test JVM. | Tree/user scope, TTL, quota; đọc byte riêng. | Whole-scope search theo tên/loại/kích thước/thời gian chưa có. |
| Tạo/copy/move/rename, cleanup/restore | Handle-based fixture policy | Cleanup/restore fixture only, production khóa. | Production khóa. | Review P3/P4, model không cấp quyền. | Chưa có workflow file mutation có thể nghiệm thu sản phẩm. |
| UI tree và control action | Semantic UI automation | Scratchpad duyệt tối đa 12 control con trực tiếp, profile Notepad tối đa 20. UIA MTA chung, typed observations, SetValue, Invoke và read-back. | Ràng buộc distribution đối với agent tự chủ dùng AccessibilityService. | Quyền hiện tại gắn với đúng task và cửa sổ mới. ADR và VM áp dụng theo từng đích. | Focus/select/scroll/menu và kiểm tài liệu chưa lưu còn mở. |
| Screenshot, OCR, tọa độ | Visual interaction | Feasibility Windows Graphics Capture. | Feasibility MediaProjection với consent. | Phiên quan sát rõ ràng, scope giới hạn, không lưu mặc định. | Chưa có visual perception/grounding hay tác động tọa độ. |
| Browser/calendar, email và app API | Application integration | Chưa triển khai. | Chưa triển khai. | Consent ứng dụng và nội dung cho từng effect bên thứ ba. | Không chạm kho credential, cookies hoặc bảo mật. |
| Reminders, lịch lặp, automation nền | App-owned/official scheduler | Tín hiệu theo phiên và timer sẵn có. Scheduler còn mở. | Tier theo capability và lifecycle, thiết kế. | Review quyền, cooldown, revalidation, thu hồi. | Chưa có thông báo nền, lịch recurrence, task checkpoint durable. |
| Voice, STT và TTS | Local processing feasibility | Chưa có runtime. | Chưa có runtime. | Cần consent microphone cho push-to-talk, review model và tài nguyên. | Qwen hiện tại xử lý văn bản. |

[Bảo mật Computer Use](COMPUTER_USE_SECURITY.md) · [Android platform](MOBILE_USE_FEASIBILITY.md) · [Action capability matrix](ACTION_CAPABILITY_MATRIX.md)

### Thay đổi V12

| Năng lực | Mức | Biên |
|---|---|---|
| Search toàn scope đã chọn | Query tên, extension, loại, bytes, ngày sửa và sắp xếp tích hợp trong traversal Windows/SAF | ID picker có hạn, metadata-only, tối đa 100 dòng, bộ đếm mục khớp và thiếu metadata. [Thiết kế](STORAGE_AND_CLEANUP_ARCHITECTURE.md) |
| Kích thước ứng dụng | Trợ lý VI/EN xếp hạng ba mục có dung lượng lớn nhất trong báo cáo cài đặt. Windows đánh dấu ước tính từ bộ cài, Android báo thiếu dữ liệu khi bộ thu không cung cấp kích thước. | Dùng bộ thu inventory hiện có và kiểm lại danh tính ở lượt hỏi tiếp. Đo thư mục cài đặt và uninstall có gate riêng. |
| Qwen trong UI Automation | Nhận rõ mục tiêu được duyệt, text đã xác minh và tình trạng Apply. | Backend giữ cùng grant và revalidation. Chỉ cho lựa chọn đang khả dụng trong scope. [Đánh giá](AI_ACCURACY_BENCHMARK.md) |
