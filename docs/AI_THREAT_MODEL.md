# Biên tin cậy AI

| Biên | Kiểm soát hiện có | Bằng chứng cần thêm trước khi mở phạm vi |
|---|---|---|
| Model local | Hash và file handle giữ trong lease, listener IPv4 local duy nhất thuộc tiến trình con, khóa trong RAM, WinHTTP tắt cookie/proxy/redirect | Tái kiểm model/runtime mới và vòng đời dừng trên nền tảng đích |
| Chat | Route văn bản riêng, loại tool/function call từ stream, bỏ trường reasoning, hiển thị React text đã escape | Kiểm đối kháng model, ngắt giữa stream, kiểm UI khi đổi phiên và re-render |
| Tool và quyền | Schema, preview bất biến, xác nhận ngoài chat, target identity và hậu kiểm đã định kiểu | Review độc lập theo thao tác trước khi cấp quyền production mới |
| Web/Research | V14 gửi trường chủ đề công khai sau thao tác riêng, qua HTTPS đến host MediaWiki cố định. Tắt redirect và giới hạn phản hồi. Citation theo ID, hiển thị text. [Thiết kế](WEB_SEARCH_ARCHITECTURE.md) | Kiểm offline/cancel và chính sách URL/đích cho retrieval tổng quát |
| Document và Memory | Chat giữ RAM. Bản chụp text local chỉ ghi sau thao tác lưu, giới hạn version/số mục/retention. Bản lưu tách khỏi planner, prompt, grant và dataset. Lượt native đọc/xóa bản sau restart. [Runtime](RUNTIME_ACCEPTANCE.md) · [Quyền riêng tư](MEMORY_AND_PRIVACY.md) | ACL/profile, lỗi ghi/migration, memory poisoning, nguồn gốc dữ liệu |

Kết quả model là dữ liệu không tin cậy kể cả khi xuất bằng UI của Milan. Chat không tạo receipt thực thi. Nghiên cứu web và đọc tài liệu đặt nội dung bên ngoài vào vùng dữ liệu riêng, giữ nguyên quyền cấp bởi UI và backend. [Chính sách bảo mật](../SECURITY.md) · [Computer Use](COMPUTER_USE_SECURITY.md)
