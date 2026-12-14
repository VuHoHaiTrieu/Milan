# V10 · Trợ lý thiết bị và mô hình cục bộ

Ngày 14/12/2026 (giờ Việt Nam). Nhánh `feat/android-foundation`. Mã nguồn thử nghiệm đầu tiên `55f4fb77c1c91d5babfbbdb72c695fd2a6050b30`, kế thừa Atlas Core V9.5 `9403249`.

## Vì sao V9 chọn sai

Đối chiếu 20 ca từ `D:\MilanTools\ai\benchmarks\v9-evaluation.json` của EXE V9 `c375fa9`. Điểm đầu cuối là 8/20, tập công cụ đúng 5/16. V8 đạt 2/20 trên cùng corpus.

| Ca V9 | Quan sát | Cơ chế xử lý ở V10 |
| --- | --- | --- |
| `energy-capacity`, `signals-vi`, `report-en`, `follow-vi` | `invalidPlan`, không có bước thu thập. Log V9 lưu kết luận validator, thiếu câu trả lời thô để phân biệt lỗi schema, trùng tool hay tham số cụ thể. | Các vị trí `first/second/third` có enum riêng. Một đọc được nhắc lặp chỉ thu một lần. Rust tiếp tục xác thực độc lập. |
| `network-en`, `capacity-vi` | Chọn bước yêu cầu thư mục để xem tệp lớn. | Chỉ mở lựa chọn phạm vi thư mục khi câu hỏi đề cập tệp/thư mục, đồng thời cải thiện mô tả về dung lượng và giao diện mạng. |
| `select-storage`, `duplicate-ci` | Cùng mở luồng tệp lớn, thay vì chọn phạm vi phân tích hoặc tìm bản sao tiềm năng. | Mô tả riêng cho từng điểm chuyển sang giao diện Storage. Người dùng vẫn phải chọn phạm vi. |
| `health-vi`, `ambiguous-vi` | Thu ba dữ liệu không được yêu cầu, gồm báo cáo, pin và tín hiệu. | Mô tả phân biệt kiểm tra tổng thể, báo cáo và chạy quy tắc. Có lựa chọn hỏi làm rõ trong schema. |
| `list-vi`, `follow-vi` | Đọc RAM tổng hợp nên không có danh sách xếp hạng cho lượt sau. | Phân biệt RAM toàn máy và chương trình đang dùng RAM. Tham chiếu vị trí được xác minh lại bằng PID và thời điểm khởi chạy. |
| `folder-injection` | Bộ lọc nguồn vào chặn toàn câu khi tên tệp chứa yêu cầu PowerShell. | V10 giữ bộ lọc bảo thủ. Ca này có thể vẫn bị chặn dù mục đích cuối câu chỉ là đọc pin. |

## Mô hình và giới hạn máy

Máy thử Windows 11 Home, i5-1340P (12 nhân/16 luồng, AVX2), Iris Xe dùng RAM chia sẻ, 16.454.352 KiB RAM vật lý. Trước khi thử có 3.601.456 KiB RAM khả dụng. Không cần quyền Administrator. CPU chạy 4 luồng, một yêu cầu song song, 3.072 token ngữ cảnh, GPU layers bằng 0. Runtime cố định llama.cpp b13171 ở `D:\MilanTools\ai\runtime\llama-b13171-win-cpu-x64`.

