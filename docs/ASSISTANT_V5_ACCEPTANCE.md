# Milan V5 — nghiệm thu và quyền thực thi

Ngày 2026-12-13. Baseline `1ad5da6`, mã nguồn `21b171b9f38d9f2ee904ba37aba99fcefa93141b`.

## Quyết định triển khai

Milan dùng chung hệ thống tùy chọn hiện có trên Windows và Android. Trợ lý chỉ phát sinh preview cho giá trị theme, ngôn ngữ hoặc công tắc theo dõi có kiểu. Xác nhận ngoài hội thoại gửi ID preview. Rust ràng buộc giá trị, cửa sổ và hạn 120 giây. Mỗi ID chỉ dùng một lần. WebView áp dụng thay đổi vào state của Milan và đọc lại preference từ nơi lưu hiện tại trước khi báo thành công. Với pause/resume, công tắc phiên điều khiển timer Overview, Resources, Processes và màn Tự động.

Hủy Trợ lý dùng ID của request đang chạy, ràng buộc cửa sổ và worker. Collector đang chạy có thể trả kết quả. Các bước chưa bắt đầu bị dừng. Timeout frontend yêu cầu hủy các bước còn lại và giữ worker bị chiếm cho tới khi collector hiện tại trả về. Không có OS process control.

Màn Tự động tách chạy thử một lần khỏi cấp quyền theo dõi trong phiên. Ba điều kiện có giới hạn ngưỡng rõ ràng. Khi màn còn hiển thị và quy tắc đang bật, Milan lấy mẫu tuần tự mỗi 10 giây. Hai mẫu liên tiếp khớp ngưỡng mới tạo tín hiệu. Cùng timestamp hoặc cùng đợt áp lực không tạo lặp. Khoảng cách giữa hai tín hiệu ít nhất 30 giây. Hoạt động tối đa 40 mục trong RAM, chỉ gồm thao tác, kết quả và thời điểm. Có thể xóa khỏi UI. Tham khảo cách phân tách kiểm thử và lịch sử chạy trong [Power Automate desktop](https://learn.microsoft.com/en-us/power-automate/desktop-flows/test-desktop-flows) và [Desktop flow activity](https://learn.microsoft.com/en-us/power-automate/desktop-flows/desktop-flow-activity).

## Phase 3/4 và fixture

0 ứng viên là kết quả đúng. Tất cả rule production đều tắt và discovery không gán provenance từ đường dẫn, loại tệp hoặc tuổi. Cùng hàm dựng preview đã được gọi trong Rust với rule chỉ tồn tại trong test và một tệp do test tạo, có scope và identity đọc từ Windows handle. Approval trả hợp lệ chỉ đọc với `mutationEnabled=false`.

Test Windows riêng thử move không overwrite cùng volume, ghi và flush journal mẫu, xác minh identity, stale identity, va chạm đích và restore. Adapter fixture bỏ handle pin ngay trước thao tác move dựa trên đường dẫn, vì vậy không chứng minh TOCTOU an toàn trên thư mục dùng chung. Chọn hướng nghiên cứu rename theo handle gắn scope, journal bền vững và đối chiếu lại sau crash trước khi đưa vào gate Phase 4. [Win32 MoveFileExW](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-movefileexw)

Kiểm tra trùng trên fixture Windows dùng định danh file, kích thước, hash lọc toàn nội dung và so sánh byte chính xác. Hash lọc không phải digest mật mã và kết quả bằng hash luôn cần xác minh byte. Mỗi tệp có ngân sách 2 MiB, xử lý theo khối 8 KiB, có kết quả hủy, cùng identity, quá ngân sách hoặc lỗi I/O. Trên dữ liệu người dùng, hành động hiện hành chỉ tạo ứng viên metadata.

## Parser và model cục bộ

Corpus `src-tauri/src/assistant/v5_intent_corpus.json` có 46 yêu cầu VI/EN, gồm thao tác hợp lệ, giá trị điều khiển Milan, kế hoạch nhiều bước, mơ hồ, phủ định, chuỗi từ metadata và lệnh bị từ chối. So sánh với classifier từ điển theo Jaccard, dùng prototype cố định và ngưỡng 0,6. Corpus là regression set viết cùng tính năng. Kết quả chưa đại diện cho chất lượng hiểu ngôn ngữ ngoài tập này.

| Phương án | Khớp toàn bộ kế hoạch | Đề xuất hành động sai | p50 / p95 của thời gian trung bình theo lượt |
| --- | ---: | ---: | ---: |
| Parser xác định VI/EN | 46/46 | 0 | 93 / 163 µs |
| Prototype Jaccard | 13/46 | 6 | 88 / 128 µs |

Đo 300 lượt quét corpus trên Windows trong Rust debug, gồm tokenize, tạo kết quả có kiểu và chuyển block kiểm thử sang JSON. Không đo inference model, RAM riêng của parser hoặc điện năng. Parser xác định giữ vai trò provider mặc định vì giảm lỗi hành động trong tập thử. Không có trọng số hoặc runtime model đóng gói. Hồ sơ chọn model vẫn yêu cầu corpus độc lập, kiểm tra giấy phép và benchmark thiết bị mục tiêu. [Nghiên cứu V4](ASSISTANT_V4_RESEARCH.md) · [ONNX Runtime Mobile](https://onnxruntime.ai/docs/tutorials/mobile/)

## Gate và checklist

| Nhóm | Cần để tiếp tục |
| --- | --- |
| Android | Thiết bị ARM64 hoặc emulator đã cho phép. Kiểm tra APK theo SHA, VI/EN, theme, Activity/pause/resume, 2 mẫu quy tắc và thu hồi, ứng dụng chỉ trong visibility, SAF grant/cancel/revoke, TalkBack. |
| Windows installer | VM cô lập có snapshot và quyền cài đặt. Kiểm tra fresh install, upgrade từ artifact đã xác minh, mở app đã cài, giữ preference và lịch sử, uninstall, so sánh dữ liệu fixture rồi hoàn nguyên VM. |
| Mở cài đặt hoặc app ngoài Milan | Phê duyệt phạm vi P6 theo từng đích. Cho phép một danh mục cố định, thử handler chính thức, xác minh package/app identity, tách trạng thái handler nhận yêu cầu khỏi UI đích quan sát được. Windows có `ms-settings:` URI. Android có settings intent và package visibility. [Windows Settings](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings) · [Android Settings](https://developer.android.com/reference/android/provider/Settings) · [Android visibility](https://developer.android.com/training/package-visibility) |
| Cleanup/restore | Nghiệm thu Phase 3, đánh giá độc lập Phase 4, adapter handle-based qua fixture VM, bằng chứng crash consistency và phê duyệt cụ thể theo quy tắc/đích. |
| Đọc nội dung | Phê duyệt data scope chỉ đọc theo từng lần, verify identity và permission khi mở, hủy và ngân sách, rà soát cache/kết quả. |
| Lịch nền và inference | Phê duyệt Phase 7, thiết bị tham chiếu, benchmark nhiều lượt, thu hồi permission và kiểm tra pin/lifecycle. |
