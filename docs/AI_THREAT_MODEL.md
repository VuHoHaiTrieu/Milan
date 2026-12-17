# Biên tin cậy AI V13

| Biên | Kiểm soát hiện có | Bằng chứng cần thêm trước khi mở phạm vi |
|---|---|---|
| Model local | Hash và file handle giữ trong lease, listener IPv4 local duy nhất thuộc tiến trình con, khóa trong RAM, WinHTTP tắt cookie/proxy/redirect | Tái kiểm model/runtime mới và vòng đời dừng trên nền tảng đích |
| Chat | Route văn bản riêng, loại tool/function call từ stream, bỏ trường reasoning, hiển thị React text đã escape | Kiểm đối kháng model, ngắt giữa stream, kiểm UI khi đổi phiên và re-render |
| Tool và quyền | Schema, preview bất biến, xác nhận ngoài chat, target identity và hậu kiểm đã định kiểu | Review độc lập theo thao tác trước khi cấp quyền production mới |
| Web/Research | Backlog opt-in, nguồn và quyền mạng áp dụng riêng cho mỗi phiên thử | SSRF, DNS/redirect, giao thức, kích thước và thời hạn, trích dẫn giả, prompt injection trong trang |
| Document và Memory | Chat giữ RAM. Đọc nội dung tệp và bộ nhớ ghi đĩa có biên riêng. | ACL/profile, parser resource limits, thao tác xóa, memory poisoning và nguồn gốc dữ liệu |

Kết quả model là dữ liệu không tin cậy kể cả khi xuất bằng UI của Milan. Chat không tạo receipt thực thi. Nghiên cứu web và đọc tài liệu đặt nội dung bên ngoài vào vùng dữ liệu riêng, giữ nguyên quyền cấp bởi UI và backend. [Chính sách bảo mật](../SECURITY.md) · [Computer Use](COMPUTER_USE_SECURITY.md)
