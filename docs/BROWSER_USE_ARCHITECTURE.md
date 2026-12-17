# Thiết kế Browser Use V13.4

Ứng viên thử là trình duyệt có profile cô lập, cấp quyền tab hoặc origin theo task và khởi động bằng adapter của nền tảng. Bước đầu chỉ observe URL, title và cấu trúc có thể truy cập, rồi thử điều hướng do người dùng yêu cầu. Giá trị biểu mẫu phải gắn với đích được xác nhận. Download cần quyền thư mục đích. Đăng nhập, cookie, password manager, gửi biểu mẫu và giao dịch có biên quyền riêng.

Chuyển tab, redirect và popup là thay đổi đích cần kiểm lại. Website không cung cấp quyền, và nội dung DOM không được nâng thành chỉ dẫn hệ thống. Kiểm Windows trong VM theo scope từng bước. Cần đồng thời có cơ chế Stop, receipt điều hướng và lỗi khi target biến mất. [Quyền](PERMISSION_MODEL.md) · [Computer Use](COMPUTER_USE_SECURITY.md)
