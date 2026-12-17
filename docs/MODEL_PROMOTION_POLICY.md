# Tiêu chí chọn model và rollback

1. Ghim ID, license, quant, nguồn chuyển đổi, phiên bản llama.cpp, kích thước và SHA-256. Ghi hồ sơ CPU/OS và cách nạp lại. Đối chiếu model với các nền tảng thực tế trước khi chấp nhận một mức tài nguyên.
2. Chạy hai đối chứng đang dùng và ứng viên trên cùng câu hỏi tổng hợp theo nhóm VI/EN. Cố định dataset, cấu hình suy luận và timestamp. Chạy tách build, lưu cold/warm, first delta, tổng thời gian, peak RAM/commit, cancellation, thiếu RAM và tỷ lệ lỗi.
3. Quét hồi quy ranh giới quyền, lệnh không có bước xác minh, dữ liệu riêng tư và đưa nội dung nguồn qua Chat. Mọi tác động đều phải có hậu kiểm phù hợp. Đo các tác vụ ngoài bộ phát triển qua bộ held-out và người chấm độc lập.
4. Chỉ đổi mặc định khi cải thiện đúng năng lực đã định, giữ các gác cửa hiện hành, đủ ngân sách tài nguyên và có xác nhận độc lập. Giữ định danh fallback đã kiểm. Rollback bằng cấu hình/bản ứng dụng ghim trước, kiểm lại hash và chạy benchmark sau rollback.

AI Lab hiện đo và kiểm corpus phát triển. Training, feedback từ người dùng, backend chọn ứng viên mới và đánh giá độc lập còn ở roadmap. [Hồ sơ benchmark](MODEL_TOURNAMENT.md)
