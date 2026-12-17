# Tra cứu Wikipedia trong Milan

Người dùng mở Tra cứu Wikipedia, xem tên miền và nhập riêng một chủ đề công khai. Nút gửi chạy `search_public_encyclopedia` từ cửa sổ `main`. Windows dùng WinHTTP HTTPS trên một trong hai host cố định `vi.wikipedia.org` và `en.wikipedia.org`. Chat, model, dữ liệu thiết bị và bản hội thoại lưu không được dùng làm query. Giao diện hiển thị URL nguồn ở dạng văn bản để chuyển sang trình duyệt theo chủ ý người dùng. Android trả trạng thái chưa hỗ trợ cho IPC này.

Backend giới hạn query 192 byte, chặn ký tự điều khiển và mẫu địa chỉ/đường dẫn đơn giản, rồi percent-encode toàn bộ giá trị query. Có timeout theo lượt, byte cap 32 KiB, tối đa 3 nguồn, tắt redirect, cookies, proxy và authentication. Cancel đặt cờ trên worker và có hiệu lực ở các điểm kiểm giữa lời gọi WinHTTP đồng bộ. Dữ liệu gửi trước khi cancel không thể thu hồi. Nhật ký runtime không ghi query hay kết quả.

MediaWiki xếp hạng kết quả. Milan sắp theo trường `index`, bỏ trùng `pageid` và sinh URL trích dẫn từ host đã chọn cùng ID số. `explaintext` được render dưới dạng text. Trích đoạn thiếu vẫn giữ tiêu đề và URL. Thời điểm hiển thị là mốc truy xuất, vì provider này chưa có ngày xuất bản đáng tin cậy. Query có thể chứa thông tin cá nhân dù vượt qua validator, nên giao diện hiển thị đích và yêu cầu người dùng tự xem nội dung trước khi gửi. [MediaWiki Search](https://www.mediawiki.org/wiki/API%3ASearch_and_discovery) · [TextExtracts](https://www.mediawiki.org/wiki/Extension:TextExtracts) · [API etiquette](https://www.mediawiki.org/wiki/API%3AEtiquette)

Tìm web tổng quát, tự viết/refine query, tải trang tùy ý, tổng hợp nhiều nguồn và RAG cần thêm hợp đồng provider và nghiệm thu riêng. Mốc này cung cấp tìm kiếm bách khoa với nguồn gốc có thể kiểm tra.

## Phương án tìm web tổng quát từ V13.2

| Phương án | Điều kiện sử dụng |
|---|---|
| SearXNG do người dùng cấu hình | Dùng API search có JSON được instance cho phép. Nguồn engine và retention do người quản lý instance quyết định. Kiểm tra điều khoản trước khi kết nối. [SearXNG Search API](https://docs.searxng.org/dev/search_api.html) |
| Brave Search API tùy chọn | Yêu cầu API key của người dùng. Kiểm quota, điều khoản dùng lại kết quả và chi phí trước khi bổ sung. [Brave Search API](https://brave.com/search/api/) |
| Tìm bằng trình duyệt | Là handoff do người dùng chọn. Milan chỉ xác nhận đã tìm thấy nguồn khi có bằng chứng truy xuất. |

Adapter nên tách kết quả tìm kiếm khỏi retrieval đọc trang. Giữ HTTPS, kiểm URL và mạng đích trước khi kết nối và khi redirect, giới hạn response và dừng nếu đích vượt phạm vi. Truy cập địa chỉ riêng cần capability riêng. Thử offline, HTTP 429, hủy, trùng nguồn, redirect, URL trích dẫn và nội dung trang có prompt injection trước khi mở truy xuất tổng quát.
