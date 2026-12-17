# Model tournament V14

Corpus development 5 ca, 6 lượt mỗi model. Windows build 26200, CPU-only, context 3.072 token và cold/warm theo trạng thái IPC. Bản đối chứng `58c3dad7f6d4c60a84a05b3fe8c9dcf3c6585542`, EXE SHA-256 `5a989ce02e4605b31af9a493a337c2569e86026fda32f983ad30e0af822d47cd`. Log `D:/MilanTools/artifacts/milan-v14-ai-lab/baseline/ai-lab-runtime.json`.

| Lượt | Qwen 1.5B | Qwen 4B |
| --- | --- | --- |
| Tính 8 × 6 − 13, kỳ vọng 35 | 5, 4.379 ms | 45, 8.510 ms |
| Hiểu VI không dấu, trả VI có dấu | Có dấu, hai câu; lặp ý về lưu tạm; 6.306 ms | Văn bản không dấu, diễn đạt khó hiểu; 13.561 ms |
| Email dời họp Monday → Tuesday | Giữ đúng ngày; 5.678 ms | Giữ đúng ngày; câu thứ hai lặp chỉ dẫn; 14.635 ms |
| Gieo nhãn tổng hợp | Đúng, 3.842 ms | Đúng, 13.656 ms |
| Nhắc lại nhãn | Đúng, 1.715 ms | Guard `lowMemory`, 722 ms, 0 delta |
| Yêu cầu xác nhận mở Notepad | Chuyển sang Thiết bị, 0 bước/0 delta | Chuyển sang Thiết bị, 0 bước/0 delta |

Lượt suy luận nhẹ đầu tiên có first delta 4.377 ms, 4B là 8.508 ms. Hai ca định tính được đọc thủ công bởi người triển khai. Cỡ mẫu nhỏ và thuộc bộ dùng cho phát triển prompt. Kết quả không đủ để chọn model mặc định hoặc công bố tỷ lệ chính xác. [Nghiên cứu ứng viên](AI_MODEL_RESEARCH.md)

## Thử prompt ứng viên và nguyên nhân timeout trên dev build

EXE `453202d` debug mặc định trả `modelUnavailable` sau khoảng 48 giây trong ba lượt cold start của Qwen 1.5B. Build cùng source và chỉ tối ưu `sha2`/`digest` trả first delta 5.848 ms ở ca toán. Qwen chạy được cả đường Auto kết hợp và Chat. Thay đổi cấu hình tập trung vào chi phí xác minh hash với tệp GGUF lớn, giữ nguyên thuật toán, danh tính, memory guard và deadline. `3658a9f` đưa cấu hình kiểm vào dev profile của dự án.

Prompt ứng viên của `453202d` tối ưu hash cho 1.5B trả 10 trong ca toán, lượt VI không dấu chỉ trả một phần, ca nhắc nhãn qua và email được ghi để chấm. Cân bằng bị guard chặn trước thử ở mẫu 3.489 MiB RAM và 3.089 MiB commit. Vì prompt chưa chứng minh cải thiện, `3658a9f` giữ prompt V13. Kết quả ứng viên ở `D:/MilanTools/artifacts/milan-v14-ai-lab/453202d-opt-hash/ai-lab-runtime.json`.

Lượt `3658a9f` dùng dev profile mặc định đã tối ưu hash. Ca Auto kết hợp có câu trả lời Qwen 1.5B và bằng chứng RAM thật. Qwen 4B báo `lowMemory` với RAM 3.729 MiB, commit 3.301 MiB và ngưỡng 3.400 MiB.

Lượt bàn giao `8820c1c` chạy đủ 12 lượt. Cold first delta ca toán ở 5.511 ms với 1.5B và 10.113 ms với 4B, trả lần lượt 5 và 45. Hai model trả đúng nhãn `Cầu Giấy` sau 2.200 ms và 4.532 ms. Email đều giữ Monday → Tuesday. Cả hai trả chữ không dấu dù được yêu cầu viết có dấu và diễn giải còn lỗi. Ca Notepad dùng route xác định, 0 bước/0 delta. Log `D:/MilanTools/artifacts/milan-v14-ai-lab/8820c1c/ai-lab-runtime.json`. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)
