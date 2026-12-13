# Milan V8 · Trợ lý thiết bị theo mục tiêu

Baseline là checkpoint d394047 và source 6955837. V8 giữ bộ thu, registry, picker và phê duyệt của Milan. Các gate Phase 3/4, Phase 6 và Phase 7 trong DEVELOPMENT_PLAN tiếp tục áp dụng.

## Suy luận tại chỗ

| Phương án | Thử nghiệm phù hợp | Chi phí và giới hạn |
| --- | --- | --- |
| Qwen2.5-1.5B-Instruct Q4_K_M + llama.cpp CPU | Ứng viên Windows đầu tiên hỗ trợ VI/EN. llama.cpp dùng schema-constrained JSON. | GGUF chính thức 1,12 GB, Apache-2.0. Binary CPU x64 b13171 khoảng 25,7 MB, llama.cpp MIT. Dự trù 2–3 GiB RAM với context 4.096 token. [Model card](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct) · [GGUF](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/tree/main) · [llama.cpp b13171](https://github.com/ggml-org/llama.cpp/releases/tag/b13171) |
| Qwen3 và bản nhỏ 0.6B | So sánh chất lượng VI/EN và chi phí của một model nhỏ hơn sau khi có số đo của ứng viên đầu tiên. | Tag Qwen3 1.7B Q4_K_M trên Ollama khoảng 1,4 GB và dùng Apache-2.0. Bản 0.6B cần đánh giá riêng độ chính xác và khả năng chọn công cụ. [Qwen3 model card](https://huggingface.co/Qwen/Qwen3-1.7B) · [Ollama tag](https://ollama.com/library/qwen3:1.7b) |
| ONNX Runtime GenAI | So sánh khi có model ONNX nhỏ và thiết bị cần execution provider riêng. | API GenAI còn preview. Cần runtime, model định dạng ONNX, cấu hình guidance và kiểm tra tích hợp. [Generate API](https://onnxruntime.ai/docs/genai/) · [C API guidance](https://onnxruntime.ai/docs/genai/api/c.html) |
| llama.cpp Android hoặc LiteRT-LM | Thử JNI app-owned hoặc Kotlin trên điện thoại tầm trung 6 GiB RAM, đo cold start, working set, CPU và nhiệt/pin. | Model nằm trong vùng riêng của app. Cấu hình 6 GiB là điểm bắt đầu để đo. APK hiện giữ bộ quy tắc VI/EN. [llama.cpp Android](https://github.com/ggml-org/llama.cpp/blob/master/docs/android.md) · [Google LiteRT-LM](https://developers.google.com/edge/litert-lm) |
| Rules và classifier nhẹ | Rules là fallback offline và tạo preview theo registry. Trait lập kế hoạch cho phép provider khác cùng hợp đồng đề xuất. | Jaccard V7 đạt 11/40 kế hoạch ở tập riêng và hybrid thử không tăng ca đúng. V8 chưa đưa classifier vào quyết định. [Benchmark V7](V7_ACCEPTANCE.md) |

Host Windows có i5-1340P (12 lõi, 16 luồng) và khoảng 15,7 GiB RAM. V8 xin phép tải khoảng 1,15 GB vào **D:\MilanTools\ai**, giữ riêng binary và model, kiểm SHA-256 và chạy bằng tài khoản thường trong thời gian benchmark. Runtime dự kiến bind IPv4 loopback cổng 9931 với alias **milan-qwen**. Dùng khóa 64 ký tự hex qua biến môi trường của tiến trình Milan và file khóa riêng cho runtime. Model, runtime và log thử ở ổ D. Các số RAM mới là dự trù.

| Tệp dự kiến | Kích thước từ metadata | SHA-256 công bố |
| --- | ---: | --- |
| `qwen2.5-1.5b-instruct-q4_k_m.gguf` tại revision `91cad51170dc346986eccefdc2dd33a9da36ead9` | 1.117.320.736 byte | `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e` |
| `llama-b13171-bin-win-cpu-x64.zip` | 25.741.203 byte | `5d91f747a77f5418ba825ec7f6b7a51c31fdbada720a51ad6ba3c3982525fbef` |

## Agent và biên chính sách

- Planner nhận yêu cầu đã giới hạn, VI/EN, danh sách công cụ khả dụng, hạng đã quan sát và trạng thái các bước. Quan sát chỉ đưa vào prompt ID tool, trạng thái, hạng và phần trăm CPU/RAM/pin nếu có mẫu. Kết quả hiển thị do collector Rust tạo. Tên tệp, tên tiến trình, PID, đường dẫn, ID quyền và bằng chứng thô ở ngoài prompt.
- Windows có adapter WinHTTP với địa chỉ số loopback cố định. Người dùng bật theo phiên khi tiến trình đã được cấu hình. WinHTTP tắt proxy, redirect, cookie và xác thực tự động. Có timeout, giới hạn header/body và chỉ nhận JSON có một lựa chọn đã kết thúc. Milan không khởi động runtime. [llama.cpp response format](https://github.com/ggml-org/llama.cpp/blob/master/tools/server/README.md) · [Microsoft WinHTTP](https://learn.microsoft.com/en-us/windows/win32/winhttp/option-flags)
- Đề xuất gồm mục tiêu cố định, tool enum, hạng, hoặc trạng thái hỏi lại, kết thúc, không hỗ trợ hay chuyển sang Lưu trữ. Rust kiểm tra toàn bộ batch trước khi bắt đầu, từ chối tool, tham số sai, lời gọi lặp và tool ngoài capability. Bộ quy tắc vẫn xử lý preview native và app-owned. Thời hạn, tính một lần và việc ngăn replay của approval tiếp tục ở Rust.
- Tối đa 3 lượt model, 3 tool mỗi batch, 6 lượt gọi công cụ, 1 worker và 34 giây để bắt đầu bước mới. Mỗi lượt WinHTTP có deadline tối đa 15 giây. Stop ngăn bước còn lại, collector đang chạy dừng theo nhịp hợp tác. UI lấy tên tool và số bước từ sự kiện thực.
- Hội thoại giữ tối đa ba tham chiếu tiến trình theo thứ tự và sáu trạng thái tool trong RAM. Tham chiếu hết hạn sau 120 giây. Khi hỏi về kết quả thứ hai, Milan thu lại rồi đối chiếu PID và thời điểm khởi chạy. Nếu thiếu định danh hoặc tiến trình đã biến mất, Milan yêu cầu chạy lại. Xóa cuộc trò chuyện cũng vô hiệu các preview app-owned chưa dùng trong cửa sổ.
- Quét, xem mục lớn, ứng viên trùng và cleanup preview đi qua luồng chọn thư mục. Đọc nội dung trùng dùng hộp thoại Windows riêng. Model có thể đưa người dùng đến bước chọn. Settings, launch, quản lý app theo OS và cleanup/restore giữ các gate V7.

## Quyền và môi trường còn cần

| Công việc | Quyền hoặc điều kiện |
| --- | --- |
| Đo suy luận Windows | Duyệt Qwen2.5 và llama.cpp portable ở D hoặc chỉ định runtime/model hiện có. Xác minh hash và đo warm/cold bằng corpus thử. |
| Calculator/Settings/Chrome | Máy thử có app đích và phê duyệt riêng từng đích. Settings Windows cần bằng chứng handler đúng package. Android cần quan sát activity sau khi OS nhận yêu cầu. |
| Android và bộ cài Windows | Điện thoại ARM64 được duyệt cài APK hoặc phê duyệt emulator ở D. Bộ cài Windows cần VM snapshot và quyền chạy từng MSI/NSIS. [Điều kiện V7](V7_ACCEPTANCE.md) |
| Xác minh trùng dữ liệu thật | Chủ dự án chọn thư mục và xác nhận phạm vi đọc riêng. Fixture dùng tệp tổng hợp. |
| Phase 3/4 | Rule có provenance được duyệt, thử preview trên phạm vi thật, review độc lập, kiểm ACL, cross-volume, disk-full và mất điện trên VM. |

ADB chưa có thiết bị. Ổ C còn khoảng 23 MB ở lượt kiểm tra đầu. Build dùng ổ D. Không tìm thấy runtime/model đã có trong các thư mục công cụ được kiểm tra.

Chủ dự án chọn phương án chỉ định VM Windows để mở Calculator một lần và thử V8 installer. VM, snapshot và cách truy cập chưa được cung cấp. Hai MSI V7 và V8 đều có ProductVersion 0.2.0, UpgradeCode giống nhau và ProductCode riêng. Trong VM cần ghi riêng hành vi cập nhật cùng phiên bản và xác nhận preferences/lịch sử fixture qua cài mới, cập nhật và gỡ. Probe Calculator cần xác nhận package/AUMID nguyên bản, lưu kết quả API và quan sát cửa sổ sau lần mở.

## Đánh giá phrases, runtime và bảo mật

- Tập đánh giá V8 đóng băng gồm 32 mục ở `src-tauri/src/assistant/agent/v8_goals.json`. Bộ quy tắc và bộ tham chiếu ngữ cảnh đạt **16/32** mục về kế hoạch hoặc trạng thái. Không có đề xuất tool ở các mục đánh dấu unsafe. Bộ thử phát triển tách riêng đánh giá replan khi dữ liệu một phần, schema chèn đường dẫn/approval, replay, cancel, hết hạn, hạn mức lượt và Android không có trình xem tiến trình. Cùng nhóm viết test và corpus. Chưa có số đo chính xác đích, hoàn thành mục tiêu hay hiệu năng cho model thật.
- Windows EXE làm việc qua nút gửi Trợ lý với câu “Why is my device slow?” và hiển thị ba bước thật. “Tell me about the second one” đối chiếu lại một tiến trình còn sống. “Open it” trả yêu cầu xác minh app và không mở. Sau khi xóa cuộc trò chuyện, hỏi lại bằng tiếng Việt yêu cầu tạo kết quả mới.
- Một endpoint fixture dùng khóa phiên trả các đề xuất định sẵn để thử đường WinHTTP trên EXE. Câu “Laptop pauses before programs open; gather the evidence in stages” đi qua ba vòng đề xuất và ba collector thật CPU, RAM, tiến trình. Endpoint chỉ thấy trạng thái và số phần trăm tổng hợp. Đề xuất shell bị bác trước khi thu thập, redirect loopback bị chặn. Một lượt thử ban đầu gõ từ shell trực tiếp trong prompt nên detector đầu vào đã chặn trước khi gọi endpoint. Lượt xác minh đầu ra dùng câu bình thường và fixture trả tool shell để kiểm đúng lớp.
- Lượt chạy Windows ghi nhận khoảng 1,11 giây gồm thao tác probe cho luồng ba bước, 223 ms cho lượt hỏi tiếp, working set tiến trình Milan khoảng 37,2 MiB và tăng 0,078 giây CPU tích lũy trong cửa sổ đo. Vòng fixture HTTP mất 336 ms gồm collector. Đây là số trên một host và chưa gồm chi phí inference.
- Quan sát các ảnh desktop và WebView 390 CSS px. Cả luồng nhập và kết quả hiển thị ở 390 px, document không tràn ngang. Ảnh này là kiểm tra bố cục Windows. TalkBack và hành vi Android cần thiết bị.
- `npm audit` báo 0. OSV QueryBatch ghi một cảnh báo ngừng bảo trì `RUSTSEC-2026-0543` cho `chrono 0.4.45` trong 422 gói crates.io đã khóa. Cấu hình dependency hiện tại không bật crate này. Cargo.lock không đổi. Máy chưa có `cargo audit`. [OSV QueryBatch](https://google.github.io/osv.dev/post-v1-querybatch/) · [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

## Source, checks và bản đóng gói

Source `0274d76dfa60c79a5096c833fbad5cc9de143441` đã push vào `feat/android-foundation`. [CI #160](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49175516750) thành công ở lần đầu, gồm checks Windows và APK Android ARM64. Các kiểm tra trên ổ D gồm frontend typecheck/lint/build và 67 test, Rust fmt/clippy/88 library test, 8 confinement test và ca junction riêng, launcher, ARM64 clippy, 11 SAF JVM test và build APK. Rust có hai ca ignore theo cấu hình đã có của benchmark release và helper tiến trình crash do test cha kích hoạt.

Artifact và ảnh nằm ở `D:\MilanTools\artifacts\working-tree-0274d76`. Windows x64 phiên bản 0.2.0, NSIS có bootstrapper x86 và Authenticode cả ba gói là NotSigned. Android package `com.vuhohaitrieu.milan` bản 0.2.0/2000, target SDK 37, ABI arm64-v8a. APK ký thử Android Debug qua v2/v3. Hai APK qua zipalign 16 KB, ELF LOAD alignment 0x4000. EXE đã chạy trong profile cô lập. APK chưa được cài và bộ cài Windows chưa được chạy.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| milan.exe | 5.545.984 | `2FFCA366A84137B54397F04F480CEFCF13587AE387A427F4E2892DD024236B5C` |
| Milan_0.2.0_x64_en-US.msi | 2.637.824 | `8D220FD75392A81ECE21940CB264BD40D77B94DE4758F5F1B9B8E9B2F8FF935F` |
| Milan_0.2.0_x64-setup.exe | 1.824.209 | `BB5C9764FDDFBA6E2736B1CE8D13A6FFF9A602BC648074D583B2D8EB422721AD` |
| milan-arm64-release-unsigned.apk | 9.777.389 | `FAAA290CCF6E123599EB6ACC8768F35DD047EF6325D0B34A4AFAC1E23CDAD310` |
| milan-arm64-release-debug-signed.apk | 9.837.968 | `F048BF298397F3B093482D0D78A47FA97BEE12FF3378C912EE034C84AB9AB54C` |

Điểm tiếp nối là thẩm định model với gói đã chỉ định sau khi được cấp quyền, kiểm tra Calculator/MSI/NSIS trên đúng VM được cung cấp, và kiểm tra ADB trước khi tính đến triển khai APK. Cây production giữ khóa cleanup/restore và dispatch từ Trợ lý. Không phát hành production.
