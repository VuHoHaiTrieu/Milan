# Nghiên cứu model và độ tương thích

Kiểm tra ngày 2026-12-17. Thứ tự thử dưới đây dựa trên chi phí bộ nhớ và khả năng chạy kiểm đối chiếu trên CPU hiện tại. Xác minh nhà phát hành, kiến trúc và biến thể GGUF trước khi lấy weights. Tên kiến trúc đã xuất hiện ở bản nguồn llama.cpp ghim là tín hiệu cho thử nghiệm, còn cấu hình quant, chat template, predictor và encoder cần một lượt nạp thật cho đúng bản build. [llama.cpp b13171](https://raw.githubusercontent.com/ggml-org/llama.cpp/b13171/src/llama-arch.cpp)

| Ưu tiên | Model | Bằng chứng tương thích và bước tiếp theo |
| --- | --- | --- |
| Đối chứng | Qwen2.5-1.5B-Instruct Q4_K_M, Qwen3-4B-Instruct-2507 Q3_K_M | Hai GGUF Apache-2.0 chạy native SSE trên Windows. Có so sánh trên cùng prompt. [Audit](AI_TECHNICAL_AUDIT.md) · [Tournament](MODEL_TOURNAMENT.md) |
| 1 | Qwen3.5-2B | Model gốc Apache-2.0, kiến trúc `qwen3_5` với text/image. GGUF Q4_K_M khoảng 1,29 GB theo bản chuyển đổi cộng đồng. Thử text, token template và parsing SSE trước, rồi mới đo encoder rời. [Model card](https://huggingface.co/Qwen/Qwen3.5-2B) · [Metadata GGUF](https://huggingface.co/AaryanK/Qwen3.5-2B-GGUF) |
| 2 | Qwen3.5-4B | Apache-2.0. Ứng viên Balanced cần xác minh dung lượng, SHA, cold start và peak RAM trước khi so với Qwen3-4B. [Model card](https://huggingface.co/Qwen/Qwen3.5-4B) |
| 3 | Gemma 4 E2B IT | Apache-2.0, `gemma4`. Ggml-org liệt kê Q4_0 2,84 GB cho file text chính, chưa tính các thành phần khác. Thử sau Qwen 2B vì kích thước và mục tiêu CPU hiện tại. [Model card](https://huggingface.co/google/gemma-4-E2B-it) · [GGUF ggml-org](https://huggingface.co/ggml-org/gemma-4-E2B-it-GGUF) |
| Hoãn trên host hiện tại | Qwen3.5-9B, Gemma 4 E4B IT và các dòng Qwen 27B trở lên | Có ứng viên lớn hơn nhưng ngân sách host hiện tại ưu tiên 2B/4B và đo peak RAM. [Qwen 9B](https://huggingface.co/Qwen/Qwen3.5-9B) · [Gemma E4B](https://huggingface.co/google/gemma-4-E4B-it) · [Danh mục Qwen](https://huggingface.co/Qwen/models) |

Kích thước tệp chỉ là chi phí lưu trữ. Admission phải đo resident RAM, commit, chi phí KV, lần nạp lạnh/ấm, CPU và các nguồn đã chạy song song. Android cần đo riêng trên máy arm64 thực. Không có ứng viên mới nào được nạp hoặc chọn làm mặc định trong checkpoint này. [Tiêu chí promotion](MODEL_PROMOTION_POLICY.md)
