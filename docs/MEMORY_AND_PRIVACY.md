# Ngữ cảnh và quyền riêng tư

V15 nâng kho hội thoại lên schema 2. Schema 1 vẫn đọc được và ghi lại ở phiên bản mới trong lần lưu hoặc sửa tiếp theo. Có nút **Tiếp tục hội thoại**, cùng chức năng đổi tên, tìm, lưu cập nhật và xóa. Sau khi người dùng mở bản đã lưu, backend thu hồi preview riêng của phiên trước và nạp tối đa ba cặp văn bản trong ngân sách 800 byte vào Chat. Bản sao chỉ giữ các lượt Chat đã hoàn thành không có bước thiết bị; danh sách app, quyền, kết quả collector và trạng thái task không được phục hồi. Lưu vẫn cần nút xác nhận và dùng khóa localStorage ghi trong một lần. Chưa thử khôi phục sau sự cố ghi ổ đĩa hoặc chuyển sang profile khác. [Checkpoint V15](MILAN_COGNITIVE_ENGINE.md)

V14.1 lưu một lựa chọn **Ngắn gọn** hoặc **Chi tiết** sau thao tác **Lưu sở thích**. Record schema 1 chứa enum, thời gian và provenance `user` trong profile WebView. Người dùng có thể xem lại, đổi và xóa. Chỉ enum được đưa vào prompt Chat để điều chỉnh độ dài khi câu hỏi chưa chỉ định định dạng. Ưu tiên này tách khỏi bản sao hội thoại, dữ liệu thiết bị và quyền thao tác. [Checkpoint V14.1](V141_INTELLIGENCE_CHECKPOINT.md)

Backend giữ tối đa ba cặp hỏi/đáp Chat đã hoàn thành, 800 byte UTF-8 tổng cộng, trong RAM. Mỗi phần đưa vào ngữ cảnh giữ tối đa 400 byte và cắt theo ranh giới ký tự. UI giữ tối đa 12 lượt trong phiên bằng cùng giới hạn V12. Thiết bị có ngữ cảnh hạng và receipt riêng có hạn 120 giây. Bằng chứng thiết bị không được đưa vào Chat. Dữ liệu Chat không được dùng để cấp scope hay chuẩn bị task thiết bị.

Xóa cuộc trò chuyện xóa ngữ cảnh trong bộ nhớ, thu hồi preview của cửa sổ và yêu cầu thu hồi tiến trình model thuộc Milan để bỏ trạng thái prompt còn trong runtime. Chat tắt tái sử dụng prompt ở yêu cầu llama.cpp. Nội dung Chat, delta, phản hồi và mã xác thực loopback không ghi vào log của Milan. Fixture benchmark chỉ sử dụng câu hỏi tổng hợp trên ổ D.

V14 thêm **Hội thoại đã lưu**. Phiên đang dùng ở RAM. Sau khi bấm **Lưu bản trò chuyện**, WebView ghi tối đa 8 bản vào một khóa localStorage schema 1. Mỗi bản có câu hỏi và câu trả lời chat đã hoàn thành, với 0 bước thiết bị. Người dùng có thể đọc lại hoặc xóa từng bản. Mục quá 30 ngày bị loại ở lần truy cập kho tiếp theo. Dữ liệu dựa vào quyền profile WebView, chưa mã hóa riêng bởi Milan. Wikipedia và bằng chứng thiết bị nằm ngoài kho này.

Tiếp tục ngữ cảnh model sau restart, quản lý nhiều hội thoại đang hoạt động, migration giữa schema và bộ nhớ sở thích dài hạn cần thêm triển khai. Bản lưu dùng để đọc lại và tách khỏi bối cảnh suy luận, dataset và hệ thống cấp quyền.
