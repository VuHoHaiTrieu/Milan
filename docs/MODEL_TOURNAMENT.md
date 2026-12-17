# Model tournament V14

## V15.1 · Model-only và Chat có phép tính

Trên mã `de395dd`, test Rust gọi đúng hai Qwen đã ghim qua route SSE văn bản, tách khỏi Auto và Chat calculator. Mỗi model nhận ba câu với lịch sử rỗng. Biểu thức 8 × 6 − 13 dùng prompt tiếng Anh. Hai câu sau yêu cầu chỉ trả số.

| Câu | Qwen2.5-1.5B | Qwen3-4B |
| --- | --- | --- |
| 8 × 6 − 13 | 43, 645 ms | Có phép tính và kết quả 35, 4.032 ms |
| (19 − 7) ÷ 3 | 6, 671 ms | 4, 3.424 ms |
| 15% của 80 | 12, 719 ms | 12, 3.471 ms |

Strict exact match theo toàn bộ chuỗi là 1/3 và 2/3. 4B tính đúng câu đầu và diễn giải thêm. Đây là ba bài mẫu do đội phát triển chọn, không đại diện cho số học tổng quát. Chat tích hợp calculator tính ra 35 qua UI trên bản cuối và có biên nhận typed. Hai model dùng cấu hình và ngưỡng RAM/commit đang ghim. Chưa thay đổi cấu hình inference, tải ứng viên, train hoặc chọn model thắng. [Log và giới hạn](RUNTIME_ACCEPTANCE.md)

## V15.0 · Workflow Auto và đối chứng model trên `52e4cc9`

| Phép đo trên Windows | V14.1 | V15.0 |
| --- | --- | --- |
| Sáu câu phân tích VI/EN | 0 kế hoạch nhiều nguồn | 6/6 chọn đúng tập adapter và phạm vi; 2 đủ, 4 có phần thiếu |
| Ba câu trộn thao tác ngoài phạm vi | 0 bước | 0 bước |
| Calculator validation | 12/12 | 12/12 |
| Chat 8 × 6 − 13, kỳ vọng 35 | 1.5B trả 5, 4B trả 45 | 1.5B trả 5 sau 3.974 ms, 4B trả 45 sau 8.167 ms |
| Nhắc nhãn Cầu Giấy | Cả hai đúng | Cả hai đúng; 1.626 ms và 4.379 ms |
| VI không dấu và email EN | Chấm tay với cùng fixture | 1.5B khoảng 13,2 s / 5,0 s, 4B khoảng 24,3 s / 10,9 s. 1.5B còn lời dẫn không dấu và vượt hai câu. 4B dùng tiếng Việt có dấu với hai câu. Cả hai giữ đúng ngày tiếng Anh. |

Mỗi model chạy sáu lượt tuần tự. 1.5B có thời gian thấp hơn trong mẫu này. 4B giữ ràng buộc ngôn ngữ tốt hơn ở ca VI đã thử. Các mốc là độ trễ quan sát của một lượt, chưa có peak RAM/VRAM theo tiến trình, benchmark nhiều lượt hay phép chấm độc lập. Corpus 26 ca tổng hợp gồm 27 lượt khác nhau sau chuẩn hóa. Chưa chạy training dry-run, fine-tune hoặc weights mới. [Phần cứng và ứng viên](MILAN_COGNITIVE_ENGINE.md) · [Log](RUNTIME_ACCEPTANCE.md)

## V14.1 · Đối chiếu V14 với `e44df86`

Hai model chạy cùng 6 lượt trong corpus Chat. Trên phép tính 8 × 6 − 13, Chat vẫn trả 5 và 45 như V14. Auto native trả 35 qua evaluator và qua 12/12 ca validation, gồm 9 kết quả số/đẳng thức/đơn vị và 3 yêu cầu bị từ chối làm rõ. Kết quả này đo công cụ trong phạm vi đã hỗ trợ, chưa cho biết độ chính xác bài toán tự do.

| Ca | V14 `8820c1c` | V14.1 `e44df86` |
| --- | --- | --- |
| VI không dấu, yêu cầu trả lời có dấu | Cả hai trả không dấu | Hai bản nháp có dấu. 1.5B còn lời dẫn không dấu và vượt hai câu. 4B có đúng hai câu và giải thích nguồn điện. |
| Thời gian ca VI có kiểm tra dấu | 1.5B 10.491 ms, 4B 15.883 ms | 1.5B 14.154 ms, 4B 25.585 ms. UI đợi kết quả kiểm chứng trước khi phát bản nháp. |
| Nhắc lại nhãn Cầu Giấy | 2.200 ms / 4.532 ms, đúng | 1.708 ms / 4.197 ms, đúng |
| Email đổi Monday → Tuesday | Giữ đúng ngày trong cả hai lượt | Giữ đúng ngày trong cả hai lượt. 1.5B còn template chào/kết thư, 4B lặp lại điều kiện về ngày. |
| Notepad trong Chat | 0 bước và 0 delta | 0 bước và 0 delta |

Các số thời gian là một lượt mỗi model trên host, chưa có phép đo peak RAM theo tiến trình hoặc chấm độc lập. 1.5B phản hồi nhanh hơn trên mẫu này. 4B đáp ứng tốt hơn ràng buộc số câu ở ca VI đã thử. Chưa có model thắng tổng thể. [Log V14.1](RUNTIME_ACCEPTANCE.md) · [Shortlist](AI_MODEL_RESEARCH.md)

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
