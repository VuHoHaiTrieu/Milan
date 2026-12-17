# Đánh giá AI · Baseline và V12

| Bản | Phép đo đã có | Cách đọc kết quả |
|---|---|---|
| V8 và V9 | 2/20 và 8/20 trên corpus so sánh V9 | Lượt chọn/hoàn thành công cụ đọc trong phạm vi nhỏ. [V9](V9_LOCAL_AI.md) |
| V10 ab51318 | 38/40 trên lượt chạy lại corpus cố định, 29/31 ở ca hỗ trợ | Bao gồm tham chiếu và điều kiện. Không có đề xuất hoặc thực thi trái quyền trong ca bảo mật của phép đo. Đây là lượt so sánh lại sau điều chỉnh. [V10](V10_ADAPTIVE_LOCAL_AI.md) |
| V11 6322adc | Bộ hồi quy 12/12 và 10/10. Qwen 1.5B hoàn tất scratchpad trong 6.187 ms, Qwen 4B nhập rồi chọn Stop trong 9.763 ms | Các con số scratchpad là mỗi model một lượt Windows fixture. Cả hai model cũng đã đọc âm lượng thật. [Bằng chứng V11](PROJECT_STATUS.md) |

Ở ca Qwen 4B V11, receipt ghi hai lựa chọn set_text và stop. Rust trả trạng thái textVerified và hoàn tất hậu kiểm text. Vấn đề được quan sát là lựa chọn bước sau khi đã nhập. Ca này không có dấu hiệu hết hạn, lỗi parse, từ chối quyền hoặc Invoke thất bại. Dữ liệu không đủ để giải thích lý do suy luận của model. Planner khi đó nhận tên trạng thái rút gọn và còn đưa lựa chọn Finish dù scratchpad chưa Apply.

V12 truyền rõ mục tiêu, trạng thái editor, text đã xác minh và Apply đang khả dụng. Menu ở bước thứ hai có Invoke và Stop. Rust giữ xác minh đích, read-back và ngân sách như cũ. Các corpus V8–V11 giữ nguyên. Cần đánh giá ngoài grammar ghi chú trên tập held-out mới trước khi dùng mục tiêu 95% cho công việc phổ biến. Tách kết quả parser, schema, quyền, dispatch, hậu kiểm, false success và hoàn thành mục tiêu.

## Phép đo lựa chọn V12

Hai model dùng cùng hai quan sát typed trong phép thử probe. Kết quả là **4/4 lựa chọn đúng**. Đây là inference thật với hai model đã cài, dùng schema và planner native của mã sản phẩm. Dữ liệu đầu vào là trạng thái thử cố định. Phép đo không thực thi UIA. Thử end-to-end bằng EXE V12 dừng trước bước xác nhận fixture vì Windows không đưa cửa sổ thử lên foreground.

| Model | Nạp từ đầu trong debug | Chọn set_text | Chọn invoke |
|---|---:|---:|---:|
| Qwen 1.5B | 48.902 ms | Đúng, 1.671 ms | Đúng, 780 ms |
| Qwen 4B | 89.122 ms | Đúng, 4.374 ms | Đúng, 2.300 ms |

Lượt debug đầu vào fallback khi thời gian khởi động vượt ngân sách thử. Probe hoàn tất dành ngân sách startup riêng để kiểm hash và nạp asset, giữ deadline quyết định của planner. Không so trực tiếp thời gian nạp debug với EXE V11 release. JSON kết quả ở D:/MilanTools/artifacts/working-tree-c3760c7/v12-model-decision.json.

## V12 · Câu hỏi về dung lượng cài đặt

Trợ lý phân biệt dung lượng cài đặt ứng dụng, RAM của tiến trình và dung lượng trống của ổ đĩa. `inspect_application_storage` là công cụ chỉ đọc. Backend trả tối đa ba mục theo số liệu có sẵn, đếm coverage và gắn nhãn ước tính theo nguồn. Lượt hỏi tiếp theo thứ tự kiểm lại danh tính từ báo cáo mới. Checks hồi quy bao gồm câu VI/EN, số liệu thiếu, partial, phần tử trùng kích thước và yêu cầu kèm gỡ cài đặt. Tập kiểm này dùng để xác nhận hành vi của một năng lực, chưa đủ để suy rộng tỷ lệ chính xác cho các tác vụ khác.

Trên EXE `283c13b`, báo cáo Windows liệt kê 373 mục, 347 mục có EstimatedSize. Hai câu VI/EN trong chế độ quy tắc trả đúng thứ tự và nhãn ước tính sau 19 ms và 14 ms. Qwen 1.5B chọn đúng công cụ rồi trả ba mục khớp báo cáo sau 8.233 ms từ lượt gọi. Qwen 4B báo `lowMemory` trước khi nạp. Lượt hỏi mục đầu đối chiếu đúng ứng dụng và yêu cầu kèm gỡ cài đặt trả `blocked`. JSON thực nghiệm ở D:/MilanTools/artifacts/milan-v12-applications/after/v12-applications-runtime.json.
