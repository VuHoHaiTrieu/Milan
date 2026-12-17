# Threat model · Windows Computer Use

Ngày 17/12/2026. Windows có task ghi chú tạm qua UI Automation trên cửa sổ trong tiến trình riêng do Milan tạo. Preview và thao tác thử trên host theo đúng [ADR nghiệm thu](V11_HOST_ACCEPTANCE_ADR.md). Capture và các tác động vào ứng dụng khác có phạm vi và gate riêng.

## Tài sản và biên tin cậy

Người dùng cấp mục tiêu và quyền. Model đề xuất tool typed. Rust kiểm action, pin phạm vi và xử lý kết quả. Tên app, đường dẫn, nội dung UI, screen pixels, website, tài liệu, IPC parameter do client truyền và model output là dữ liệu cần kiểm. Thẻ approval trong WebView chính hiển thị kế hoạch thực tế. Chỉ backend sở hữu scope và bằng chứng hậu điều kiện.

V11 `desktop_perception.rs` quan sát Win32 foreground theo yêu cầu, so HWND và PID của Milan, kiểm lại foreground trước khi xác nhận, rồi trả boolean hoặc unavailable. Không trích caption, PID của app khác, danh sách cửa sổ, control text, ảnh hoặc credential. `assistant/tasks.rs` xử lý timer riêng trong Milan. `milan.timer.cancel` ràng buộc đúng timer ID và kiểm live state trước khi cập nhật. [GetForegroundWindow](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getforegroundwindow) · [GetWindowThreadProcessId](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowthreadprocessid)

`milan.scratchpad.write` chốt đúng văn bản trong plan được duyệt. Rust ghim thư mục của chính EXE, tạo tiến trình cùng image với một flag cố định, rồi kiểm foreground, class cửa sổ và PID của child. Worker MTA tìm trực tiếp control theo ID và control type, loại trường mật khẩu, đọc lại nội dung sau `SetValue`, rồi `Invoke` nút xác nhận và đọc lại kết quả. Task dừng khi mất đích, hết ngân sách hoặc có yêu cầu Stop. Kết quả bất định được trả cùng bước đã xác minh. Nội dung ghi chú chỉ sống trong cửa sổ và lượt chat hiện tại. [UI Automation threading](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading) · [ElementFromHandle](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomation-elementfromhandle)

Nếu người dùng đã bật Qwen lúc tạo preview, mỗi lần gọi model chỉ mang một trạng thái typed và các verb hợp lệ. Dữ liệu model không chứa văn bản, HWND, PID, tên UI hoặc giá trị control. Backend kiểm schema, tập verb, giới hạn hai lựa chọn và deadline. Trước khi áp dụng, backend kiểm lại foreground, đối chiếu identity và đọc giá trị hiện tại. Khi runtime chưa sẵn sàng, quy tắc cục bộ được ghi rõ trong receipt. Sau khi Qwen bắt đầu, lỗi hoặc đề xuất sai làm task dừng. Qwen không tham gia thử Core Audio.