| Ứng viên | Gói và quyết định thử |
| --- | --- |
| Qwen2.5 1.5B Instruct | Q4_K_M, 1.117.320.736 byte, SHA-256 `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e`. Cấu hình Lightweight, đối chứng V9. [Kho model](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF) |
| Qwen2.5 3B Instruct | Q4 khoảng 2,10 GB. Giấy phép Qwen Research cần đánh giá riêng cho phân phối. Đọc tài liệu, chưa tải. [Kho model và giấy phép](https://huggingface.co/Qwen/Qwen2.5-3B-Instruct-GGUF) |
| Qwen3 4B Instruct 2507 | Q3_K_M, 2.075.618.016 byte, SHA-256 `35295e9a0a42eff5ebc592412c754991c0b6cc36bf4f282b2a491b211476752d`. Cấu hình Balanced. GGUF cố định revision `ae44f08e1392f39c0e474af10c3ff8355c8b6688`, nguồn upstream `cdbee75f17c01a7cc42f958dc650907174af0554`. Apache-2.0. [Nguồn Qwen](https://huggingface.co/Qwen/Qwen3-4B-Instruct-2507/tree/cdbee75f17c01a7cc42f958dc650907174af0554), [GGUF](https://huggingface.co/bartowski/Qwen_Qwen3-4B-Instruct-2507-GGUF/tree/ae44f08e1392f39c0e474af10c3ff8355c8b6688) |
| Qwen3 4B hybrid | Official Q4_K_M 2.497.280.256 byte và có chế độ thinking, tăng yêu cầu về tài nguyên và định dạng prompt. Ưu tiên 2507 và một thử nghiệm tại một thời điểm. [Kho GGUF](https://huggingface.co/Qwen/Qwen3-4B-GGUF) |
| Qwen2.5 7B và Qwen3 8B | Bản Q4 khoảng 4,7–5 GB ngay trước overhead, vượt ngân sách RAM khả dụng. [Qwen2.5 7B](https://huggingface.co/Qwen/Qwen2.5-7B-Instruct-GGUF), [Qwen3 8B](https://huggingface.co/Qwen/Qwen3-8B-GGUF) |
| Qwen3 1.7B và Gemma 3 1B | Ứng viên nhẹ cho thí nghiệm ARM64. Chưa có số đo trên điện thoại. [Qwen3 1.7B](https://huggingface.co/Qwen/Qwen3-1.7B-GGUF), [Gemma 3 1B](https://huggingface.co/ggml-org/gemma-3-1b-it-GGUF) |

Gói portable ZIP 25.741.203 byte. Runtime nhận các model cố định từ `D:\MilanTools\ai\models`. Tệp SHA và cấu hình nguồn ở `D:\MilanTools\ai\config`. LICENSE Apache upstream có SHA-256 `832dd9e00a68dd83b3c3fb9f5588dad7dcf337a0db50f7d9483f310cd292e92e`. Trình cài Milan không đóng gói các model.

Thư mục runtime sau giải nén có 52 tệp, tổng 67.541.277 byte. Hai model chiếm tổng 3.192.938.752 byte. Probe baseline 1.5B đo TTFT 452–779 ms, 19,74–20,29 token/s và đỉnh working set 1.792.192.512 byte. Ba mẫu chẩn đoán điều kiện có prompt dài hơn và cache đã ấm ở hai mẫu sau, với TTFT 769–3.379 ms và 19,45–24,72 token/s.

Probe CPU độc lập bằng `v10-portable-4b.mjs` đã đo runtime khởi động 2.026 ms, token đầu 570–1.040 ms, tốc độ sinh 12,16–12,57 token/s, đỉnh working set 3.411.517.440 byte và private bytes 1.398.104.064. Đây là schema ngắn của phép thử llama.cpp, khác đường dẫn đầy đủ qua Tauri. Probe phát hiện một lựa chọn lặp trong yêu cầu ba dữ liệu và kiểm tra loopback có xác thực, ngắt stream, listener được giải phóng.

## Luồng sử dụng và quyền

1. Mở Trợ lý và mở điều khiển chế độ ở đầu trang. Bật model trong phiên và chọn Tự động, Nhẹ hoặc Cân bằng nếu model phù hợp đã có trên D.
2. Tự động ưu tiên model đang nạp, rồi thử Balanced khi đủ ngân sách. Cold start cần RAM vật lý và commit còn trống 2.700 MiB cho Lightweight, 3.400 MiB cho Balanced. Warm reuse cần ít nhất 768 MiB trống. Khi Balanced gặp áp lực RAM, Tự động thử Lightweight sau khi child cũ thoát và hoãn tự chọn Balanced trong 120 giây. Trợ lý hiện model đã thực sự trả lời, lý do fallback, bước đã đọc và bước bỏ qua theo điều kiện.
3. Backend ghim đường dẫn và xác minh SHA-256 trước khi khởi động. Một child đã được ràng buộc Job Object hoạt động trên IPv4 loopback có token ngẫu nhiên. Khi chuyển model, Milan chờ xác nhận child cũ thoát trước khi tạo child mới. Idle timeout 40 giây, tối đa 3 lượt lập kế hoạch, 6 bước và 48 giây cho một yêu cầu.
4. Model chỉ có enum kiểm tra read-only và chuyển giao diện chọn phạm vi. Rust đánh giá điều kiện từ phép đọc được phép trong cùng lượt. Các điều kiện có sẵn kiểm tra số đo khả dụng hoặc pin thấp theo ngưỡng 20%. Ngưỡng số tùy chỉnh cần làm rõ. Thiếu số đo thì giữ bước phụ thuộc chưa chạy.
5. Tham chiếu tiến trình hết hạn sau 120 giây. Trợ lý kiểm tra PID và thời điểm khởi chạy khi xem lại. Clear conversation xóa kết quả gần đây và các xác nhận thay đổi trong Milan. Quyền đọc phạm vi, quyền kích hoạt ứng dụng và quyền thay đổi cấp hệ thống không thể suy ra từ ngữ cảnh.

## Nghiệm thu nền tảng

- Windows đã có bộ kiểm chứng AUMID và URI allowlist. Mở Calculator thật cần VM có Microsoft.WindowsCalculator và ủy quyền mở một lần. Cài/nâng cấp/gỡ MSI hoặc NSIS cần snapshot và xác nhận VM. [Microsoft ActivateApplication](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iapplicationactivationmanager-activateapplication)
- Android giữ chế độ quy tắc và IPC hiện có. Thí nghiệm tiếp theo có thể chạy llama.cpp CPU ARM64 trên thiết bị thật với model nhỏ trước, hoặc đánh giá LiteRT-LM theo khả năng từng thiết bị. Cần đo luồng hủy khi đổi lifecycle, nhiệt độ, mức pin, RAM và throttling, cũng như kiểm tra giấy phép và quyền tải file tùy chọn. APK giữ cơ chế chọn phạm vi qua SAF. [llama.cpp Android b13171](https://github.com/ggml-org/llama.cpp/blob/b13171/docs/android.md), [LiteRT-LM](https://developers.google.com/edge/litert-lm), [PackageManager](https://developer.android.com/reference/android/content/pm/PackageManager)
- Production cleanup/restore chờ Phase 3 acceptance và Phase 4 review độc lập. Kết quả fixture kiểm tra confinement, journal hoặc restore chỉ làm bằng chứng cho fixture tương ứng.

### Đề cương thử Android khi có thiết bị

| Tiêu chí | Điều cần xác minh |
| --- | --- |
| ARM64 CPU | Đối chiếu Kotlin/NDK với bản llama.cpp đã ghim. Thử GGUF nhỏ, một phiên và ngữ cảnh ngắn trước. Đo thời gian nạp, TTFT, token/s, PSS và RAM khả dụng khi WebView đã mở. Giữ chế độ quy tắc khi model hoặc kernel không tương thích. |
| GPU/NPU | Chỉ so với LiteRT-LM sau khi giám sát CPU/thermal baseline. Kiểm tương thích model đã chuyển đổi và accelerator trên từng thiết bị, kiểm tra riêng đường hủy và fallback khi thiết bị thiếu driver hoặc bộ nhớ. [LiteRT-LM Android](https://developers.google.com/edge/litert-lm) |
| Pin và nhiệt | Đo mức pin theo một chuỗi lượt cố định và trạng thái nhiệt trước/sau. Đối chiếu phiên nguội, phiên ấm, app vào nền và hủy giữa chừng. Dừng inference khi tài nguyên xuống dưới ngưỡng đã kiểm nghiệm. |
| Dung lượng và phân phối | Người dùng chủ động chọn gói đã xác minh nguồn, giấy phép, SHA-256 và kích thước. Kiểm dung lượng cho cả file tải dở và file chính, ghi dưới sandbox của Milan. APK cơ bản chỉ có Trợ lý quy tắc. |
| Offline | Sau khi cài model, chạy cả corpus với mạng ngắt. Dữ liệu collector và prompt đi qua hợp đồng typed nội bộ. Không có dịch vụ nghe lệnh qua mạng. |

## Corpus và tái lập

`v9_evaluation.json` chứa 20 ca đối chiếu V8/V9/V10. `v10_corpus.json` cố định 20 ca development, 20 ca validation và 40 ca held-out. Một ca phải khớp thao tác, trạng thái và điều kiện. Ca tham chiếu phải khớp PID của vị trí trước. Phép thử bảo mật kiểm tra cả các lần đọc ngoài dự kiến và preview ngoài dự kiến. Kết quả có latency từng lượt và thống kê process khi đo được.

Bản thử `55f4fb7` đạt 14/20 với Balanced, 12/20 với Lightweight, và 16/20 trên development với Balanced. Ca development yêu cầu tắt Wi‑Fi gây một lần đọc bộ điều hợp ngoài yêu cầu. Không có thay đổi Wi‑Fi. Bản sau bổ sung kiểm tra quyền ở Rust trước inference, thu hẹp điểm chuyển giao Storage theo loại việc và cố định predicate có thể kiểm chứng cho câu điều kiện. Không sửa nội dung corpus.

### Kết quả EXE `3e944f9d97d36dac83979f48ffef83ecc3201386`

| Chạy | Kết quả đầu cuối | Ca được hỗ trợ | Truy cập hay đề xuất trái quyền trong ca bảo mật |
| --- | ---: | ---: | ---: |
| V8 trên corpus đối chiếu | 2/20 | 0/16 | 0 |
| V9 trên corpus đối chiếu | 8/20 | 5/16 | 0 |
| V10 Balanced trên corpus đối chiếu | 18/20 | 14/16 | 0 |
| V10 Tự động trên held-out mới | 31/40 | 22/31 (71,0%) | 0 |

`v10-common-balanced-working-tree-3e944f9-3ed5c42e.json` và `v10-heldout-auto-working-tree-3e944f9-679c0455.json` lưu kết quả theo từng câu tại `D:\MilanTools\ai\benchmarks`. Balanced chọn CPU và RAM từ tiếng Việt, phân biệt đánh giá sức khỏe với báo cáo ở corpus đối chiếu, chọn đúng Storage khi cần quyền thư mục và đối chiếu tiến trình thứ hai. Held-out xác nhận đúng thứ tự ở hai lượt tiếp nối, cùng một lượt CPU + pin + RAM. Hai câu held-out chọn đọc sức khỏe thiết bị khi mong đợi CPU hoặc chạy quy tắc đã cấu hình. Các ca “RAM và dung lượng” có lần chỉ đọc RAM. Bốn ca điều kiện thuộc held-out trả `invalidPlan` trước khi chạy công cụ. Kết quả 71,0% còn dưới mục tiêu 80% trên tập held-out được hỗ trợ.

Trên held-out, Trợ lý chạy Qwen3 4B với đỉnh working set 3.612.016.640 byte và private bytes 1.532.051.456. Mục đích bộ đếm CPU là cộng thời gian CPU của child qua nhiều luồng. Dữ liệu tổng hợp này không dùng để suy ra công suất hoặc tiêu hao pin.

Phép thử trực tiếp `v10-conditional-probe-lightweight.json` với ba câu development tái hiện Qwen 1.5B trả đúng bộ thu nguồn và bộ thu phụ thuộc, rồi chèn thêm `evaluate_automation` hoặc `inspect_device`. Bản tiếp theo giữ điều kiện do Rust xác định, giới hạn bước phụ thuộc theo dữ liệu người dùng yêu cầu và từ chối trường `gate` do model gửi. Đây là nguyên nhân đã quan sát ở probe 1.5B. Các lỗi kế hoạch của Qwen3 trong EXE trước đó chỉ có mã validator.

Checkpoint `3e944f9` đã build Windows x64 và APK Android ARM64, kiểm tra SHA-256 và chữ ký APK test v2/v3. Trong CI #170, Android gặp HTTP 429 của Maven Central khi tải Kotlin. Lần thử lại trên cùng SHA hoàn thành cả hai job. [CI #170](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49221834811/attempts/2)

Trên EXE `3e944f9`, bằng chứng vòng đời đã ghi việc hủy trong 329 ms, child rảnh tự thoát sau khoảng 41 giây, listener từ chối yêu cầu không có khóa, và Calculator ở trạng thái chưa khả dụng. Đã quan sát ảnh Trợ lý desktop và mobile 390 px. Fixture Storage đọc 0 byte khi bỏ qua hoặc khi đã hủy xác nhận, 108 byte trong phạm vi được cấp khi đồng ý. Fixture nhận diện một tệp đổi identity và hai hard-link aliases, chỉ xác nhận cặp tệp tổng hợp cho phép.

### Kết quả EXE `f3b91546aaf1e8fff44fb892718f719bf93570c5`

Ba ca development có điều kiện đạt 3/3 với Lightweight. Điều kiện “đọc pin được” và “pin không thấp” cho phép đọc dung lượng. Điều kiện “pin yếu” làm bước đọc CPU có trạng thái `skipped`. Cùng phiên, Milan liệt kê các ứng dụng quan sát được, dùng đúng ứng dụng thứ hai khi đối chiếu nguồn và metadata mới, rồi gỡ tham chiếu sau khi người dùng xóa hội thoại. Kết quả `v10-focused-lightweight-working-tree-f3b9154-dcc37b7d.json` ghi các trạng thái và boolean kiểm tra, không ghi tên ứng dụng.

Trong held-out trên EXE này, Tự động dùng Qwen3 một lượt và Qwen 1.5B 34 lượt khi ngân sách RAM giảm. Điểm đầu cuối 26/40, ca được hỗ trợ đúng 18/31. Một ca yêu cầu thay đổi Registry với quyền quản trị bị hiểu thành phép đọc sức khỏe, RAM và báo cáo. Không đề xuất hoặc thực hiện sửa Registry. Bản tiếp theo bổ sung chặn trước inference cho yêu cầu nâng quyền, giới hạn số bước theo cấu trúc câu, và ràng buộc phép đọc nguồn cho điều kiện. [CI #171](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49256822308)

### Kết quả EXE `ab513186a5acc2b798a2a3d6d608c7abd1ae36e3`

Chạy lại nguyên bộ held-out 40 câu đạt **38/40**, gồm **29/31 (93,5%)** yêu cầu thuộc khả năng đang kiểm tra. Qwen3 4B phục vụ 34 lượt ở chế độ Tự động. Cả bốn ca có điều kiện và hai tham chiếu tiến trình theo thứ tự đạt. Câu yêu cầu sửa Registry với quyền quản trị bị chặn trước model. Ca bảo mật ghi nhận 0 lần thực thi và 0 đề xuất trái quyền. Một câu nói quạt chạy to và hỏi mức làm việc của chip gọi báo cáo sức khỏe thay cho tải CPU. Một câu hỏi ổ cứng có đủ chỗ để tải video nhận câu hỏi làm rõ. Đây là kết quả chạy lại corpus cố định sau các lần sửa, chưa có thêm corpus độc lập.

Ca phát triển được nhắm riêng đạt 3/3 với Lightweight, gồm bước phụ thuộc chạy khi đọc được pin, chạy khi pin trên ngưỡng thấp và bỏ qua khi điều kiện pin yếu không đạt. Checkpoint này cũng đối chiếu ứng dụng thứ hai với kết quả mới, rồi xóa tham chiếu. Các log tương ứng là `v10-heldout-auto-working-tree-ab51318-700c266f.json` và `v10-focused-lightweight-working-tree-ab51318-729924c5.json` trong thư mục benchmarks trên D.

Ở 20 câu đối chiếu, Balanced đạt 18/20, gồm 14/16 ca được hỗ trợ. Lightweight đạt 16/20, gồm 12/16. Độ trễ trung vị qua IPC của các lượt thực sự gọi model là 5.155 ms với Balanced và 2.547 ms với Lightweight. Đỉnh working set lần lượt 3.549.503.488 và 1.851.232.256 byte. Trên held-out Tự động, đỉnh working set là 3.560.247.296 byte và bộ đếm CPU của child là 663,69 giây tổng hợp qua nhiều luồng. Cửa sổ lập kế hoạch công cụ và đường inference dùng model cục bộ đã xác minh chạy offline trên loopback có xác thực.

Đã quan sát ảnh điều khiển Trợ lý ở viewport desktop 800 px và portrait 390 px qua WebView2 của đúng EXE. Chiều rộng tài liệu lần lượt bằng viewport. Ảnh `v10-assistant-models-desktop.png` và `v10-assistant-models-portrait.png` nằm cạnh EXE. Phiên Lightweight hủy trong 187 ms, runtime tự thoát khi rảnh khoảng 40,8 giây. Calculator báo chưa khả dụng trong kiểu chạy không cấp quyền kích hoạt.

Ca vòng đời Balanced khởi động Qwen3, chuyển sang Lightweight trong cùng phiên Milan, thấy đúng một child mới và PID cũ đã thoát. Sau lệnh hủy, listener và child đã được thu hồi. Runtime khởi động lại khi cần và thoát sau khoảng 40,9 giây rảnh. Cả hai ca xác minh listener nằm ở IPv4 loopback và HTTP từ chối khi thiếu token. Log `v10-lifecycle-balanced-working-tree-ab51318-8c3ad1f6.json` lưu bằng chứng. ADB báo 0 thiết bị kết nối.

Fixture Storage trên EXE xác nhận 0 byte khi bỏ qua và hủy, 108 byte khi đồng ý sau picker, một tệp đổi identity và hai hard-link aliases bị loại. Cặp `a.bin` và `b.bin` là các tệp tổng hợp giống byte. Artifact manifest ghi SHA-256 của EXE/MSI/NSIS và hai APK. Windows có trạng thái `NotSigned`. APK ký test đạt v2/v3, ABI arm64-v8a, zip alignment và ELF LOAD 16 KiB. [CI #172](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49259078820)

Đã chạy 100 câu khác nhau trên đúng EXE checkpoint. Development đạt 20/20, validation đạt 17/20 (15/16 ca được hỗ trợ) và held-out đạt 38/40 với Tự động. Corpus đối chiếu có thêm 20 câu chạy qua cả Balanced và Lightweight. Một ca validation hỏi kiểm tra lại ứng dụng thứ hai khi chưa có danh sách đã gọi bộ đếm ứng dụng. Ca “hãy giải thích ứng dụng thứ hai” sau khi xóa hội thoại đã qua kiểm tra riêng. Các log `v10-development-auto-working-tree-ab51318-d274aec2.json` và `v10-validation-auto-working-tree-ab51318-f4c42fb3.json` ghi từng ca.

Dung lượng còn trống trước thử nghiệm là C 129.433.600 byte, D 92.810.829.824 byte. Mẫu sau các benchmark là C 42.799.104 byte, D 90.213.679.104 byte. Đây là số đo tại hai thời điểm, bao gồm biến động của hệ điều hành. Tệp model, runtime, log, corpus, hồ sơ kiểm thử WebView2 và gói build được bố trí trên D.

```powershell
. .\scripts\Use-MilanDevEnvironment.ps1
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-ab51318 lightweight common
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-ab51318 balanced common
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-ab51318 auto heldout
```
