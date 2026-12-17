# Thiết kế Deep Research

## V16 · Đối chiếu RFC với trích dẫn theo dòng

Backend xác thực cả hai URL RFC trước khi gửi yêu cầu đầu tiên. Tài liệu văn bản từ RFC Editor được giới hạn 768 KiB mỗi nguồn, kiểm MIME, UTF-8 và số RFC trong phần đầu. Parser ưu tiên phần thân sau mục lục. Lexical retrieval dùng chung với tài liệu cục bộ, chọn tối đa hai trích đoạn mỗi nguồn, kèm dòng đầu/cuối và từ khóa khớp. Từ khóa chung được tính từ bằng chứng đã chọn. Kết quả nêu riêng nguồn không đọc được hoặc không có đoạn khớp. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Báo cáo Markdown được dựng từ kết quả có nguồn do backend trả. Trước khi lưu, người dùng chọn đích trong hộp thoại native tách khỏi Chat. Mã lưu thuộc một snapshot, hết hạn sau 10 phút và dùng một lần. Backend mở thư mục đã ghim, chỉ tạo tệp mới và đọc lại trên cùng handle. Tệp không đủ điều kiện qua bước đọc lại được báo chưa hoàn chỉnh. Tổng hợp lập luận bằng model, tải URL tùy ý và đọc các kết quả tìm web đầy đủ còn ở roadmap.
## Các chế độ Research còn trong thiết kế

Bước lập phạm vi nhận mục tiêu và thời điểm người dùng quan tâm. Trước khi gửi, người dùng xem phạm vi, nguồn provider, các truy vấn cần gửi và ngân sách. Bộ điều phối thăm dò, mở nguồn được phép, trích đoạn và đối chiếu tuyên bố. Mọi kết luận gắn ID nguồn từ receipt retrieval. Bộ xác minh dẫn ID thực sang URL của receipt và giữ trạng thái tranh luận, thiếu bằng chứng hoặc bị giới hạn truy cập. Tác vụ trả kết quả một phần khi hết ngân sách hoặc khi người dùng dừng.

Thử Quick Search trước, rồi Standard Research thêm nhiều nguồn và bước đối chiếu. Extended Research cần giới hạn tài nguyên và thử độ chính xác trích dẫn trên tập độc lập. So các bản lưu nguồn và ghi ngày kiểm, tuyên bố không nhất quán và lý do chọn bằng chứng. Kết quả là văn bản và nguồn để người dùng đọc. Ghi báo cáo ra tệp cần thao tác riêng trong thư mục đích đã chọn. [Web Search](WEB_SEARCH_ARCHITECTURE.md) · [Threat model](AI_THREAT_MODEL.md)
