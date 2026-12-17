# AI Lab V14

## V16 · Corpus tài liệu và đối chứng độc lập

Corpus trong `scripts/ai-lab/document-validation.json` có 100 ca, 10 tài liệu tổng hợp song ngữ với câu tìm đoạn và ca ngoài nội dung. Validator gộp cùng 26 ca có sẵn thành 126 ca, 127 lượt khác nhau sau chuẩn hóa, 0 cặp gần trùng giữa split theo ngưỡng đang dùng. Lượt đầu có 9 trả nhầm đoạn do trùng một từ. Sau khi yêu cầu tối thiểu hai từ khớp với câu nhiều từ ứng viên, 100/100 ca nội bộ đạt và đoạn trả về nằm đúng vùng nguồn. Đây là validation của đội phát triển.

Đối chứng SQuAD v1.1 dev nguồn bên ngoài được giữ tại `D:/MilanTools/ai-lab/v16/6df383b`, CC BY-SA 4.0, bản 4.854.279 byte với SHA-256 `95aa6a52d5d6a735563366753ca50492a658031da74f301ac5238b03966972c9`. Mỗi trong 48 bài chọn một câu theo chỉ số `37 × chỉ số bài mod số câu` và đưa toàn bộ đoạn của bài vào IPC Tauri. Hai đoạn trả về phải nằm trong đoạn gốc có chú thích và chứa một đáp án tham chiếu. Kết quả **38/48** có câu trả lời, **41/48** có đoạn gốc, 0 bị từ chối, median 14 ms, p95 25 ms. Đây là phép đo retrieval tiếng Anh, chưa đo suy luận, tổng hợp tự do hoặc task completion toàn sản phẩm. Tập bên ngoài không dùng để chỉnh bộ truy xuất sau khi chấm. [SQuAD](https://rajpurkar.github.io/SQuAD-explorer/) · [Checksum nguồn](https://huggingface.co/datasets/rajpurkar/squad/blame/ba7906897671298641be641a6d51503ba6523b7a/dataset_infos.json)

Lượt này chưa tải ứng viên, thay cấu hình inference, train, chọn model mới hoặc chạy training dry-run. Hai Qwen V15.1 giữ làm đối chứng. Bộ corpus và hash được sao lại trên D. Dataset SQuAD và các báo cáo runtime nằm ngoài Git.

V15 bổ sung `scripts/ai-lab/workflow-validation.json`, 9 ca goal/read-only có hành động kỳ vọng. Validator chạy chung 26 ca, 27 lượt. So trùng dùng Unicode NFKD, bỏ dấu, chuẩn hóa ký hiệu toán và dấu câu. So gần trùng dùng trigram từ giữa các split và in dấu cặp cần review. Các ca thuộc regression/development/validation do nhóm phát triển dựng, chưa phải held-out độc lập. `--v15-baseline` đo hành vi trên EXE V14.1 và `--v15-fixtures` chạy các bước native mới. [Cognitive Engine](MILAN_COGNITIVE_ENGINE.md)

V14.1 giữ corpus đối chứng và thêm `scripts/ai-lab/calculation-validation.json` với 12 ca validation do cùng sprint viết. Hai tập có scope, license, provenance và version riêng. Validator kiểm trùng prompt Unicode giữa tập và yêu cầu đầu ra typed. Thêm `--v141-fixtures` sau cổng CDP để chạy bài kiểm máy tính, hẹn giờ có xác nhận riêng và lưu sở thích. Corpus validation dùng để phát hiện lỗi triển khai, chưa phải held-out do người đánh giá độc lập chuẩn bị.

`scripts/ai-lab/cases.json` là corpus phát triển gồm 5 ca, 6 lượt tổng hợp. Mỗi ca có định danh, nhóm kỹ năng, ngôn ngữ, câu hỏi theo thứ tự và phép chấm kỳ vọng. Phạm vi `local-chat-no-tools` dùng dữ liệu tổng hợp cho đánh giá nội bộ, đang chờ quyết định giấy phép công bố của chủ dự án. Validator kiểm version, phạm vi, độ dài, ID, phép chấm và trùng prompt sau chuẩn hóa Unicode. CI chạy validator cùng frontend.

Harness kiểm SHA-256 của EXE, dùng WebView2 loopback có kiểm PID thuộc đúng tiến trình Milan, khởi động hồ sơ cách ly trên D và gọi IPC sản phẩm. Mỗi model nhận cùng corpus, reset ngữ cảnh giữa ca và giữ phiên trong ca follow-up. Lượt benchmark ghi trạng thái, model thực sự phục vụ, thời gian đến delta đầu tiên, tổng thời gian, số delta và văn bản tổng hợp. Số delta không xác định tốc độ token. Bộ nuôi context, câu hỏi tìm tòi và chấm nội dung dài cần người chấm và tập held-out độc lập.

```powershell
node scripts/Test-MilanAILab.mjs --validate
node scripts/Test-MilanAILab.mjs $exe $artifact $sourceSha $exeSha 9685
```

Thêm `--v14-public-fixtures` để dùng EXE V14 cho phép đọc RAM, câu hỏi hỗn hợp, UI và tra cứu một chủ đề công khai trên Wikipedia. Gói hồ sơ, kết quả và ảnh giữ ngoài Git. Artifact của benchmark chỉ chứa chữ tổng hợp do harness chọn. Tính năng archive của sản phẩm tách khỏi workflow dataset. [Tournament](MODEL_TOURNAMENT.md) · [Tiêu chí promotion](MODEL_PROMOTION_POLICY.md)
