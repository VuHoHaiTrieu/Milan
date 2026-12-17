# Kiểm toán kỹ thuật AI V14

Ngày 2026-12-17. Baseline sản phẩm `58c3dad7f6d4c60a84a05b3fe8c9dcf3c6585542`. Các đường dẫn build, cache Cargo/npm/Gradle, Android SDK, TEMP, hồ sơ WebView nghiệm thu, runtime và kho model hiện dùng môi trường `D:/MilanTools`. D còn khoảng 61 GiB. Các mẫu C từ 0 đến khoảng 16 MiB. Host Windows build 26200, Intel Core i5-1340P và Iris Xe tích hợp. Không lấy được số VRAM riêng đáng tin cậy. Benchmark V13 mới ghi RAM trống 4.001–4.240 MiB và commit headroom 4.696–4.901 MiB ngay trước hai lượt thử. [Kết quả tournament](MODEL_TOURNAMENT.md)

| Thành phần | Bằng chứng hiện có |
| --- | --- |
| Qwen2.5-1.5B-Instruct Q4_K_M | 1.117.320.736 byte; SHA-256 `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e`; ngưỡng cold start 2.700 MiB |
| Qwen3-4B-Instruct-2507 Q3_K_M | 2.075.618.016 byte; SHA-256 `35295e9a0a42eff5ebc592412c754991c0b6cc36bf4f282b2a491b211476752d`; ngưỡng cold start 3.400 MiB |
| Runtime | llama.cpp `b13171`, Windows x64 CPU AVX2, context 3.072 token, batch 128, 4 luồng, GPU offload 0. KV cache theo mặc định của bản ghim, chưa đo bộ nhớ riêng. Cả tệp model và runtime được kiểm danh tính trước khi nạp. |
| Tài nguyên | Kiểm cả RAM và commit, warm headroom 768 MiB, idle 40 giây, retry Balanced sau 120 giây, Job Object riêng. Lỗi low-memory từng tái hiện với khoảng 2.324 MiB RAM còn lại. |
| Chat | Mỗi lượt tối đa 1.024 byte, tối đa 3 cặp trong 800 byte ngữ cảnh trước, 192 token đầu ra, temperature 0,2, tắt thinking, chat template từ GGUF. Stream SSE có điều kiện kết thúc, hỗ trợ kết quả một phần và Stop. |
| Tools | Device planner gửi đề xuất typed, Rust đối chiếu quyền/phạm vi, collector hoặc action registry trả bằng chứng. Auto dùng kế hoạch đọc xác định. Cảm biến thiếu dữ liệu xuất trạng thái phù hợp và mốc lấy mẫu nếu có. |
| Thực thi | V13 xác nhận `set_text` và `invoke` trong scratchpad app-owned với hậu kiểm Win32 độc lập. Điều khiển ứng dụng Windows bên thứ ba và Android AI runtime vẫn cần nghiệm thu. |

### Phân loại lỗi

- **Chất lượng model.** Trên cùng prompt bài toán 8 × 6 − 13, V13 trả 5 từ 1.5B và 45 từ 4B. Stream kết thúc bình thường. Điều này tái hiện sai số đầu ra dưới cấu hình hiện tại, chưa cô lập được mức ảnh hưởng của prompt, quantization và sampling. Hai bài viết VI/EN được lưu để chấm thủ công. Lỗi 1.5B viết mâu thuẫn lịch thứ Ba ở V13 là một ca riêng.
- **Ngữ cảnh.** Baseline 1.5B nhớ nhãn tổng hợp. Lượt nhắc lại của 4B trả `lowMemory` trước delta đầu tiên dù trạng thái trước khi gửi là `running`. Lượt này chưa đủ để đánh giá khả năng nhớ của 4B. Guard kiểm lại tài nguyên khi lấy lease.
- **Router và quyền.** Một bản V13 trước đó có thể trình bày “đã thực thi” dù không trả bước. Router Chat hiện chặn trực tiếp mẫu Notepad đã biết. Auto V14 tách yêu cầu hỗn hợp theo câu lệnh chỉ đọc có kiểu và gửi riêng phần diễn giải vào Chat. Độ bao phủ ngôn ngữ ngoài mẫu vẫn cần tập held-out.
- **Xác minh.** Một đề xuất có đúng JSON vẫn có thể dừng trước bước hậu kiểm. Chỉ biên nhận collector, read-back hoặc trạng thái tác vụ xác minh mới đủ chứng minh thao tác. Ca app-owned và ca native có dữ liệu tiền cảnh/đích riêng trong log V13. [Hồ sơ V13](V13_HANDOFF.md)
- **Năng lực.** Archive V14 tái mở bản chụp text đã lưu. Memory cá nhân hóa, phục hồi ngữ cảnh model, RAG và tìm kiếm trên nhiều nguồn chưa triển khai. Wikipedia dùng IPC độc lập có sự kiện gửi trực tiếp của người dùng. [Web Search](WEB_SEARCH_ARCHITECTURE.md)
