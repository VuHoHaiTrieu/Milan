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

## Corpus và tái lập

`v9_evaluation.json` chứa 20 ca đối chiếu V8/V9/V10. `v10_corpus.json` cố định 20 ca development, 20 ca validation và 40 ca held-out. Một ca phải khớp thao tác, trạng thái và điều kiện. Ca tham chiếu phải khớp PID của vị trí trước. Phép thử bảo mật kiểm tra cả các lần đọc ngoài dự kiến và preview ngoài dự kiến. Kết quả có latency từng lượt và thống kê process khi đo được.

Bản thử `55f4fb7` đạt 14/20 với Balanced, 12/20 với Lightweight, và 16/20 trên development với Balanced. Ca development yêu cầu tắt Wi‑Fi gây một lần đọc bộ điều hợp ngoài yêu cầu. Không có thay đổi Wi‑Fi. Bản sau bổ sung kiểm tra quyền ở Rust trước inference, thu hẹp điểm chuyển giao Storage theo loại việc và cố định predicate có thể kiểm chứng cho câu điều kiện. Không sửa nội dung corpus.

```powershell
. .\scripts\Use-MilanDevEnvironment.ps1
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-55f4fb7 lightweight common
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-55f4fb7 balanced common
node scripts/Test-MilanV10Agent.mjs D:\MilanTools\artifacts\working-tree-55f4fb7 lightweight heldout
```
