# Ngữ cảnh và quyền riêng tư V13

Backend giữ tối đa ba cặp hỏi/đáp Chat đã hoàn thành, 800 byte UTF-8 tổng cộng, trong RAM. Mỗi phần đưa vào ngữ cảnh giữ tối đa 400 byte và cắt theo ranh giới ký tự. UI giữ tối đa 12 lượt trong phiên bằng cùng giới hạn V12. Thiết bị có ngữ cảnh hạng và receipt riêng có hạn 120 giây. Bằng chứng thiết bị không được đưa vào Chat. Dữ liệu Chat không được dùng để cấp scope hay chuẩn bị task thiết bị.

Xóa cuộc trò chuyện xóa ngữ cảnh trong bộ nhớ, thu hồi preview của cửa sổ và yêu cầu thu hồi tiến trình model thuộc Milan để bỏ trạng thái prompt còn trong runtime. Chat tắt tái sử dụng prompt ở yêu cầu llama.cpp. Nội dung Chat, delta, phản hồi và mã xác thực loopback không ghi vào log của Milan. Fixture benchmark chỉ sử dụng câu hỏi tổng hợp trên ổ D.

Lịch sử ghi đĩa, tiếp tục sau restart và bộ nhớ sở thích dài hạn cần màn điều khiển bật riêng, retention và xóa có kiểm chứng. Thiết kế lưu trữ cần migration, chống ghi đè trên lỗi, bảo vệ profile và một chế độ tạm thời. Nguồn trích từ tài liệu hoặc web cần provenance và không được biến thành sở thích hay grant theo mặc định.
