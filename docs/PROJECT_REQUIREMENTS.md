# Yêu cầu sản phẩm
Yêu cầu nền v0.2. Tiến độ triển khai và nghiệm thu được cập nhật tại [Trạng thái dự án](PROJECT_STATUS.md).
## Mục tiêu
Miễn phí chức năng cốt lõi, offline, không tài khoản và không quảng cáo gây hiểu nhầm. Android được ưu tiên. Mỗi nền tảng có phạm vi riêng theo quyền và khả năng OS.
## Yêu cầu và nghiệm thu
| ID | Yêu cầu | Nghiệm thu |
|---|---|---|
| R01 | Dashboard CPU/RAM/disk | Số liệu thật, đơn vị, thời điểm, unavailable nếu thiếu |
| R02 | Quét thư mục được chọn | Tiến độ, hủy, lỗi từng mục, không theo link |
| R03 | Tệp lớn và thống kê | Phân biệt logical size và dung lượng thực; không gọi tệp lớn là rác |
| R04 | Phát hiện cache/tệp tạm | Quy tắc có nguồn, phạm vi rõ, mặc định chỉ đọc |
| R05 | Dọn dẹp | Preview, xác nhận, thùng rác hoặc cách ly; không xóa vĩnh viễn |
| R06 | Lịch sử/khôi phục | Kết quả từng mục, không ghi đè khi restore |
| R07 | Trợ lý VI/EN | Intent có kiểu, hỏi lại khi mơ hồ, không shell |
| R08 | Cài đặt | Ngôn ngữ, theme, quyền, retention, xóa lịch sử |
## Phạm vi
MVP R01–R06, R08; R07 thuộc V1. V1 thêm báo cáo trùng lặp, quản lý ứng dụng/tiến trình theo quyền. V2 nghiên cứu AI cục bộ, sức khỏe pin/ổ đĩa, automation. Kết nối thiết bị từ xa và extension chưa cam kết.
## Phi chức năng
Không chặn UI khi quét; giới hạn worker, bộ nhớ và hàng đợi; hỗ trợ hủy. Đo benchmark trên máy tham chiếu trước khi đặt ngưỡng phát hành. Không telemetry mặc định. UI VI/EN, bàn phím, tương phản. Không registry cleaner, RAM booster, driver updater, root/jailbreak hoặc vô hiệu bảo mật. Không cam kết giải phóng dung lượng hay tăng tốc nếu chưa đo.


## R09 — Website công khai
Giới thiệu Milan, hướng dẫn, trạng thái nền tảng, privacy, link source/releases thật; responsive, không thu thập dữ liệu mặc định. Không giả lập chức năng native trên website. Gate W0/W1 độc lập MVP.

## Định hướng nền tảng — Mobile-first
Android là nền tảng ưu tiên hiện tại của sản phẩm; Windows tiếp tục được duy trì với phạm vi và dữ liệu phù hợp năng lực hệ điều hành. Android Foundation là track nền tảng riêng, không thay đổi các gate P0/P1/P2 và không được coi là runtime đạt cho đến khi có kiểm thử trên thiết bị thật hoặc emulator được phê duyệt. Ứng dụng Android phải local-first, không telemetry, không cloud bắt buộc, không root và không thêm quyền nhạy cảm nếu không có yêu cầu được phê duyệt.
