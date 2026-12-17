# Thiết kế đọc tài liệu và tạo sản phẩm

Lưu trữ V12 tìm metadata trong scope từ picker Windows hoặc SAF. Quyền metadata không bao gồm quyền đọc nội dung. Bước thử kế tiếp cho người dùng chọn tệp TXT hoặc Markdown tổng hợp, đồng ý đọc nội dung, giới hạn byte, mã hóa và thời gian, rồi trích dẫn đoạn bằng vị trí. Trình đọc PDF và file Office chỉ được mở rộng sau khi kiểm parser, archive expansion, lỗi từng tệp và thu hồi scope. Nội dung tài liệu không được nạp làm system prompt hay điều kiện cấp quyền.

Truy hồi đầu tiên dựa trên văn bản và vị trí. Embedding cục bộ có thể bổ sung khi có đo RAM, index cost và phiên bản mô hình. Lịch sử index cần retention, xóa được và kiểm thay đổi tệp. Luồng tạo sản phẩm mở rộng từ preview TXT/Markdown tới save-as có thư mục đích và quyền ghi riêng. Bước ghi có xác minh kích thước/định dạng, xử lý xung đột tên và giữ mặc định không ghi đè. [Storage hiện có](STORAGE_AND_CLEANUP_ARCHITECTURE.md) · [Threat model](AI_THREAT_MODEL.md)
