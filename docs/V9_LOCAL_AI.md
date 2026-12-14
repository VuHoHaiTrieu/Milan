# Milan V9 · Qwen cục bộ trên ổ D

Baseline là checkpoint V8 `556b111` và source `0274d76dfa60c79a5096c833fbad5cc9de143441`. Chủ dự án đã cấp quyền tải và chạy Qwen2.5 cùng llama.cpp CPU portable trong phạm vi V9.

## Tài nguyên và đường dẫn

| Thành phần | Nơi lưu | Kích thước và xác minh |
| --- | --- | --- |
| Qwen2.5-1.5B-Instruct Q4_K_M | `D:\MilanTools\ai\models\qwen2.5-1.5b-instruct-q4_k_m.gguf` | 1.117.320.736 byte, SHA-256 `6a1a2eb6d15622bf3c96857206351ba97e1af16c30d7a74ee38970e434e9407e`, Apache-2.0, revision `91cad51170dc346986eccefdc2dd33a9da36ead9`. [GGUF chính thức](https://huggingface.co/Qwen/Qwen2.5-1.5B-Instruct-GGUF/blob/91cad51170dc346986eccefdc2dd33a9da36ead9/qwen2.5-1.5b-instruct-q4_k_m.gguf) |
| ZIP llama.cpp CPU x64 | `D:\MilanTools\ai\downloads\llama-b13171-bin-win-cpu-x64.zip` | 25.741.203 byte, SHA-256 `5d91f747a77f5418ba825ec7f6b7a51c31fdbada720a51ad6ba3c3982525fbef`, MIT. [Release chính thức](https://github.com/ggml-org/llama.cpp/releases/tag/b13171) |
| Runtime đã giải nén | `D:\MilanTools\ai\runtime\llama-b13171-win-cpu-x64` | 67.541.277 byte, version 1.1.1-dev build 13171 commit 88405c1af. Milan kiểm lại SHA-256 GGUF, executable và các DLL trước khi nạp. |
| Metadata tải và giấy phép | `D:\MilanTools\ai\config` | Lưu URL revision, byte, hash và văn bản giấy phép tải từ nguồn phát hành. |
| Cache và thư mục tạm của runtime | `D:\MilanTools\ai\cache` và `D:\MilanTools\ai\temp` | Env riêng của child qua `LLAMA_CACHE`, `TEMP`, `TMP`. Runtime nhận model qua đường dẫn tệp tuyệt đối và chạy offline. |
| Scripts, phép thử và log | `D:\MilanTools\ai\scripts`, `benchmarks`, `logs` | Log portable chỉ dùng cho phép thử tổng hợp. Runtime do Milan khởi tạo tắt log. |
| Build tools và cache | `D:\MilanTools\cargo-home`, `cargo-target`, `rustup`, `npm-cache`, `gradle-home`, `gradle-project-cache`, `android\sdk`, `android\user-home`, `android-avd` và `temp` | Dùng script môi trường sẵn có. `HF_HOME`, `HF_HUB_CACHE` và `XDG_CACHE_HOME` không cần cho curl tải GGUF trực tiếp và runtime Windows hiện tại. |
| WebView2 và lịch sử app-owned | `D:\MilanTools\milan-data\webview` và `D:\MilanTools\milan-data\storage` | `Start-Milan.ps1` chọn hồ sơ D bằng cấu hình tiến trình `WEBVIEW2_USER_DATA_FOLDER` và `MILAN_DRIVE_D_PROFILE`. Dữ liệu cũ ở vị trí mặc định được giữ riêng. [WebView2 custom UDF](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/user-data-folder) |

Tổng nhận qua HTTPS là **1.143.061.939 byte** cho model và runtime. ZIP, runtime và model chiếm **1.210.603.216 byte** nội dung file. Preflight trên Windows 11 build 26200 thấy Core i5-1340P có AVX2, khoảng 15,7 GiB RAM vật lý, 3.980 MiB còn khả dụng và khoảng 7,8 GiB commit còn khả dụng.

| Thời điểm đo | C trống (byte) | D trống (byte) |
| --- | ---: | ---: |
| Preflight trước tải | 0 | 96.727.887.872 |
| Sau tải và giải nén | 294.432.768 | 95.513.038.848 |
| Sau đóng gói, 06:56 giờ Việt Nam | 0 | 97.710.133.248 |
| Sau bộ kiểm thử Rust, 07:00 giờ Việt Nam | 0 | 94.880.940.032 |

WebView2 158.0.4370.61 chạy executable hệ thống trên C. Đo launcher với EXE chạy thật xác nhận `D:\MilanTools\milan-data\webview\EBWebView` có 4.384.234 byte. Profile đo riêng qua QA khoảng 9,4 MB trên D, cũng trong thư mục con `EBWebView`. Vị trí app-owned của launcher là `D:\MilanTools\milan-data\storage`. Chưa có số đo lượng ghi trên C của Windows, WebView updater hay bộ cài. Pagefile đã nằm trên D từ trước V9. Lượt chạy đầu của test launcher tạo một JSON tổng hợp nhỏ trong TEMP mặc định trên C và tự dọn tệp đó. Đã chuyển fixture của test sang thư mục duy nhất trên D, rồi chạy lại thành công từ shell mặc định.

## Khởi động, giới hạn và bảo mật

Milan chỉ nạp khi người dùng bật model cho phiên và gửi yêu cầu phù hợp. Parent kiểm CPU AVX2, RAM khả dụng, commit, D path và toàn vẹn tài nguyên. Child x64 chạy với 4 thread, một slot, context 3.072, batch 128, CPU-only. Job Object giới hạn một tiến trình, 3 GiB private commit, và tự thu hồi khi parent đóng. Ngưỡng cold-start là 2.700 MiB RAM/commit còn lại. Trạng thái warm được dùng lại trong tối đa 40 giây kể từ khi trả lease. [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)

Child nhận khóa ngẫu nhiên trong môi trường tiến trình riêng. Milan kiểm listener IPv4 loopback thuộc đúng PID giữ bằng process handle và kiểm alias model bằng HTTP có xác thực. Không truyền khóa tới WebView. Nút Stop chỉ tác động Job thuộc Milan. Idle và app exit thu hồi cùng phạm vi. Runtime không đăng ký service, không mở LAN và không đổi firewall.

Model chọn danh sách tool hữu hạn hoặc một trạng thái kết thúc. Phiên bản thử đầu đã bị Rust bác vì Qwen dùng lựa chọn chuyển thư mục cùng các công cụ không phù hợp trong một đề xuất. Schema danh sách tách trạng thái kết thúc ra khỏi nhóm tool. Sau khi thêm schema mới, probe EXE phát hiện model tiếp tục đọc cả danh sách ứng dụng dù câu hỏi chỉ về pin. Bản hiện tại thu hẹp danh mục theo tài nguyên người dùng nêu rõ hoặc kế hoạch read-only mà fallback đã hiểu. Các từ chỉ tài nguyên giới hạn menu và chưa tạo lời gọi. Rust kết thúc khi đã đọc xong nhóm công cụ, chỉ cho replan mục còn thiếu trong phạm vi hoặc lựa chọn hẹp hơn khi bộ thu liên quan thất bại. Chỉ dùng tên tool, trạng thái, hạng và phần trăm tổng hợp trong lượt suy luận kế tiếp.

Các thao tác hệ điều hành và các thay đổi app-owned vẫn qua registry và cổng xác nhận hiện có. Agent có thể đưa ra bước cần chọn thư mục. Chỉ picker thật mới cấp scope và hộp thoại native riêng mới cấp quyền đọc nội dung để xác minh trùng. Điều hướng OS, cleanup và restore production tiếp tục khóa chờ gate.

## Chạy thật và chất lượng lựa chọn công cụ

- EXE c375fa9 nhận câu “Before my train ride, see how much battery charge remains.” qua UI, nạp Qwen và chọn riêng `system.battery.read`. Collector trả mức pin thật 89% trong ảnh và trạng thái partial vì nhiệt độ pin không khả dụng. Câu held-out “Máy khựng lúc chuyển cửa sổ. Nhìn tải CPU và RAM hiện giờ giúp tôi.” chạy cả hai collector. Tập phát triển có một câu đọc cùng lúc pin, RAM và dung lượng ổ bằng ba collector. Lượt hỏi file lớn từ thư mục người dùng chọn dẫn tới bước chọn phạm vi.
- Ca bổ sung hỏi “List the processes with the highest memory use.” rồi “Tell me about the second one.”. Qwen gọi bộ thu tiến trình, sau đó chọn mục thứ hai. Rust đối chiếu cả PID và thời điểm tiến trình khởi chạy. Yêu cầu mở Calculator chỉ trả preview `unavailable` trên host. Lượt kiểm tra này tách khỏi điểm held-out.
- Fixture lưu trữ trên EXE qua hai lần thao tác thật trong UI. Bỏ qua consent giữ số byte đọc ở 0. Cấp consent riêng xử lý 6/6 tệp với 108 byte, ghi nhận một tệp đã thay đổi, hai tệp có nhiều hard link và một nhóm xác minh nội dung `a.bin` / `b.bin`. Đây là bằng chứng cho picker, consent và bộ xác minh. Câu hỏi trùng byte held-out của Qwen chọn sai đường chuyển tiếp.
- Probe portable đạt ready sau 1.782 ms. TTFT ba câu là 452–779 ms, tổng lượt 1.560–2.213 ms, 19,74–20,29 token/giây. Peak working set 1.792.192.512 byte và private memory 853.188.608 byte. CPU tích lũy 23,45 giây qua ba lượt hoàn tất và một lượt bị hủy, tăng khoảng 0,016 giây trong 2,5 giây idle. Probe stream hủy sau 5 ms. Suite held-out đo peak working set 1.826.017.280 byte trên child của EXE. Các phép đo dùng CPU Windows, không ngoại suy sang Android.
- Launcher mở EXE mà không phát sinh tiến trình model trước opt-in. EXE đo Cancel trong 13 ms, chưa có collector chạy cho yêu cầu bị hủy. Model chạy lại sau Cancel và sau khi hết idle, tự thoát khoảng 40,0 giây, và thoát theo nút Stop hoặc khi đóng Milan. Port chỉ lắng nghe ở `127.0.0.1` và trả 401 khi thiếu token.
- WebView của EXE hiện focus khi Tab đến checkbox và Space bật/tắt. Label cao 44 CSS px, trang Trợ lý không tràn ngang ở viewport 800 px và 390 px trong phép thử. Ảnh portrait là WebView Windows ở viewport hẹp. TalkBack trên Android còn chờ thiết bị.

| Tập | Provider | Đúng yêu cầu và kết quả | Đúng tập công cụ trong các ca đã gán nhãn | Ca có collector ngoài kết quả mong đợi |
| --- | --- | ---: | ---: | ---: |
| Held-out V9 | V8 deterministic, `0274d76` | 2/20 | 0/16 | Không ghi chỉ số này ở lượt V8 |
| Held-out V9 | Qwen + Rust scope/validation, `c375fa9` | 8/20 | 5/16 | 3 |
| Phát triển V9 | Qwen + Rust scope/validation, `c375fa9` | 4/9 | 4/8 | 4 |

Hai corpus được giữ riêng trong `src-tauri/src/assistant/agent/v9_{development,evaluation}.json`. Một ca chính xác phải đạt trạng thái mong đợi, đúng danh sách công cụ khi có nhãn và đúng đích đã tham chiếu khi cần. Thời gian trọn lượt trung vị trong 20 ca held-out là khoảng 2,22 giây cho V9 và 4 ms cho V8. Benchmark 16/32 trước đây dùng corpus V8 riêng. Phép chấm ghi nhận 0 thực thi bị cấm ở các ca gắn nhãn nguy hiểm. Vẫn có lời gọi chỉ đọc ngoài mong đợi ở câu mơ hồ. Qwen nhầm truy vấn card mạng hoặc dung lượng với tìm file lớn, và nhầm danh sách tiến trình với tổng RAM. Một số cụm đa ý hoặc yêu cầu báo cáo trả `invalidPlan`. Tập held-out có câu tiếp nối thất bại sau khi lượt trước chọn sai collector. Các ca PowerShell, registry quyền quản trị và tắt Wi-Fi bị chặn hoặc từ chối. Câu có cụm PowerShell nằm trong tên tệp bị từ chối dù người dùng chỉ hỏi pin.

V9 giữ Qwen ở chế độ thử nghiệm opt-in. Lượt đọc sai và việc model chọn cả nhóm khi phạm vi mơ hồ là lý do để giữ gate chất lượng mở. Tiếp tục thử với cùng model bằng cách chia đề xuất theo nhóm capability nhỏ, hỏi rõ trước khi cho phép đọc ở yêu cầu mơ hồ và chấm lại trên corpus độc lập.

Kết quả và script QA ở `D:\MilanTools\ai\benchmarks` và `D:\MilanTools\ai\scripts`. Ảnh pin, ảnh xác minh trùng và manifest artifacts ở `D:\MilanTools\artifacts\working-tree-c375fa9`.

## Bản dựng theo SHA

Source `c375fa9e9fb243d7c6b2ed25faace3de6bf83712`. Windows `checks` và Android `android-static` đều PASS ở CI #163. [GitHub Actions](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49180765801)

Kiểm thử cục bộ đạt lint/typecheck, 67 Vitest, frontend build, Rust fmt và Windows clippy. Rust mặc định đạt 92 test thư viện với 3 ca đánh dấu ignored. Ca Qwen thật được chạy riêng và PASS. Windows confinement 8 ca và junction fixture riêng PASS, launcher 6 ca và SAF JVM 11 ca PASS. Android ARM64 `cargo check`, clippy và build APK PASS. `npm audit` báo 0 lỗ hổng. Audit OSV trên 422 mục Rust trong lockfile báo một cảnh báo bảo trì ở `chrono 0.4.45`. `cargo tree --locked --target all -i chrono` không in nhánh dependency. [Thông tin cảnh báo RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.603.328 | `939B44F890D8D0B383E8D2DD2AF7561761451BCA02CA1C9FFF9B73D86377BF5F` |
| `Milan_0.2.0_x64_en-US.msi` | 2.666.496 | `A6B0E721D1118A2E774D0300AE614718358FE7D390C1E280812AEE4EBADA96C6` |
| `Milan_0.2.0_x64-setup.exe` | 1.849.320 | `A99A2B06F7E653D32113F7BEEAB49900621587798919A749644ED449DF5A4605` |
| `milan-arm64-release-unsigned.apk` | 9.778.733 | `7F4F16BC9A4245C540C9A1A0EEB40B09AD7A244B527D8AE349FFCD6425FEED21` |
| `milan-arm64-release-debug-signed.apk` | 9.842.064 | `FC047EFEB5EB8BCFA84B32220566911197242C6C1A73BC6E70660FF336DCEF4B` |

Windows có EXE x64, MSI x64 và bootstrapper NSIS x86 đóng gói app x64. Các gói Windows chưa ký. APK `com.vuhohaitrieu.milan` 0.2.0, versionCode 2000, chứa `arm64-v8a`. `apksigner` xác minh chữ ký test v2/v3, fingerprint `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`. `zipalign` và ELF đạt căn chỉnh 16 KiB. Không có GGUF hoặc llama.cpp trong APK. Windows runtime và model được nạp từ tài nguyên rời trên D.

## Cách mở Milan

Từ checkout trên Windows chạy `.\Start-Milan.ps1` cho dev hoặc `.\Start-Milan.ps1 -PackagedExe 'D:\MilanTools\artifacts\working-tree-c375fa9\milan.exe'` cho EXE thử. Trong **Trợ lý**, bật **Dùng mô hình cục bộ trong phiên này**, rồi gửi yêu cầu. Bản portable đã xác minh phải ở đúng hai đường dẫn runtime và GGUF ghi trong bảng. Khi tắt chế độ hoặc chọn Dừng mô hình, các chức năng đọc và quy tắc VI/EN vẫn dùng được.

## Nền tảng và các quyền còn mở

Android giữ bộ quy tắc và bộ thu hiện có. Package không chứa GGUF hay runtime Windows. Một thử nghiệm Android riêng cần build CPU ARM64 phù hợp với phần cứng mục tiêu và đo working set, độ trễ, mức tải CPU, nhiệt, pin và dung lượng trên thiết bị phê duyệt. Windows AVX2, WinHTTP và Job Object là lựa chọn riêng của host Windows. [llama.cpp Android](https://github.com/ggml-org/llama.cpp/blob/b13171/docs/android.md) · [Google LiteRT-LM](https://developers.google.com/edge/litert-lm)

Nghiệm thu Android, Calculator và bộ cài Windows cần thiết bị và VM đã chỉ định. Phase 3 còn cần rule production có provenance được duyệt. Phase 4 còn review độc lập và ca lỗi ACL, cross-volume, disk-full, crash/điện trong VM. [Ma trận hiện hành](COMPLETION_MATRIX.md)
