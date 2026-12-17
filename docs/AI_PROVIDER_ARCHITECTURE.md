# Bộ cung cấp AI trong Milan

V14 thêm hợp đồng Rust `chat::Provider` cho tên và streaming. Khối hội thoại nhận provider qua hợp đồng chung. Adapter hiện hành giữ vòng đời, SSE và Stop. Windows dùng llama.cpp với hai model đã ghim, Android trả trạng thái chưa hỗ trợ inference. Các bước Thiết bị vẫn dùng planner và action registry. [Kiểm toán AI](AI_TECHNICAL_AUDIT.md) · [Model ứng viên](AI_MODEL_RESEARCH.md)

Quy tắc tích hợp trả kế hoạch action ID từ văn phạm VI/EN. Qwen trên Windows dùng lại tiến trình llama.cpp b13171 được kiểm executable, DLL và GGUF trước khi nạp. Planner và Chat dùng chung lease, endpoint loopback có khóa trong RAM và chạy offline. Planner kiểm schema và menu tool. Chat tiếp nhận delta văn bản và kiểm biên SSE. Mỗi lượt giữ một worker và một lease, mỗi runtime một tiến trình con được Milan sở hữu. [llama.cpp b13171](https://github.com/ggml-org/llama.cpp/blob/b13171/tools/server/README.md)

| Profile | Mô hình hiện cài | RAM khả dụng tối thiểu | Commit còn lại tối thiểu |
|---|---|---:|---:|
| Nhẹ | Qwen2.5-1.5B-Instruct Q4_K_M | 2.700 MiB | 2.700 MiB |
| Cân bằng | Qwen3-4B-Instruct-2507 Q3_K_M | 3.400 MiB | 3.400 MiB |
| Dùng lại tiến trình đang khỏe | Model cùng profile đã nạp | 768 MiB | 768 MiB |

Mẫu `GlobalMemoryStatusEx` trả RAM có thể dùng và lượng commit tiến trình có thể cấp thêm. Bảng điều khiển hiện cả hai số và ngưỡng cold start. Auto ưu tiên dùng tiếp model đang sẵn, rồi chọn theo tài nguyên. Nếu profile Cân bằng mất điều kiện nạp, Auto chỉ thử Nhẹ một lần với guard riêng và lùi thời điểm thử Cân bằng 120 giây. Lựa chọn model cụ thể giữ profile của người dùng. Runtime khởi động với context 3.072 token, CPU 4 luồng, batch và microbatch 128, một slot, GPU layer 0. Cấu hình KV mặc định được giữ. Idle unload sau 40 giây. [Microsoft MEMORYSTATUSEX](https://learn.microsoft.com/en-us/windows/win32/api/sysinfoapi/ns-sysinfoapi-memorystatusex)

Lượt kiểm hash và chờ listener áp dụng deadline hiện hành. Tool và chat tiếp tục dùng process handle thuộc Milan để dừng khi hủy. Lượt chat giới hạn 192 token đầu ra và vô hiệu hóa tái sử dụng prompt ngay trong yêu cầu. Khả năng điều chỉnh context dài ngắn và điều chỉnh luồng theo tải cần phép đo peak RAM, commit, KV và tốc độ riêng cho cả hai model trước khi đưa vào cài đặt. Android hiện chỉ có provider Quy tắc thiết bị. External provider, embedding, OCR, speech và vision chưa có adapter chạy sản phẩm.

Ước tính payload KV f16 tại 3.072 token dùng công thức `context × layers × KV heads × head dimension × 4 byte` cho hai tensor K/V. Qwen2.5 có 28 lớp, 2 KV head, chiều head 128 nên khoảng 84 MiB. Qwen3 có 36 lớp, 8 KV head, chiều head 128 nên khoảng 432 MiB. Mốc 1.536 token giảm một nửa payload lý thuyết. Số này chưa gồm weights, buffer tính toán, overhead và bộ nhớ của WebView2. Cần đo trên GGUF và bản server đã ghim trước khi đổi ngưỡng nạp. [Cấu hình Qwen2.5](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct/raw/main/config.json) · [Cấu hình Qwen3](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507/raw/main/config.json)
