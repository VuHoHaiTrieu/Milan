# Milan V14.1 · Tính toán, kiểm chứng và bộ nhớ sở thích

Ngày 2026-12-18. Baseline sản phẩm `8820c1cd4519fed519e448dba4921be71855e72b`, CI #190. Mã V14.1 `e44df8672a7575b41f032613723bca3835de31b3` trên `feat/android-foundation`. [Roadmap tám trụ cột](MILAN_AI_MASTER_ROADMAP.md)

## Vì sao kết quả sai trên V14

Hai Qwen nhận cùng bài toán 8 × 6 − 13 qua Chat, một route văn bản không có evaluator hoặc hậu kiểm số. Cả hai hoàn tất SSE và trả lần lượt 5, 45. Đầu ra sai đã được quan sát. Phép đo chưa tách được ảnh hưởng của quantization, tokenizer, template và sampling. System prompt V14 là văn bản offline. Runtime dùng GGUF, 192 token trả lời, temperature 0,2, context 3.072, 4 luồng, xử lý CPU và tắt thinking; request Chat kế thừa `top_p`/EOS từ server và template. Parser ghi nhận terminal SSE và không chấp nhận tool call trong kênh Chat. [Đối chứng V14](MODEL_TOURNAMENT.md) · [Server b13171](https://github.com/ggml-org/llama.cpp/blob/b13171/tools/server/README.md)

Các mẫu sai dấu là lỗi đầu ra và thiếu bước xác minh yêu cầu. Mẫu báo đã mở Notepad ở nhánh cũ từng không có bước thực thi; V14 xác nhận route handoff trả 0 bước. Hoàn thành UI Automation vẫn cần hậu kiểm riêng cho từng đích. Timeout dev từng trùng hạn 48 giây khi xác minh tệp 1–2 GiB; tối ưu `sha2`/`digest` ở V14 đã rút thời gian xác minh mà giữ kiểm hash. Các lần gặp `lowMemory` là gác cửa RAM/commit được ghi riêng. [Audit V14](AI_TECHNICAL_AUDIT.md)

## Năng lực mã nguồn V14.1

- Auto định tuyến một số phép tính, đổi đơn vị và bài toán tồn kho VI vào parser/evaluator Rust. Phân số được giữ chính xác, kiểm tra tràn, mẫu số 0, chiều đơn vị, giới hạn chữ số, độ dài và tầng ngoặc. Kiểm tra đẳng thức tính độc lập cả hai vế. Kết quả IPC có biên nhận riêng và thẻ hiển thị biểu thức. Các số đo thiết bị vẫn dùng collector thật. Ví dụ `Tính (12 + 4) × 3`, `Đổi 2.5 km sang m`, `8 × 6 − 13 = 45`.
- Yêu cầu viết VI có dấu mà router nhận diện đi qua một kiểm tra dấu độc lập. Một lượt trả lời đã kết thúc nhưng trượt kiểm tra có thể được thử lại một lần trong deadline. UI giữ câu đã kiểm trước khi hiển thị, bản nháp không đạt được ghi trạng thái một phần và không vào context. Kiểm tra này đo dấu chữ, chưa kết luận độ tự nhiên, độ đúng dữ kiện hay đủ câu.
- Sở thích ngắn gọn/chi tiết được lưu rõ ràng theo thao tác người dùng vào profile, kèm version, thời điểm và nguồn `user`. Backend nhận enum và áp dụng đối với Chat khi yêu cầu chưa chỉ định định dạng. Người dùng có thể đọc, đổi và xóa. Toàn bộ hội thoại, project memory và task memory tiếp tục có thiết kế riêng.
- Auto chuẩn bị thẻ xác nhận hẹn giờ app-owned qua task registry cũ. Approval, expiry và xác minh ID timer dùng luồng hiện có. Thao tác ứng dụng ngoài Milan vẫn cần scope/adapter đã nghiệm thu và xác nhận riêng.

## Tài nguyên Windows

Windows build 26200, i5-1340P, iGPU Iris Xe. Ổ C 159.894.204.416 byte tổng và 0 byte trống. Ổ D lúc đầu 59.999.854.592 byte trống. Các mẫu RAM khả dụng 3.800–3.886 MiB và commit 4.578–4.579 MiB. Ngưỡng model đang ghim là 2.700/3.400 MiB cho RAM và commit. TEMP/TMP phiên kiểm, WebView test, model, Cargo, Gradle, Android SDK và npm đều chỉ vào D. Hai GGUF trên D tổng khoảng 3.045 MiB. Không có số VRAM riêng tin cậy cho iGPU.

| Khu vực đã đọc metadata | Số đo logic | Nhận định |
| --- | --- | --- |
| Hồ sơ Tauri Milan ở LocalAppData C | 90,1 MiB, 511 tệp | Hồ sơ mặc định có thể chứa trạng thái người dùng. Profile review đặt riêng trên D. |
| Hồ sơ Milan ở Roaming C | 1 tệp, dưới 0,1 MiB | Có thư mục mặc định. Nên giữ khi chưa kiểm nội dung và vòng đời ứng dụng. |
| npm cache cũ C | Ít nhất 10,6 MiB trong mẫu chặn ở 300 thư mục | Môi trường dự án hiện dùng D. Cache cũ có thể thuộc công việc khác. |
| Windows Update Download C | 215,5 MiB, 5 tệp | Windows quản lý. Ước tính giải phóng cần xem trong Storage. |
| Windows Temp và user Temp C | 1,6 và 33 MiB tệp trực tiếp | Bao gồm dữ liệu hệ thống hoặc ứng dụng khác. Kích thước trực tiếp không cho biết tệp nào có thể dọn. |

Các số đo là kích thước logic trong phạm vi đã kiểm, chưa kết luận nguyên nhân chiếm hết C. Phương án có thể xem trước là Windows Storage → Cleanup recommendations, đối chiếu dung lượng từng loại tệp tạm do Windows báo. Giữ các mục cá nhân, dữ liệu đồng bộ, khả năng quay lại bản Windows trước và profile Milan cho đến khi chủ máy chọn phạm vi. Chỉ chạy build dev tăng dần và kiểm tra static ở checkpoint này. [Microsoft Storage](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/free-up-drive-space-in-windows)

## Ma trận nghiệm thu và tiến độ

| Trụ cột | Năng lực hiện có và phần cần tiếp tục |
| --- | --- |
| Intelligence | Máy tính chính xác VI/EN, kiểm tra biểu thức và dấu chữ, đối chứng model bằng corpus phát triển. Đánh giá chất lượng ngôn ngữ độc lập và model ứng viên còn mở. |
| Research | Truy xuất Wikipedia có nguồn. Tìm web tổng quát, ngày công bố, đa nguồn độc lập, RAG và retry theo provider còn mở. |
| Memory | Bản sao hội thoại thủ công và một sở thích phản hồi có scope. Conversation IDs, phục hồi ngữ cảnh, migration và project/task memory còn mở. |
| Perception | UIA và hậu kiểm app-owned từ V13. OCR và multimodal grounding cần thiết bị và bộ benchmark riêng. |
| Computer Use | V13 đã kiểm scratchpad app-owned. Resolver ứng dụng tổng quát, Notepad và Core Audio vẫn cần các gate trong ADR. |
| Mobile Use | Tauri Android có static build và fixtures SAF. LLM và nghiệm thu Android trên thiết bị thật còn mở. |
| Autonomous Agent | Auto đưa bộ đếm giờ vào approval registry. Cleanup production, app khác, graph tác vụ và recovery độc lập vẫn cần triển khai/kiểm định. |
| AI Lab | Giữ corpus V14, thêm 12 ca validation máy tính. Validator chặn trùng câu qua hai corpus. Chưa có held-out, training dry-run, LoRA hoặc promotion. |

Các ca A–L cùng bằng chứng chi tiết được ghi tại [bàn giao runtime](RUNTIME_ACCEPTANCE.md). [Nghiên cứu model](AI_MODEL_RESEARCH.md) · [Phạm vi quyền](AI_ACTION_POLICY.md)

Các câu có thể thử trong Auto gồm `Tính (12 + 4) × 3`, `Đổi 2.5 km sang m`, `8 × 6 − 13 = 45`, `Giải thích RAM là gì rồi kiểm tra RAM máy tôi`, `Đặt bộ đếm giờ 30 giây` và `Hủy bộ đếm giờ`. Timer hiển thị thẻ riêng để người dùng xác nhận. Bản dev và launcher đã ghim hash ở hồ sơ runtime.
