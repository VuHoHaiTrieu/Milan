# Thiết kế Web Search V13.2

Web Search có trạng thái tắt mặc định. Khi chọn nguồn và gửi truy vấn, UI hiển thị truy vấn chính xác, provider và phạm vi gửi. Truy vấn xuất phát từ văn bản người dùng duyệt. Dữ liệu thiết bị, đường dẫn, tài liệu, bộ nhớ và credential nằm ngoài nguồn tạo câu tìm kiếm mặc định. Mỗi lượt có giới hạn query, số kết quả, byte, thời gian và Stop. Kết quả có URL, tiêu đề, ngày công bố nếu xác định được, thời điểm lấy và provenance provider.

| Phương án xem xét | Điều kiện sử dụng |
|---|---|
| SearXNG do người dùng cấu hình | Dùng API search có JSON được instance cho phép. Nguồn engine và retention do người quản lý instance quyết định. Kiểm tra điều khoản instance trước khi kết nối. [SearXNG Search API](https://docs.searxng.org/dev/search_api.html) |
| Brave Search API tùy chọn | Yêu cầu API key của người dùng. Kiểm quota, điều khoản dùng lại kết quả và chi phí trước khi bổ sung. [Brave Search API](https://brave.com/search/api/) |
| Tìm bằng trình duyệt | Là handoff do người dùng chọn. Milan có thể báo truy vấn đã chuẩn bị và phải dựa trên bằng chứng truy xuất để nói đã tìm thấy nguồn. |

Adapter nên tách provider trả danh sách kết quả khỏi retrieval đọc trang. Cho phép HTTPS, kiểm URL và mạng đích trước kết nối, kiểm lại đích ở mỗi redirect, giới hạn response và dừng khi đích thay đổi ngoài quyền. Truy cập địa chỉ riêng cần capability cấu hình tách biệt. Kết quả và trang là dữ liệu không tin cậy và không đi vào route action. Cần thử offline, lỗi provider, HTTP 429, trang bị từ chối, hủy, trùng nguồn, redirect, xác minh URL trích dẫn và prompt injection trước runtime Internet. Chưa có adapter Web Search trong source của checkpoint Chat.
