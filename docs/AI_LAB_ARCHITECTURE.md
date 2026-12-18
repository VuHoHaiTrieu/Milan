# AI Lab V14

## V18 · Đối chứng độ phủ đoạn

Đối chiếu cùng hai phần dữ liệu SQuAD v1.1 qua IPC Windows. Trên hai ca dev mất đoạn ở V16.1, cả hai kết quả đều đến từ cùng một dòng gây nhiễu. Một ca lặp đúng tập từ khớp. Ca kia chọn đoạn thứ hai có tập từ là tập con của kết quả đầu. V18 ưu tiên trích đoạn có bằng chứng khác và dùng đoạn lặp làm dự phòng nếu thiếu lựa chọn. Giữ nguyên vị trí nguồn, ngưỡng khớp và cách tính trọng số từ.

So sánh bản dev `bd87088` và `a6aa2c2`. Dev 48 câu đạt 41 đáp án và 42 đúng đoạn, so với 39 và 39. Mẫu V16.1 64 bài giữ 52 đáp án và 54 đúng đoạn. Holdout mới gồm 64 bài rải đều trên các chỉ số train còn lại, bỏ các chỉ số V16.1 và kiểm tên bài chuẩn hóa không trùng. Mỗi bài chọn câu theo `(53 × chỉ số bài + 11) mod số câu`. Holdout giữ 54 đúng đoạn, giảm từ 49 xuống 48 câu có đáp án. Ca giảm vẫn tìm đúng đoạn nhưng bỏ lỡ đáp án trong cửa sổ trích. Sau khi chấm, không tinh chỉnh bằng ca này. p95 ba mẫu lần lượt 27, 24 và 27 ms trên EXE dev mới. Không có IPC bị từ chối. [Nguồn dữ liệu SQuAD](https://rajpurkar.github.io/SQuAD-explorer/)

`node scripts/Test-MilanAILab.mjs $exe $artifact $sourceSha $exeSha 9690 --v18-retrieval` kiểm hash hai tệp dữ liệu công khai trước khi chấm. Các tệp đã ghim nằm ngoài Git theo đường dẫn runner. Nhật ký từng ca ở `D:/MilanTools/artifacts/milan-v17/a6aa2c2/retrieval-before` và `retrieval-after`. Không kết luận chất lượng tổng hợp văn bản, tool selection hay training từ phép đo này.

EXE release `f3acd60` lặp lại toàn bộ 176 ca với cùng kết quả. p50/p95 lần lượt là 7/13 ms, 6/11 ms và 6/10 ms trên dev, mẫu hồi quy V16.1 và holdout V18. Độ trễ đối chứng dev và release dùng chế độ build khác nhau.

Hai câu Chat mới trên cùng EXE kiểm streaming của Qwen2.5-1.5B và điều kiện khởi động của Qwen3-4B. Lite khớp stream ở hai lượt và không phát sinh tool call. TTFT VI 5.513 ms, EN 4.142 ms. Tổng thời gian 7.992 và 5.318 ms. Working set mẫu cao nhất của llama-server là 1.716 MiB, private memory mẫu cao nhất 834 MiB. Câu VI nhầm OCR với dịch thuật. Câu EN diễn giải bản đăng ký phần mềm theo nghĩa xác nhận mua. Balanced báo `lowMemory` ở 3.291–3.292 MiB RAM vật lý khả dụng, dưới 3.400 MiB yêu cầu. Commit ở hai mẫu còn 4.197–4.201 MiB. Chưa có phép đo token/giây hoặc benchmark chất lượng toàn diện. Log nằm trong thư mục `models` của artifact V17.

## V16.1 · Đối chứng xếp hạng trích đoạn

Chạy cùng IPC `inspect_local_documents` trên EXE V16 và V16.1. Giữ 48 câu SQuAD v1.1 dev làm hồi quy và thêm 64 bài chưa dùng từ split train. Chọn bài theo `floor(i × số bài / 64)` rồi chọn một câu theo `37 × chỉ số bài mod số câu`. Tên bài chuẩn hóa không trùng với split dev. Không dùng dữ liệu split train để huấn luyện hay tinh chỉnh. Hai kết quả đầu phải chứa đáp án trong đoạn có chú thích. Kiểm thêm số dòng, nội dung nguyên văn, tỉ lệ đầu vào bị từ chối và thời gian IPC. [Nguồn dữ liệu](https://rajpurkar.github.io/SQuAD-explorer/) · [Checksum](https://huggingface.co/datasets/rajpurkar/squad/blame/ba7906897671298641be641a6d51503ba6523b7a/dataset_infos.json)

Dev tăng số câu có đáp án từ 38/48 lên 39/48, trong khi số câu tìm đúng đoạn giảm từ 41/48 xuống 39/48. Mẫu 64 bài tăng từ 48/64 lên 52/64 cho đáp án và từ 53/64 lên 54/64 cho đúng đoạn. Một ca dev chuyển từ đúng thành sai. Cả hai EXE chấp nhận mọi đầu vào trong mẫu. Các JSON theo từng câu và runner nằm ở `D:/MilanTools/ai-lab/v16.1`. Đây là đo truy xuất tiếng Anh qua IPC với dữ liệu công khai CC BY-SA 4.0. Phép thử không đo kiến thức model, training hoặc tỷ lệ hoàn thành tác vụ của sản phẩm.

EXE release chạy hai câu Chat mới bằng Qwen2.5-1.5B-Instruct Q4_K_M khi bộ kiểm bộ nhớ báo khả dụng. RAM khả dụng và commit tại kiểm tra của Milan là 3.280 và 2.981 MiB, ngưỡng khởi động 2.700 MiB. Hai câu đều khớp stream với kết quả cuối và không phát sinh bước thiết bị. VI mất 5.718 ms đến delta đầu, tổng 7.476 ms. EN mất 5.180 ms đến delta đầu, tổng 5.878 ms. Câu VI mô tả nén theo hướng bỏ dữ liệu thừa mà thiếu phân biệt nén mất dữ liệu và nén không mất dữ liệu, nên nội dung chỉ đạt một phần. Câu EN mô tả đúng mục đích của chỉ mục. Chưa đo throughput theo token và peak RAM của model. Giữ nguyên checkpoint weights, còn mở training và promotion. Log ở `D:/MilanTools/artifacts/milan-v16.1/2ee3b8e/model-probe/qwen-guarded-probe.json`.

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
