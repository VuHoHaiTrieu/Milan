# Đánh giá mô hình cục bộ V13

Hai mô hình gốc Qwen2.5-1.5B-Instruct và Qwen3-4B-Instruct-2507 công bố Apache-2.0. Định danh bản GGUF được ghim theo kích thước và SHA-256 trong runtime. Bộ cài Milan hiện dùng các asset đã được cấp phép tồn tại riêng trên D. [Giấy phép Qwen2.5](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct/blob/main/LICENSE) · [Giấy phép Qwen3](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507/blob/main/LICENSE)

V12 xác nhận Qwen2.5 chọn công cụ xếp hạng dung lượng app trên EXE `283c13b`. Với Qwen3, phép đo riêng chọn đúng hai bước trong trạng thái UIA tổng hợp, còn test foreground chưa cho phép hoàn tất tác vụ. EXE `d884115` báo `lowMemory` cho cả hai model khi build Android đang chạy. Mẫu host sau lượt build còn 1.953 MiB RAM và 2.680 MiB commit, dưới hai ngưỡng cold start. Phép đo hệ thống này thuộc cùng đợt thử, khác thời điểm lấy mẫu tức thời bên trong worker. [Benchmark V12](AI_ACCURACY_BENCHMARK.md) · [Provider](AI_PROVIDER_ARCHITECTURE.md)

Benchmark V13 đối chiếu hội thoại VI/EN, follow-up từ văn bản tổng hợp, xuất delta trước khi hoàn tất, Stop và phân tách Chat với Thiết bị. Giữ các corpus planner V8–V12. Các lượt thử do cùng sprint chọn thuộc bộ phát triển, cần tập held-out và người đánh giá độc lập để kết luận chất lượng rộng hơn.

Trên EXE `58c3dad`, 1.5B nhớ nhãn đã cung cấp và trả câu hỏi về RAM. Mẫu email của 1.5B tự mâu thuẫn về lịch thứ Ba. 4B trả đúng yêu cầu của cùng prompt email trong một lượt riêng và không đưa thêm lý do. Hai model đều thực hiện ghi chú app-owned với hậu kiểm Win32 độc lập. Đây là bằng chứng trên các mẫu đã chạy. [Kết quả chi tiết](AI_ACCURACY_BENCHMARK.md) · [Computer Use](COMPUTER_USE_SECURITY.md)
