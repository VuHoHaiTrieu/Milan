# Ma trận năng lực Universal Device Agent

Cập nhật 14/12/2026. Bảng áp dụng cho checkpoint V11 đầu tiên. Chứng cứ và SHA ở [Project status](PROJECT_STATUS.md). Gói Android build và test-signed có gate runtime cấp thiết bị.

| Hành động | Cách tích hợp | Windows | Android | Quyền và xác minh | Giới hạn |
| --- | --- | --- | --- | --- | --- |
| `system.audio.volume.read` | Native API | Core Audio endpoint mặc định, phần trăm và mute. Đã chạy EXE V11. | Adapter `AudioManager.STREAM_MUSIC`, index/max và mute. Static/build. | Tier 0, không xin quyền mới. Sample thời điểm đọc, báo unavailable nếu thiếu dữ liệu. | Chưa có output selector, điều chỉnh theo app, master write hoặc mute/unmute. |
| `milan.window.foreground.read` | Win32 identity observation | EXE V11 đọc được trạng thái của Milan. | Platform unsupported. | Tier 0, HWND + PID của Milan, kiểm lại foreground. | Kết quả có/không/không khả dụng. Không có tên hay nội dung app khác. |
| `milan.timer.start`, `milan.timer.cancel` | App-owned execution | Đã thử start/cancel/elapsed qua UI trên EXE. | Shared typed IPC và UI, runtime cần thiết bị. | Tier 1, confirmation ngoài chat, TTL 120s, một lần, timer ID khi hủy, đọc lại trạng thái. | Một timer theo phiên, 1s–24h, không lịch nền/âm thanh thông báo OS. |
| Cặp đọc có điều kiện | Rule planner hoặc planner V10 | V11 EXE đọc âm lượng trước RAM/CPU khi sample đủ. | Rules dùng adapter theo khả năng, chờ thiết bị. | Tier 0, hai action khác nhau, chỉ đọc, outcome điều kiện kiểm từ Rust. | Predicate “đọc được” và mẫu typed; task nhiều hiệu ứng còn thiếu. |
| Quan sát thiết bị, processes, network và apps | Native adapter | V10 runtime có bằng chứng, giữ hành vi. | Hỗ trợ theo adapter, inventory giới hạn visibility, process hệ thống không hỗ trợ. | Tier 0, local read. | App inventory metadata không cấp quyền kích hoạt. |
| Mở ứng dụng, mở Settings | Native OS API adapter | Preview đã chạy, adapter giới hạn Calculator/AUMID và URI cố định. | Explicit Intent adapter và Settings, static. | Cần grant bất biến theo đích và VM/thiết bị. | Chưa có dispatch qua IPC, resolver Win32 đáng tin hoặc receipt OS. |
| Tìm tệp và quét | Windows picker + SAF | Metadata scan, top entries, filter trong kết quả đã giữ, duplicate consent có runtime Windows fixture. | SAF adapter và test JVM. | Tree/user scope, TTL, quota; đọc byte riêng. | Whole-scope search theo tên/loại/kích thước/thời gian chưa có. |
| Tạo/copy/move/rename, cleanup/restore | Handle-based fixture policy | Cleanup/restore fixture only, production khóa. | Production khóa. | Review P3/P4, model không cấp quyền. | Chưa có workflow file mutation có thể nghiệm thu sản phẩm. |
| UI tree và control action | Semantic UI automation | Feasibility, `GetForegroundWindow` mới là nền quan sát. | Ràng buộc distribution đối với agent tự chủ dùng AccessibilityService. | ADR riêng, user-chosen target, bounded capture và grant từng effect. | UIA tree, focus, input, select, scroll, close và chưa-lưu chưa triển khai. |
| Screenshot, OCR, tọa độ | Visual interaction | Feasibility Windows Graphics Capture. | Feasibility MediaProjection với consent. | Phiên quan sát rõ ràng, scope giới hạn, không lưu mặc định. | Chưa có visual perception/grounding hay tác động tọa độ. |
| Browser/calendar, email và app API | Application integration | Chưa triển khai. | Chưa triển khai. | Consent ứng dụng và nội dung cho từng effect bên thứ ba. | Không chạm kho credential, cookies hoặc bảo mật. |
| Reminders, lịch lặp, automation nền | App-owned/official scheduler | Tín hiệu theo phiên và timer sẵn có. Scheduler còn mở. | Tier theo capability và lifecycle, thiết kế. | Review quyền, cooldown, revalidation, thu hồi. | Chưa có thông báo nền, lịch recurrence, task checkpoint durable. |
| Voice, STT và TTS | Local processing feasibility | Chưa có runtime. | Chưa có runtime. | Cần consent microphone cho push-to-talk, review model và tài nguyên. | Qwen hiện tại xử lý văn bản. |

[Bảo mật Computer Use](COMPUTER_USE_SECURITY.md) · [Android platform](MOBILE_USE_FEASIBILITY.md) · [Action capability matrix](ACTION_CAPABILITY_MATRIX.md)
