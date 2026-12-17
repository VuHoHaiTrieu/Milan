# Hội thoại cục bộ V13

Người dùng chọn **Thiết bị** hoặc **Trò chuyện** tại ô gửi. Thiết bị giữ giới hạn 512 byte và kết quả có bằng chứng. Chat gửi tối đa 1.024 byte văn bản mỗi lượt đến Qwen trong runtime đã có. System prompt, vai trò user/assistant và nội dung chat được mã hóa thành JSON. Chat không mang tool schema và không có app handle, collector hay đường thực thi.

Khi một yêu cầu trực tiếp khớp nhóm thao tác thiết bị đã nhận diện, Chat dùng kết quả xác định và cho người dùng chuyển sang Thiết bị để xem xét. Yêu cầu tìm web trực tiếp đã nhận diện trả trạng thái capability chưa khả dụng. Các nhánh này không gọi Qwen. Câu hỏi kiến thức như “Giải thích cách mở Notepad” tiếp tục trong Chat. Quy tắc này giảm xác nhận bằng lời cho các mẫu đã kiểm, còn việc đánh giá các cách nói khác vẫn cần corpus độc lập.

Backend nhận SSE qua WinHTTP trong cùng loopback. Bộ đọc chờ dòng UTF-8 hoàn chỉnh, giới hạn 8 KiB mỗi dòng, 256 KiB dữ liệu giao thức và 4 KiB văn bản. UI chỉ nhận phần `content` cho mã yêu cầu đang đợi. Tool/function call làm lượt lỗi. Cần nhận lý do kết thúc và dấu kết thúc stream trước khi một lượt được coi là hoàn thành. Khi dừng hoặc lỗi sau khi nhận nội dung, phần đã nhận hiển thị cùng trạng thái. Lượt cắt ngắn không trở thành ngữ cảnh kế tiếp. [Giao thức llama.cpp](https://github.com/ggml-org/llama.cpp/blob/b13171/tools/server/README.md)

Composer giữ Vietnamese IME, Shift+Enter và nút Stop. Người dùng có thể nạp lại câu hỏi trước vào ô nhập để sửa và gửi. Bản đầu hiển thị văn bản đã escape với xuống dòng nguyên gốc và không tải nội dung do model dẫn. Markdown code/table, copy có phản hồi, danh sách hội thoại cục bộ và mode Auto/Think/Research còn backlog. [Giới hạn và quyền riêng tư](MEMORY_AND_PRIVACY.md)
