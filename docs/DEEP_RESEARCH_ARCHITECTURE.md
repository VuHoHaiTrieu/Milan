# Thiết kế Deep Research V13.2

Bước lập phạm vi nhận mục tiêu và thời điểm người dùng quan tâm. Trước khi gửi, người dùng xem phạm vi, nguồn provider, các truy vấn cần gửi và ngân sách. Bộ điều phối thăm dò, mở nguồn được phép, trích đoạn và đối chiếu tuyên bố. Mọi kết luận gắn ID nguồn từ receipt retrieval. Bộ xác minh dẫn ID thực sang URL của receipt và giữ trạng thái tranh luận, thiếu bằng chứng hoặc bị giới hạn truy cập. Tác vụ trả kết quả một phần khi hết ngân sách hoặc khi người dùng dừng.

Thử Quick Search trước, rồi Standard Research thêm nhiều nguồn và bước đối chiếu. Extended Research cần giới hạn tài nguyên và thử độ chính xác trích dẫn trên tập độc lập. So các bản lưu nguồn và ghi ngày kiểm, tuyên bố không nhất quán và lý do chọn bằng chứng. Kết quả là văn bản và nguồn để người dùng đọc. Ghi báo cáo ra tệp cần thao tác riêng trong thư mục đích đã chọn. [Web Search](WEB_SEARCH_ARCHITECTURE.md) · [Threat model](AI_THREAT_MODEL.md)