Với Notepad, backend còn kiểm thời điểm input gần nhất và loại tài liệu có nội dung. Với Core Audio, chỉ giữ đúng một endpoint COM cho mỗi lần ghi và so lại scalar, mute, endpoint trước khôi phục. Khi đã ghi mức thử và trạng thái vẫn còn khớp, Stop cho phép bước khôi phục đã duyệt. Trạng thái bất định cần kiểm tra thủ công. API này không cấp compare-and-set nguyên tử. [Core Audio endpoint volume](https://learn.microsoft.com/en-us/windows/win32/coreaudio/endpoint-volume-controls)

## Đề xuất cho fixture Windows tiếp theo

1. Backend phân giải app do người dùng chọn từ registration/package được xác minh. Ghim định danh executable/package, publisher, window/process và session OS. Khi chưa có đủ thông tin, đưa lựa chọn hoặc yêu cầu thao tác thủ công.
2. Preview nêu mục tiêu, loại dữ liệu đọc, các hiệu ứng tái lập được, hạn, đích và các điểm buộc dừng. Lưu scope theo task có thể thu hồi. Mở rộng effect hoặc đích cần grant mới.
3. Ưu tiên official OS/app API. Prototype UIA trong VM chỉ dùng cửa sổ app test với dữ liệu tổng hợp. Lấy control view và pattern cần thiết trong worker riêng, chặn số nút/độ sâu/thời gian, không đọc password fields, nội dung ngoài task hoặc cửa sổ người dùng mới chuyển tới. [UI Automation specification](https://learn.microsoft.com/en-us/windows/win32/winauto/ui-automation-specification) · [UI Automation threading](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading)
4. Trước mỗi hiệu ứng kiểm lại session, foreground, owner/identity, uptime của cửa sổ đích, control identity và pattern hỗ trợ. Gặp dialog khác dự kiến, cửa sổ bị thay, tài liệu chưa lưu hoặc người dùng đổi foreground thì dừng và đưa yêu cầu rõ ràng. Windows UIPI và secure desktop tiếp tục giới hạn tương tác bằng tài khoản thường. [UI Automation security](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview)
5. Receipt kiểm hậu điều kiện từ API/control. Nếu adapter trả kết quả bất định, xem lại trạng thái và yêu cầu xử lý khi cần. Kết thúc/thu hồi phải ngăn dispatch kế tiếp. UI hiện scope, bước hiện tại và Stop có ưu tiên.
6. Nếu cần visual observation, chỉ dùng nguồn được người dùng chọn và có chỉ báo quan sát. Ảnh ephemeral, bỏ vùng credential và giới hạn capture rate. So hình học và DPI theo đúng cửa sổ trước khi cân nhắc any coordinate effect. Qwen text không xử lý ảnh. [Windows Graphics Capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture)

| Tình huống | Gate hiện có hoặc phép đo phải bổ sung |
| --- | --- |
| Injection trong prompt/model, tên tệp và text UI | Parser chặn lệnh hệ thống. Menu model schema đóng, typed receipts. Corpus V11 kiểm prompt ghép. UI text attack fixtures cần có trước khi nhận UI tree. |
| Wrong foreground, HWND/PID đổi, element stale và coordinate mismatch | Foreground read có kiểm nhận dạng và lấy lại foreground của Milan. Điều khiển cần VM thay substitution, rescale và stale controls với điều kiện không có effect. |
| Permission escalation, unauthorized input, target escape | IPC dùng một preview bất biến, chỉ WebView chính. UIA dùng SetValue/Invoke có kiểm đích và thu hồi trong task. Profile thử Notepad giới hạn đúng image, editor trống và văn bản tổng hợp. |
| Approval replay, stale target, cancellation race | Unit timer kiểm replay, hết hạn, superseded, decline, no active owner và revalidate timer ID. EXE lặp lại replay/decline/revoke với app-owned fixture. Native concurrency cần nghiệm thu riêng. |
| Unexpected dialog, unsaved work, duplicate effects | Cần stop, trạng thái “chưa xác minh”, không tự mở lại hoặc đóng tài liệu. Test native exit/interruption trong VM cho từng adapter. |
| Sensitive exposure | Current foreground result chỉ có trạng thái của Milan; nhật ký timer chỉ lưu action/status theo phiên. Tree, screenshots hoặc document excerpts cần test đầu ra đã giảm dữ liệu trước khi đi vào model. |
| Recovery không thành công | Timer trong phiên có explicit cancel. Native effect cần hậu điều kiện, một thử lại có xác giới hạn khi biết chưa thực thi, hoặc báo cần người dùng xử lý. File cleanup/restore tiếp tục Phase 3/4. |

Tier 0 là đọc có giới hạn. Tier 1 là thao tác người dùng chuẩn có thể đảo hoặc dừng trong phạm vi. Tier 2 cần thêm review cho thay đổi thiết lập/dữ liệu đáng kể. Tier 3 gồm privileged, an ninh hoặc bên thứ ba và cần quyền đặc biệt trong chính sách riêng. Model không tự cấp quyền. VM fixture và kết quả xác minh là yêu cầu trước khi mở từng effect.
