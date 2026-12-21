# Thiết kế Browser Use V13.4

## Fixture Rust chạy Edge riêng

`scripts/Test-MilanBrowserFixture.mjs` xác minh chữ ký Microsoft và hash image, khởi động Edge headless bằng profile riêng trên D rồi tạo máy chủ tài liệu tổng hợp ở loopback. Transport WinHTTP trong Rust gắn với PID duy nhất và đích trang đã chọn. Nó nhập từ khóa qua DevTools, đọc lại trường qua accessibility, gửi form, xác minh URL rồi đọc DOM từ hai trang. Trong lúc renderer đổi, chỉ thử đọc lại trạng thái điều hướng. Ca PID sai và deadline hết dừng trước khi nối. Dữ liệu trang không được dùng thành lệnh. [WinHTTP WebSocket](https://learn.microsoft.com/en-us/windows/win32/api/winhttp/nf-winhttp-winhttpwebsocketcompleteupgrade) · [Chrome DevTools Protocol](https://chromedevtools.github.io/devtools-protocol/)

Fixture chạy qua `cargo test` với cả browser và origin thuộc harness. Bước sản phẩm cần nối đích trình duyệt, phạm vi phiên và hậu kiểm vào Task Registry trước khi có thể nghiệm thu mục tiêu do Milan điều phối.

Ứng viên thử là trình duyệt có profile cô lập, cấp quyền tab hoặc origin theo task và khởi động bằng adapter của nền tảng. Bước đầu chỉ observe URL, title và cấu trúc có thể truy cập, rồi thử điều hướng do người dùng yêu cầu. Giá trị biểu mẫu phải gắn với đích được xác nhận. Download cần quyền thư mục đích. Đăng nhập, cookie, password manager, gửi biểu mẫu và giao dịch có biên quyền riêng.

Chuyển tab, redirect và popup là thay đổi đích cần kiểm lại. Website không cung cấp quyền, và nội dung DOM không được nâng thành chỉ dẫn hệ thống. Kiểm Windows trong VM theo scope từng bước. Cần đồng thời có cơ chế Stop, receipt điều hướng và lỗi khi target biến mất. [Quyền](PERMISSION_MODEL.md) · [Computer Use](COMPUTER_USE_SECURITY.md)
