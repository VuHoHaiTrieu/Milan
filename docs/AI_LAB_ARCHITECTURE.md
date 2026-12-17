# AI Lab V14

V15 bổ sung `scripts/ai-lab/workflow-validation.json`, 9 ca goal/read-only có hành động kỳ vọng. Validator chạy chung 26 ca, 27 lượt. So trùng dùng Unicode NFKD, bỏ dấu, chuẩn hóa ký hiệu toán và dấu câu. So gần trùng dùng trigram từ giữa các split và in dấu cặp cần review. Các ca thuộc regression/development/validation do nhóm phát triển dựng, chưa phải held-out độc lập. `--v15-baseline` đo hành vi trên EXE V14.1 và `--v15-fixtures` chạy các bước native mới. [Cognitive Engine](MILAN_COGNITIVE_ENGINE.md)

V14.1 giữ corpus đối chứng và thêm `scripts/ai-lab/calculation-validation.json` với 12 ca validation do cùng sprint viết. Hai tập có scope, license, provenance và version riêng. Validator kiểm trùng prompt Unicode giữa tập và yêu cầu đầu ra typed. Thêm `--v141-fixtures` sau cổng CDP để chạy bài kiểm máy tính, hẹn giờ có xác nhận riêng và lưu sở thích. Corpus validation dùng để phát hiện lỗi triển khai, chưa phải held-out do người đánh giá độc lập chuẩn bị.

`scripts/ai-lab/cases.json` là corpus phát triển gồm 5 ca, 6 lượt tổng hợp. Mỗi ca có định danh, nhóm kỹ năng, ngôn ngữ, câu hỏi theo thứ tự và phép chấm kỳ vọng. Phạm vi `local-chat-no-tools` dùng dữ liệu tổng hợp cho đánh giá nội bộ, đang chờ quyết định giấy phép công bố của chủ dự án. Validator kiểm version, phạm vi, độ dài, ID, phép chấm và trùng prompt sau chuẩn hóa Unicode. CI chạy validator cùng frontend.

Harness kiểm SHA-256 của EXE, dùng WebView2 loopback có kiểm PID thuộc đúng tiến trình Milan, khởi động hồ sơ cách ly trên D và gọi IPC sản phẩm. Mỗi model nhận cùng corpus, reset ngữ cảnh giữa ca và giữ phiên trong ca follow-up. Lượt benchmark ghi trạng thái, model thực sự phục vụ, thời gian đến delta đầu tiên, tổng thời gian, số delta và văn bản tổng hợp. Số delta không xác định tốc độ token. Bộ nuôi context, câu hỏi tìm tòi và chấm nội dung dài cần người chấm và tập held-out độc lập.

```powershell
node scripts/Test-MilanAILab.mjs --validate
node scripts/Test-MilanAILab.mjs $exe $artifact $sourceSha $exeSha 9685
```

Thêm `--v14-public-fixtures` để dùng EXE V14 cho phép đọc RAM, câu hỏi hỗn hợp, UI và tra cứu một chủ đề công khai trên Wikipedia. Gói hồ sơ, kết quả và ảnh giữ ngoài Git. Artifact của benchmark chỉ chứa chữ tổng hợp do harness chọn. Tính năng archive của sản phẩm tách khỏi workflow dataset. [Tournament](MODEL_TOURNAMENT.md) · [Tiêu chí promotion](MODEL_PROMOTION_POLICY.md)
