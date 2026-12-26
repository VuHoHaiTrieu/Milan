# Tra cứu nguồn công khai trong Milan

Chế độ Agent dùng cùng hai nguồn Wikipedia và Crossref với một lần xác nhận chủ đề. Qwen chọn bước tìm hoặc đọc trong menu do Rust lập lại sau từng yêu cầu. Tiêu đề và trích đoạn hoặc metadata phải chứa đủ từ khóa chủ đề mới được tính vào ba bản ghi đã đối chiếu. Kiểm tra từ khóa là điều kiện tối thiểu để lọc lạc đề. Bản Markdown cần người dùng chọn tệp mới. [Giới hạn và quyền](../SECURITY.md)

V16 thêm lựa chọn Brave Search dùng `MILAN_BRAVE_SEARCH_TOKEN` riêng của tiến trình Windows do người dùng cấu hình. Mỗi lần gửi hiện tên đích và sử dụng một yêu cầu thuộc gói của người dùng. Credential chỉ đi trong header HTTPS đến `api.search.brave.com`, không chuyển hướng, không trả key về WebView và không ghi log. Danh sách trả về là metadata HTTPS, có deduplication và không tự theo URL. Thiếu token đã kiểm trong Tauri; parse phản hồi đã kiểm fixture. Chưa gọi provider bằng gói hoặc credential thật. [Brave Web Search API](https://api-dashboard.search.brave.com/api-reference/web/search/get)

Đối chiếu hai RFC chạy trên origin RFC Editor hiện có. Hai URL được kiểm trước khi gửi. Câu hỏi tra cứu ở lại máy; chỉ các đường dẫn RFC công khai được gửi. Trích đoạn kèm URL, thời điểm đọc, ngày công bố nếu tìm thấy và số dòng. [Kiến trúc Research](DEEP_RESEARCH_ARCHITECTURE.md)

V15 giữ Wikipedia và bổ sung Crossref cho ấn phẩm khoa học, lựa chọn truy vấn cả hai nguồn và đọc trích đoạn RFC. Crossref dùng metadata công khai với DOI, ngày công bố nếu có, tối đa ba mục và bỏ DOI trùng. Truy vấn hai nguồn có thể trả một phần khi một nguồn lỗi, không tự động thử lại khi HTTP 429. Độ trễ của hai nguồn có ngân sách riêng trong một lượt gửi. [Crossref API](https://www.crossref.org/documentation/retrieve-metadata/rest-api/) · [Giới hạn API](https://www.crossref.org/documentation/retrieve-metadata/rest-api/access-and-authentication/)

Đọc tài liệu hiện chấp nhận đúng `https://www.rfc-editor.org/rfc/rfc<id>.txt`, khớp số RFC trong phần đầu tệp và trích Abstract. WinHTTP dừng ở byte cap phần đầu, không điều hướng WebView. Dấu thời gian truy xuất tách khỏi ngày công bố; nguồn và URL chuẩn hiển thị cạnh nội dung. Phạm vi hiện tại có UI tra cứu đa nguồn theo danh mục và đọc tài liệu thuộc origin cố định. General Web Search, URL mở, tổng hợp bằng model, toàn văn và lưu báo cáo vẫn ở roadmap. [Ví dụ RFC Editor](https://www.rfc-editor.org/rfc/rfc9110.txt)

## Wikipedia từ V14

Người dùng mở Tra cứu Wikipedia, xem tên miền và nhập riêng một chủ đề công khai. Nút gửi chạy `search_public_encyclopedia` từ cửa sổ `main`. Windows dùng WinHTTP HTTPS trên một trong hai host cố định `vi.wikipedia.org` và `en.wikipedia.org`. Chat, model, dữ liệu thiết bị và bản hội thoại lưu không được dùng làm query. Giao diện hiển thị URL nguồn ở dạng văn bản để chuyển sang trình duyệt theo chủ ý người dùng. Android trả trạng thái chưa hỗ trợ cho IPC này.

Backend giới hạn query 192 byte, chặn ký tự điều khiển và mẫu địa chỉ/đường dẫn đơn giản, rồi percent-encode toàn bộ giá trị query. Có timeout theo lượt, byte cap 32 KiB, tối đa 3 nguồn, tắt redirect, cookies, proxy và authentication. Cancel đặt cờ trên worker và có hiệu lực ở các điểm kiểm giữa lời gọi WinHTTP đồng bộ. Dữ liệu gửi trước khi cancel không thể thu hồi. Nhật ký runtime không ghi query hay kết quả.

MediaWiki xếp hạng kết quả. Milan sắp theo trường `index`, bỏ trùng `pageid` và sinh URL trích dẫn từ host đã chọn cùng ID số. `explaintext` được render dưới dạng text. Trích đoạn thiếu vẫn giữ tiêu đề và URL. Thời điểm hiển thị là mốc truy xuất, vì provider này chưa có ngày xuất bản đáng tin cậy. Query có thể chứa thông tin cá nhân dù vượt qua validator, nên giao diện hiển thị đích và yêu cầu người dùng tự xem nội dung trước khi gửi. [MediaWiki Search](https://www.mediawiki.org/wiki/API%3ASearch_and_discovery) · [TextExtracts](https://www.mediawiki.org/wiki/Extension:TextExtracts) · [API etiquette](https://www.mediawiki.org/wiki/API%3AEtiquette)

Tìm web tổng quát, tự viết/refine query, tải trang tùy ý, tổng hợp nhiều nguồn và RAG cần thêm hợp đồng provider và nghiệm thu riêng. Mốc này cung cấp tìm kiếm bách khoa với nguồn gốc có thể kiểm tra.

## Phương án tìm web tổng quát từ V13.2

Đối chiếu cho V15.1 xác nhận SearXNG cần instance cho phép trả JSON. Nhiều instance công cộng tắt định dạng này. Brave yêu cầu khóa API, kích hoạt gói và thẻ thanh toán dù có credit. Lượt này chỉ chạy lại provider hiện có. Chưa cấu hình một instance SearXNG được duyệt hay kết nối Brave. [SearXNG Search API](https://docs.searxng.org/dev/search_api.html) · [Brave Quickstart](https://api-dashboard.search.brave.com/documentation/quickstart)

| Phương án | Điều kiện sử dụng |
|---|---|
| SearXNG do người dùng cấu hình | Dùng API search có JSON được instance cho phép. Nguồn engine và retention do người quản lý instance quyết định. Kiểm tra điều khoản trước khi kết nối. [SearXNG Search API](https://docs.searxng.org/dev/search_api.html) |
| Brave Search API tùy chọn | Yêu cầu API key của người dùng. Kiểm quota, điều khoản dùng lại kết quả và chi phí trước khi bổ sung. [Brave Search API](https://brave.com/search/api/) |
| Tìm bằng trình duyệt | Là handoff do người dùng chọn. Milan chỉ xác nhận đã tìm thấy nguồn khi có bằng chứng truy xuất. |

Adapter nên tách kết quả tìm kiếm khỏi retrieval đọc trang. Giữ HTTPS, kiểm URL và mạng đích trước khi kết nối và khi redirect, giới hạn response và dừng nếu đích vượt phạm vi. Truy cập địa chỉ riêng cần capability riêng. Thử offline, HTTP 429, hủy, trùng nguồn, redirect, URL trích dẫn và nội dung trang có prompt injection trước khi mở truy xuất tổng quát.
