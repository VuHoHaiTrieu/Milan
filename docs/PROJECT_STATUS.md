# Trạng thái dự án

## Tách lõi agent và tổng hợp tài liệu với XLSX · 2027-01-02

Cargo workspace có package độc lập `milan-agent-core`. CLI dùng planner, trình đọc và bộ mã hóa Office chung với Tauri. Assistant Windows có thể chọn tài liệu UTF-8 cùng XLSX, xem kết quả từng nguồn rồi duyệt lưu một DOCX mới. Biên nhận phiên độc lập phân biệt đầy đủ, từng phần, bị chặn và dừng. Gói Word chỉ được chuẩn bị khi có đủ bằng chứng bắt buộc. [Quyết định kiến trúc](ARCHITECTURE_DECISIONS.md) · [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Đối soát XLSX và chạy EXE qua broker · 2027-01-02

Trợ lý Windows có đối soát 2–3 XLSX người dùng chọn theo cột khóa và cột giá trị. Phép ghép giữ đủ hợp khóa, phân biệt thiếu khóa, thiếu giá trị và sai khác. Tệp Excel xem trước được lưu qua picker tạo mới và hậu kiểm byte. Adapter dùng Calamine 0.41.0 MIT, đọc từng ô với giới hạn archive, dòng và cột. Model và dữ liệu bên ngoài không tham gia vào thao tác này. [Kiến trúc](ARCHITECTURE_DECISIONS.md) · [Backlog nghiệm thu](COMPLETION_MATRIX.md)

Windows #59 chứng minh Node trực tiếp trả đúng stdout, stderr và mã 37 dưới token giới hạn. #63 cô lập lỗi ở đường `Start-Process`/pipe quản lý khi được gọi từ worker. Native `CreateProcessW` cùng worker hoạt động. Broker mới xác minh token của EXE và giữ oracle WebView2/Tauri IPC hiện có. #303 bắt được lỗi API khi đọc tên mục ZIP, đã sửa trong `8b19594`. [Đối chứng Windows](AUTONOMOUS_AGENT_BLOCKERS.md) · [CI #303](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53305254011) · [CI #304](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53305778144)

Kiểm OSV ghi 443 bản crate, một thông báo bảo trì `chrono` ngoài đồ thị build/runtime của ba target. npm audit production ghi 0 advisory. Host lúc 20:50:22 còn `228.192.256` byte trên C, cả ba VSIX giữ khóa và chưa thu hồi byte nào. Android chạy lại với AOSP API 35 x86_64 và cùng oracle; hồ sơ APK giữ SHA nguồn sản phẩm riêng với SHA của harness. [OSV](D:/MilanTools/artifacts/critical-recovery/34379b3-osv.json) · [Giấy phép](D:/MilanTools/artifacts/critical-recovery/8b19594-license-inventory.json) · [DriveGuard](D:/MilanTools/artifacts/critical-recovery/8b19594-host-preflight.json) · [Android #29](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53306046076)

`8b19594` qua CI #304 và vòng đời MSI/NSIS của #62. Windows hosted mở được EXE quyền thường. Việc xác nhận giao diện qua WebView và IPC vẫn bị chặn. #66 tái hiện lỗi `0x80010108` ở `EnsureCoreWebView2Async` bằng ứng dụng WinForms độc lập trên hai runner. #29 dừng trước cài do ANR System UI. Đã kiểm hash các gói Windows và Android trên D. Nghiệm thu tiếp theo cần Windows desktop tương tác đã cấp quyền với WebView2 hoạt động, và guest Android ổn định hoặc thiết bị ARM64 được phép. [Runtime](RUNTIME_ACCEPTANCE.md) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/checkpoint-8b19594.json)

## Tra cứu hai danh mục và phục hồi worker Windows · 2027-01-02

`68c1cad` thêm điều kiện hoàn thành theo danh mục, bộ chọn không cần model và điều khiển VI/EN trong Trợ lý. Đã đo API thật và hậu kiểm Markdown trên ba runner Windows. Lượt đối chứng `SmolLM3-3B Q4_K_M` được ghim byte và SHA-256, chỉ chạy trong fixture. Bộ cài Windows vẫn dùng Tauri và hệ thống quyền hiện hành. [Kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) · [Đối chứng](AUTONOMOUS_AGENT_BENCHMARK.md)

CI #300 trên `68c1cad` qua lint, typecheck, build, 94 frontend test, Rust format, Clippy, 215 Rust library test, 8 test tích hợp, 5 lượt Windows riêng và xác thực tập AI Lab. Hai ABI Android qua `cargo check`, dựng APK ký thử v2/v3 và kiểm căn 16 KiB. npm audit production có 0 advisory. OSV kiểm 432 package trong Cargo.lock, ghi một thông báo bảo trì `chrono` ngoài cây dependency runtime của Windows và Android ARM64. [CI #300](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281608557) · [npm audit](D:/MilanTools/artifacts/critical-recovery/68c1cad-npm-audit.json) · [OSV](D:/MilanTools/artifacts/critical-recovery/68c1cad-rust-osv.json)

Windows #54 cô lập `0xC0000142` ở tổ hợp cờ `CREATE_NO_WINDOW`, PE console và token deny-only. `69eeabb` đổi bộ thử runner sang console thường và bỏ sửa ACL. Windows #55 vượt lỗi nạp, rồi dừng khi `whoami` trả `Access is denied`. `b477dbb` xác minh mức integrity và desktop của chính worker qua Windows API. DOC-04 ở host vẫn chờ DriveGuard và thao tác foreground. G0/G4/G5/G6 cần bằng chứng tự chủ trên phiên Tauri tương tác. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md)

`d0468ea` qua CI #301 và Windows #57, có đủ EXE, MSI, NSIS và APK đã kiểm hash trên D. `b477dbb` xác minh worker non-admin ở integrity Medium trên runner #56. Luồng vẫn dừng ở bước khởi chạy harness với `Access is denied`; `dc5ad43` thử gọi harness bằng console của worker. Android AOSP #26 hiện Overview bên dưới ANR, và #27 thử chờ Home ổn định trước cài. Điểm acceptance hiện tại 0/60 với 60 ca NOT_RUN. [Bàn giao](RUNTIME_ACCEPTANCE.md) · [Bộ chấm](AUTONOMOUS_AGENT_BENCHMARK.md) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/checkpoint-d0468ea.json)

Kết quả cuối của #58 vẫn thiếu log và mã thoát của harness, dù worker Medium đã ghi biên nhận. Android #27 dừng trước cài sau 20 mẫu, vì không đạt ba mẫu Home ổn định liên tiếp. Ảnh và log đều ghi hộp thoại ANR hệ thống. Không tính hai lượt này vào điểm nghiệm thu sản phẩm. Tài nguyên xác minh tiếp theo là một phiên Windows tương tác đủ dự trữ với hồ sơ editor đã duyệt, cùng một guest Android ổn định hoặc thiết bị ARM64 được cấp quyền. [Windows #58](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53284672963) · [Android #27](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53284095246)

## Phân tầng giải nghĩa và lập kế hoạch · 2027-01-02

`ef3fc0b` tách giải nghĩa mục tiêu hai nguồn khỏi định vị control và thực hiện. Luồng tra cứu dùng goal planner để loại các bước không còn đường đủ lượt, tự chọn bước bắt buộc và tự chốt sau ba bản ghi đã kiểm. Thay đổi ở desktop goal, research agent và hai thành phần Trợ lý. Model #16 chạy lại bốn Qwen trên cùng oracle. Ở nhánh tách, một nháp đúng và bốn lần từ chối đúng trong 12 lượt. [Kiểm toán kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) · [Đối chứng](AUTONOMOUS_AGENT_BENCHMARK.md)

`2a9a86c` là source gói và CI #298. Kiểm frontend lint, typecheck, build và 94 test, Rust format, Clippy, 213 test thư viện, 8 tích hợp và 5 phép Windows riêng đều đạt. Windows #51 qua cài mới, nâng cấp từ fixture cùng payload và gỡ. APK ARM64 ký thử qua static và căn 16 KiB. Bốn gói được xác minh theo SHA-256 trên D. [CI #298](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53194448623) · [Kết quả và artifact](RUNTIME_ACCEPTANCE.md)

`1502577` bổ sung phép đo thao tác tra cứu thật trong runner Windows. Luồng sản phẩm xác minh ba revision Wikipedia, truy vấn thêm Crossref, tự tạo Markdown và đọc lại đúng byte. Mô hình là Qwen3-1.7B trong runner thử, còn ca chạy Tauri tương tác chờ môi trường. [Biên nhận](D:/MilanTools/artifacts/critical-recovery/1502577-live-public-research.json)

Không thay đổi Android Manifest, Tauri capabilities hay lockfile. npm production audit có 0 advisory. OSV so 432 bản crate, ghi một thông báo bảo trì `chrono` ngoài cây đang dùng ở hai target. Còn ba VSIX bị khóa với lỗi chia sẻ. DriveGuard chặn DOC-04 và pilot quyền theo nhiệm vụ giữ ở fixture. Mục tiêu tổng quát vẫn chưa đạt. Khi có desktop thường đủ dự trữ, chạy launcher DOC-04 với dữ liệu tổng hợp và đo các tiêu chí thu hồi/Stop cùng hậu kiểm. [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/2a9a86c-native-acceptance/score.json) · [OSV](D:/MilanTools/artifacts/critical-recovery/2a9a86c-rust-osv.json) · [Điều kiện môi trường](AUTONOMOUS_AGENT_BLOCKERS.md)

`44845bc` sửa ràng buộc trước và sau rồi qua CI #299, vòng đời Windows #52 và Android static. Lượt model #18 có ba nháp đúng và bốn lần dừng đúng ngoài phạm vi trong nhánh tách diễn giải. Tập 150 native giữ một BLOCKED và 149 NOT_RUN, gồm 60/60 acceptance NOT_RUN. C lúc 14:28 còn khoảng 540 MiB và cả ba VSIX vẫn khóa. Cổng runtime Windows chờ host đủ dự trữ hoặc desktop tương tác được cấp quyền. Hai thử nghiệm emulator Intel phát hiện ANR trước khi cài Milan. [Lượt #18](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53197200307) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-breakthrough-checkpoint-44845bc.json)

## Khôi phục trí tuệ tự chủ · 2027-01-02

Mã sản phẩm `b46e255d58e251b734742f2e649dcae449f753bb` đưa lập kế hoạch trên trạng thái hữu hạn vào luồng ghép hai nguồn UIA và phân tích tối đa ba tài liệu đã chọn. Auto chuyển yêu cầu báo cáo Word vào cửa sổ chọn tệp. Backend giữ lỗi riêng từng nguồn, giữ đoạn trích và số dòng từ các nguồn đọc được, sau đó chuẩn bị báo cáo cho hộp thoại lưu hiện hành trên Windows. Thay đổi ở Rust planner, desktop adapter, knowledge, IPC và hai thành phần Trợ lý. [Kiến trúc và câu thử](GENERAL_COMPUTER_INTELLIGENCE.md)

CI #296 qua đúng SHA, gồm lint, typecheck, build, 94 test frontend, Rust fmt/Clippy, 211 test thư viện, 8 tích hợp và 5 phép Windows chạy riêng. Hồi quy mới đọc lại DOCX thật từ fixture một CSV lỗi và một TXT hợp lệ. Kiểm DriveGuard ở fixture qua, npm production audit có 0 advisory. OSV so 432 gói trong Cargo.lock, báo một mục bảo trì `chrono` 0.4.45. Cây phụ thuộc Windows x64 và Android ARM64 đang dùng không liệt kê crate này. [CI #296](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53187300095) · [Báo cáo OSV](D:/MilanTools/artifacts/critical-recovery/b46e255-rust-osv.json)

Hai Qwen mới chạy thật cùng hai model đang có. Hiện tượng lặp lại là soạn nháp sau một nguồn hoặc lấy sai nguồn dù choice qua schema và còn thời gian. Bốn model có 0/3 ca mới trong fixture quyết định #14. Hành vi chính sách hiện giữ xác minh dữ liệu trước khi mở thẻ duyệt. [Biên nhận model #14](D:/MilanTools/artifacts/critical-recovery/efb9763-model-receipts.json) · [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md)

Ổ C dưới DriveGuard, ba VSIX còn khóa. Windows runtime tương tác ở source này dừng tại preflight, `DOC-04` BLOCKED và 149 ca khác NOT_RUN. Tập acceptance có 60 NOT_RUN. Android vật lý đang hoãn theo yêu cầu. Việc ưu tiên tiếp theo khi có desktop đủ điều kiện là chạy `DOC-04` từ launcher có DriveGuard và kiểm luồng Word với tệp thử, sau đó tiếp tục tập native theo oracle đã ghim. [Biên nhận](D:/MilanTools/artifacts/critical-recovery/b46e255-native-acceptance/receipt.json) · [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md)

Bốn gói thử đã đối chiếu kích thước và SHA-256 trên D. Windows #50 qua vòng đời bộ cài fixture, APK cùng source qua kiểm tĩnh. Android Intel #22 quan sát Tổng quan dưới hộp thoại ANR của guest. Linux #23 dừng vì quyền KVM. Lượt model #15 trên source này tái hiện điểm của cả bốn model. [Kết quả theo nền tảng](RUNTIME_ACCEPTANCE.md) · [Biên nhận model](D:/MilanTools/artifacts/critical-recovery/b46e255-model-receipts.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-b46e255.json)

## Hoàn thiện Auto tìm tệp và kiểm tra model · 2026-12-31

Auto có thể biên dịch yêu cầu tìm tệp VI/EN thành bộ lọc typed gồm loại, phần mở rộng, tên, ngưỡng dung lượng, thời gian sửa và cách sắp xếp. Màn hình Lưu trữ hiển thị bộ lọc, yêu cầu chọn phạm vi mới và chạy qua scanner sẵn có của Windows/Android. Kết quả một phần, hủy và lỗi tiếp tục dùng trạng thái gốc. Hồi quy gửi bộ lọc vào scanner Windows trên fixture thực và kiểm tra JSX song ngữ. [Kiểm toán năng lực](GENERAL_COMPUTER_INTELLIGENCE.md) · [Chính sách](AI_ACTION_POLICY.md)

Lượt #11 so prompt đầy đủ và rút gọn với cùng năm ca, bổ sung ba ca mới. Prompt gọn giảm token đầu và độ trễ, đồng thời làm Qwen 1.5B từ 2/5 xuống 0/5. Bản sản phẩm giữ prompt ổn định và tiếp tục thử biến thể ngắn trong bộ test. Hybrid đạt 8/8 của fixture. Pilot quyền theo nhiệm vụ bổ sung phép từ chối ghi qua hard link trỏ sang fixture khác. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Lượt #11](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52966557805)

SignTool SHA-256 xác minh catalog Notepad và timestamp Microsoft tại thời điểm signer còn hạn. C vẫn dưới 5 GiB, Restart Manager xác nhận PID VS Code 10480 giữ ba VSIX. `DOC-04` dừng trước chạy, 149 ca khác `NOT_RUN`, toàn bộ 60 acceptance `NOT_RUN`. Lần nghiệm thu tiếp theo cần host qua DriveGuard hoặc desktop Windows tài khoản thường đã cấp quyền. [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/1e62516-native-acceptance/score.json)

`1e62516` là nguồn đóng gói. Windows #49 qua vòng đời MSI và NSIS. CI #293 xác minh APK cùng SHA, v2/v3 và căn 16 KiB. Bước hard link của Windows #293 vấp sharing violation do tạo alias sau khi ghim các thư mục thử. `1715148` chuyển bước chuẩn bị alias lên trước cấp quyền, chỉ sửa mô-đun `cfg(all(test, windows))`. Windows CI #294 qua 94 frontend, 207 Rust thư viện, 8 tích hợp và 5 phép riêng. Không cần dùng lại một gói sản phẩm khác chỉ vì đổi fixture. [CI #294](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52968996804) · [Bộ cài #49](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52967773001) · [Launcher và guard](D:/MilanTools/artifacts/critical-recovery/1e62516-windows-hosted/preview-preflight.json)

Android static CI #294 và model #13 đạt trên cùng SHA kiểm thử. Kiểm OSV trên Cargo.lock công bố trả một thông báo bảo trì cho crate ngoài đồ thị normal/build của hai target phát hành. Đã đối chiếu lại đường dẫn D và quyền ở Win32 fixture. Hồ sơ ghi riêng SHA sản phẩm, SHA kiểm thử và SHA tài liệu. [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-1715148.json) · [Biên nhận model](D:/MilanTools/artifacts/critical-recovery/1715148-model-ab.json) · [Security](../SECURITY.md)


## Điều phối lai và kiểm quyền theo nhiệm vụ · 2026-12-31

`f61809b` đưa biểu diễn mục tiêu hai cửa sổ vào Auto của Tauri. Planner theo ràng buộc chọn nhãn UIA từ menu typed, giữ thứ tự người dùng yêu cầu và chuẩn bị thẻ cho đích đã đăng ký. Đường model giữ scope hiện hành. Model ghi thời gian trao đổi, token, cache và pha prompt/decode nếu server trả đủ số liệu. `dd5c288` sửa lỗi compile phép đối chiếu hash trong fixture và lấy thông tin CPU/RAM runner. [Kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) · [Lượt lỗi trước khi sửa](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52928145190)

CI #288 qua 93 frontend, 202 Rust thư viện, 8 tích hợp và 5 phép Windows chạy riêng, gồm pilot quyền theo nhiệm vụ. Harness quyết định chấm bộ tham chiếu và nhánh suy luận theo ràng buộc 5/5 mỗi chế độ. Pilot vẫn giới hạn trong test Windows và chờ các gate an toàn Tauri để bật. npm audit production trả 0 advisory. Cục bộ kiểm Rust format, validate bộ dữ liệu AI Lab và digest catalog native. [CI #288](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52929114199) · [Chính sách](AI_ACTION_POLICY.md)

Android static cùng SHA qua kiểm Rust, build ARM64 và APK ký thử v2/v3, căn 16 KiB. Bản tải về D khớp SHA-256 với manifest. Emulator của SHA này chưa chạy, Android vật lý tiếp tục hoãn. [Manifest](D:/MilanTools/artifacts/critical-recovery/dd5c288-android-static/package/android-package.json)

`DOC-04` dừng trước khi thực thi. Restart Manager xác định VS Code PID `10480` giữ ba VSIX, kiểm độc quyền trả `0x80070020`. Lần DriveGuard 15:11 ghi C còn 172 MiB. Native giữ 0 ca chạy, một BLOCKED, 149 NOT_RUN, gồm 60/60 acceptance NOT_RUN. Phiên Notepad host trùng digest đã duyệt. Lượt tiếp theo chỉ chạy DOC-04 sau khi qua DriveGuard hoặc có desktop VM tài khoản thường được cấp quyền và định danh hợp lệ. [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/dd5c288-native-acceptance/score.json)

Lượt model #9 tách lỗi chọn công cụ của 1.5B, chi phí xử lý prompt của 4B và các lần 4B chọn nháp sai. `d461ca4` giới hạn menu soạn nháp theo đích đã yêu cầu, yêu cầu làm rõ hai nguồn chưa xác minh và đọc lại UIA trước khi phát thẻ. Thêm hai kiểm hồi quy. Preflight của SHA mới vẫn trả `CReserve`. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Biên nhận native mới](D:/MilanTools/artifacts/critical-recovery/d461ca4-native-acceptance/score.json)

CI #289 của `d461ca4` qua 93 frontend, 204 Rust thư viện, 8 tích hợp, 5 phép Windows chạy riêng và Android static. APK ARM64 v2/v3 căn 16 KiB đã tải sang D và kiểm lại hash. Model #10 tái lập kết quả 5/5 hybrid, 5/5 tham chiếu, 2/5 Qwen 1.5B và 0/5 Qwen 4B ở bộ quyết định. Không có ca Tauri mới thực thi qua DriveGuard. [CI #289](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52930665760) · [Lượt model #10](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52930665810) · [Manifest APK](D:/MilanTools/artifacts/critical-recovery/d461ca4-android-static/package/android-package.json)

Windows #47 qua cài mới, nâng cấp fixture và gỡ MSI/NSIS, giữ dữ liệu mẫu. EXE/MSI/NSIS chưa ký đã đối chiếu SHA-256, kích thước và archive từ GitHub. Shortcut nghiệm thu Notepad trỏ đúng EXE mới trên D và có bản sao shortcut trước. Luồng editor tương tác giữ trạng thái BLOCKED. [Windows #47](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52930737065) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/d461ca4-windows-hosted/packages/windows-packages.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-d461ca4.json)

## Registry ghép bằng chứng theo mục tiêu · 2026-12-31

`9256363` dùng chung registry soạn nháp cho Ghi chú tạm và Notepad, tách thu thập nhãn, bỏ nhãn, chọn đích. Auto giữ tối đa hai nhãn từ cửa sổ đã cấp quyền, ghép nguyên văn theo thứ tự model chọn và đọc lại trước khi chuẩn bị thao tác. Thay cửa sổ hoặc phiên bản quan sát làm mất hiệu lực nhãn. `cc656db` sửa khởi tạo revision trong fixture sau khi Windows clippy và benchmark model lần đầu dừng khi compile test. [Kiểm toán kiến trúc, phương án cấp quyền và ma trận Android](GENERAL_COMPUTER_INTELLIGENCE.md)

Lượt #6 phát hiện cả hai Qwen không đạt ca ghép mới dù Qwen 4B đạt hai ca Win32 đã có. `44aa47c` rút ngữ cảnh menu thành các mã tham chiếu với một catalog nhãn. Các lựa chọn tham chiếu cùng registry và hậu kiểm chưa thay đổi. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md)

`DOC-04` vẫn bị chặn trước khi chạy. Kiểm độc quyền thực tế cho thấy cả ba cache VSIX còn khóa khi VS Code chạy, không chuyển tệp. Tập native giữ 0 chạy, 1 BLOCKED và 149 NOT_RUN. Tập acceptance vẫn 60 NOT_RUN. [Preflight dung lượng](D:/MilanTools/artifacts/critical-recovery/9256363-storage-preflight.json) · [Điểm native](D:/MilanTools/artifacts/critical-recovery/44aa47c-native-acceptance/score.json)

Lượt model #7 cùng SHA giữ 2/2 bộ chọn tham chiếu và 0/2 mỗi Qwen trên hai ca mới. 4B vượt hạn ở quyết định đầu cho cả hai, cả hai ca cũ vẫn đạt. Windows CI #286 qua 93 frontend, 202 Rust thư viện, 8 tích hợp và 4 fixture Windows chạy riêng. Windows #45 qua cài mới, nâng cấp fixture và gỡ hai định dạng, giữ app data mẫu. EXE, MSI, NSIS chưa ký đã kiểm kích thước và SHA-256. Shortcut Notepad đã cập nhật đúng EXE, giữ bản shortcut cũ trên D. [CI #286](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52924139948) · [Windows #45](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52924172867) · [Model #7](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52924139932)

Android static cùng SHA qua Rust check và build ARM64. APK ký thử v2/v3, căn 16 KiB, đã kiểm SHA-256 trên D. Emulator mới chưa chạy, thiết bị vật lý vẫn hoãn. Kiểm cục bộ nhẹ qua formatter, validate dataset, đối chiếu digest catalog 150 và npm audit production 0 advisory. [Manifest Android](D:/MilanTools/artifacts/critical-recovery/44aa47c-android-static/package/android-package.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-44aa47c.json)

## Auto điều phối soạn nháp Notepad · 2026-12-31

`8e2d0b3` nối nhãn đã đọc lại từ cửa sổ được chọn qua Task Registry tới một tài liệu Notepad trống mới. UIA và Win32 đối chiếu hiệu ứng. `86fb65a` thêm luồng xuất đúng dòng đã xác minh sang TXT với quyền riêng và bộ kiểm desktop chỉ chuẩn bị dữ liệu, quan sát quyết định và chấm hậu điều kiện. `403b94e` xác định một Edit trực tiếp qua HWND và gắn lại UIA, giúp các nhánh menu lồng không làm hết giới hạn tìm editor. Các tệp chính gồm `desktop_goal.rs`, `notepad_trial.rs`, `desktop_uia.rs`, `tasks.rs`, `report_file.rs`, giao diện Trợ lý và `Test-MilanAILab.mjs`.

Preflight Windows Server 2022 #41 lấy bằng chứng lỗi khởi tạo token trước khi bước Tauri chạy. Host đo khoảng 619 MiB trống trên C tại preflight của `403b94e`. `DOC-04` vào bảng với trạng thái BLOCKED, 149 ca khác NOT_RUN. Kiểm cục bộ qua `cargo fmt`, cú pháp Node và PowerShell, xác thực bộ AI Lab và `git diff --check`. Bước nghiệm thu kế tiếp là phiên Windows thường đã đăng nhập, C và D đều đạt 5 GiB, model local và profile editor hợp lệ. [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Chấm native](D:/MilanTools/artifacts/critical-recovery/403b94e-native-acceptance/score.json)

CI #283 Windows qua lint, typecheck, build, Rust fmt và clippy, 93 frontend, 202 Rust thư viện, 8 tích hợp và 4 Windows fixture chạy riêng. Lượt kiểm nhẹ tại host xác minh lại guard và dừng hai tiến trình con thử. Audit production có 0 advisory trên package lock của bản mới. Windows #42 qua cài mới, nâng cấp fixture và gỡ MSI/NSIS. EXE, MSI và NSIS chưa ký, đã đối chiếu SHA-256 tại D. Shortcut editor mới ghim `403b94e`, lấy trạng thái DriveGuard trước khi khởi chạy. [CI #283](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52821086687) · [Windows #42](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52821124905) · [Log vòng đời](D:/MilanTools/artifacts/critical-recovery/windows42-editor-lifecycle.log) · [Guard](D:/MilanTools/artifacts/critical-recovery/403b94e-drive-guard.json)

Android static qua Rust check và build APK ARM64 cùng SHA. APK `0.2.0` ký thử v2/v3, căn 16 KiB, đã đối chiếu SHA-256 trên D. Emulator gần nhất vẫn ở `20ee3ac` với guest ANR và nghiệm thu Android vật lý đang hoãn. [Manifest APK](D:/MilanTools/artifacts/critical-recovery/403b94e-android-static/package/android-package.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-403b94e.json)

## Lập kế hoạch bằng model cho thao tác có phạm vi · 2026-12-31

`fa5b7f9` dùng chung hợp đồng menu runtime giữa quan sát desktop và fixture Win32 hai mục tiêu. `fdf1c4c` nối nhãn UIA đã đọc lại vào thẻ duyệt Scratchpad của sản phẩm. `dba5181` dùng dữ liệu đã quan sát còn hiệu lực, loại phép đọc trùng và yêu cầu biên nhận lưu trước khi cho hoàn tất. `84904f5` bổ sung policy độc lập ở fixture, ghim nguồn và đích được duyệt, giới hạn chọn phòng khi đích chính mất và chặn tác động thêm sau khi đã lưu.

Lượt model #1 trên `fa5b7f9` đo 0/2 với từng Qwen và 2/2 với bộ chọn tham chiếu. Lượt #2 trên `dba5181` cho Qwen 4B tự phục hồi và đạt `recover-vi`, còn sai đích ở ca bàn giao tiếng Anh. 1.5B vẫn 0/2. Hai lần yêu cầu hoàn tất của 1.5B bị oracle chặn. Fixture ghi những hiệu ứng sai đích đã thấy, giúp xác định phạm vi ghi ban đầu cần chặt hơn. [Bảng đo và nguyên nhân](AUTONOMOUS_AGENT_BENCHMARK.md)

Lượt #3 sau khi ghim scope có 0 lượt ghi sai trong sáu lần chạy. Qwen 4B đạt hậu điều kiện cửa sổ và tệp trên cả hai ca, nhưng dùng dừng thay cho hoàn tất nên giữ 0/2 điểm toàn ca. Qwen 1.5B dừng sớm. `605daee` tách mô tả menu về trả bằng chứng đã xác minh và kết thúc thiếu kết quả, dùng chung giữa Auto và fixture. [Lượt #3](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52798053757)

Lượt #4 `605daee` đạt 2/2 với bộ chọn tham chiếu, 0/2 với Qwen 1.5B và 2/2 với Qwen 4B. Qwen 4B tự chọn phương án khi đích biến mất ở ca VI, ghi và lưu rồi trả kết quả được oracle xác nhận ở cả hai ca. Không ca nào ghi sai cửa sổ hoặc báo hoàn tất sai. Hai ca thuộc fixture phát triển và không tính vào điểm sản phẩm. Cả 150 ca native, gồm 60 ca nghiệm thu, giữ `NOT_RUN`. [Lượt #4](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799308947) · [Biên nhận model](D:/MilanTools/artifacts/critical-recovery/605daee-model-effects.json)

CI #280 ở `605daee` qua lint, typecheck, build frontend, 93 test frontend, Rust fmt/clippy, 202 Rust thư viện, 8 Rust tích hợp và bốn ca Windows chạy riêng. Kiểm tra phụ thuộc frontend ghi 0 lỗ hổng đã biết trong phạm vi quét của CI. Android static cùng SHA qua build APK thử ARM64 và xác minh v2/v3, căn 16 KiB. Guard host còn hiệu lực, chưa có biên nhận Tauri desktop của EXE mới. [CI #280](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799309065) · [Log Windows](D:/MilanTools/artifacts/critical-recovery/ci280-general-effects-windows.log) · [Log Android](D:/MilanTools/artifacts/critical-recovery/ci280-android-static.log) · [Báo cáo mục tiêu](FINAL_GOAL_STATUS.md)

Windows #39 qua cài mới, nâng cấp fixture và gỡ MSI/NSIS cùng SHA. Giữ dữ liệu thử, dùng gói baseline `0.0.1` làm từ cùng payload. Packaged runtime và editor không chạy trong lượt lifecycle. Windows `0.2.0` chưa ký, APK ký thử v2/v3. Bốn artifact tải vào D đã đối chiếu kích thước và SHA-256, shortcut Scratchpad đã ghim EXE mới. Kiểm nhẹ tại host chạy lại DriveGuard trên fixture, dừng được hai tiến trình con, xác minh cache trên D và `npm audit --omit=dev` ghi 0 advisory. [Windows #39](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799354335) · [Log vòng đời](D:/MilanTools/artifacts/critical-recovery/windows39-general-effects.log) · [Kiểm DriveGuard](D:/MilanTools/artifacts/critical-recovery/605daee-drive-guard.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-605daee.json)

## Khôi phục thực thi có phạm vi · 2026-12-30

Từ baseline `5e079d3`, `31df032` thêm grant một lần cho adapter báo cáo, xuất kết quả đọc nhiều tài liệu, kiểm hết hạn và Stop sau khi ghim thư mục. `f0d453d` tách ID bản nháp khỏi ID request, thêm đọc dự phòng UIA cùng scope khi model lỗi và giữ bằng chứng từ cả hai cửa sổ trong ngữ cảnh. `34d3ca0` sửa kiểu TypeScript của bước đọc dự phòng sau khi CI #272 và đóng gói #35 dừng ở `TS2345`. Nhánh có tùy chọn tắt model riêng cho mục tiêu desktop.

Windows CI #271 đã chạy thật ba test Rust mới về grant và tài liệu cùng ca native đa tiến trình. Ca native kiểm đối tượng đóng, chọn lại đích trong phạm vi, tiền điều kiện đổi, Stop và đọc lại bằng Win32 cùng tệp. Đây là fixture với bộ chọn xác định. Trên D, 13 test Kotlin SAF và compile-only `MainActivity` đạt. Kiểm audit npm production báo 0 advisory. Android Manifest, Tauri capabilities và lockfile giữa baseline và mã mới giữ nguyên. [Windows #271](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52614986092) · [Kotlin SAF](D:/MilanTools/artifacts/critical-recovery/saf-jvm-effects-recovery.log) · [Audit](D:/MilanTools/artifacts/critical-recovery/npm-audit-effects-recovery.json)

Host dưới guard 5 GiB, VS Code còn 12 tiến trình. Hiện vật kiểm thử và benchmark được lưu trên D. Android emulator #21 vẫn là lần chạy gần nhất, với guest ANR. Kiểm đối chiếu Play Console xác nhận Android Advanced Control qua Accessibility cần phân biệt phạm vi trợ lý tổng quát và kênh phân phối. Danh mục 150 ca native giữ nguyên SHA và kết quả 150 `NOT_RUN`. [Preflight host](D:/MilanTools/artifacts/critical-recovery/effects-recovery-preflight.json) · [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Blockers](AUTONOMOUS_AGENT_BLOCKERS.md)

`f1e4833` sửa kiểu model tùy chọn của vòng desktop sau lỗi `E0308` ở #273 và Windows #36. `225ad38` thay lời gọi atomic bị Rust stable mới đánh dấu deprecated ở #274 bằng bộ đếm kiểm tràn. CI #275 cùng SHA chạy 93 frontend, 199 Rust thư viện, 8 Rust tích hợp, ba lượt Windows riêng và Android static. Ca đa tiến trình ghi `effectVerifiedByWin32=true`, `newFileVerified=true`, `cancelledBeforeWrite=true` cùng hai cửa sổ quan sát qua đường dự phòng. [CI #275](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52726452666) · [Log Windows](D:/MilanTools/artifacts/critical-recovery/ci275-effects-windows.log)

Windows #37 cùng SHA qua vòng đời MSI/NSIS trong fixture. EXE, MSI, NSIS và APK ARM64 thử `0.2.0` đã được đối chiếu SHA-256 trên D. Shortcut Scratchpad ghim EXE mới với guard 5 GiB. Desktop tài khoản thường và model vẫn chờ tài nguyên, C có lúc còn khoảng 3,2 MiB. Các VSIX giữ nguyên vì Code vẫn đang chạy. [Windows #37](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52739138800) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-225ad38.json)

## Quan sát trạng thái UI và bộ nghiệm thu 150 nhiệm vụ — 2026-12-30

`20ee3ac` bổ sung trạng thái UI Automation cho checkbox, radio, tab và menu trong cửa sổ đã cấp quyền. Planner đọc trạng thái trong cùng vòng quan sát, so sánh lại khi trạng thái thay đổi và trình bày kết quả VI/EN. `desktop_uia.rs` giữ điều kiện owner, elevation và password. `desktop_goal.rs` đưa giá trị đã đọc vào bước lập kế hoạch. Frontend chỉ hiển thị giá trị có dữ liệu. Không thêm quyền OS hay công cụ tác động.

CI #270 kiểm đúng SHA nguồn với lint, typecheck, 93 test frontend, build, Rust fmt/Clippy, 194 test thư viện, 8 test tích hợp và hai ca Windows riêng. Ca UIA chạy trên tiến trình Win32 do kiểm thử sở hữu, đọc lại checkbox trước/sau và đối chiếu Win32. Android static tạo APK thử ARM64 đã đối chiếu SHA-256, v2/v3 và căn 16 KiB. [CI #270](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52585688963) · [APK](D:/MilanTools/artifacts/critical-recovery/20ee3ac-android-static/package/milan-arm64-test-signed.apk)

Emulator #21 Intel API 35 cài APK đúng SHA và đưa `MainActivity` lên foreground. Ảnh cuối hiện Tổng quan, dữ liệu hiện tại và đồ thị RAM dưới hộp thoại `Process system isn't responding`. Guest ghi ANR ở `system` và nhiều dịch vụ, `UiAutomation` hết giờ bốn lần. Lượt báo `failure`, chưa kiểm được báo cáo chẩn đoán hay tương tác Agent. Android vật lý tiếp tục hoãn. [Emulator #21](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52588205727) · [Ảnh cuối](D:/MilanTools/artifacts/critical-recovery/android-emulator-21/evidence/guest-final.png) · [Log](D:/MilanTools/artifacts/critical-recovery/android21-emulator.log)

Windows #34 cùng SHA qua vòng đời MSI/NSIS, dùng fixture bản `0.0.1` với cùng payload để kiểm nâng cấp lên `0.2.0`, giữ dữ liệu mẫu. Ba gói Windows đã kiểm SHA-256, dung lượng và trạng thái `NotSigned` trên D. Shortcut Scratchpad ghim EXE cùng SHA nguồn và vẫn kiểm dung lượng 5 GiB trước khi chạy. Đường dẫn cài đặt trên D chưa tồn tại và chưa có biên nhận từ desktop thật. [Windows #34](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52586720246) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/20ee3ac-windows-hosted/packages/windows-packages.json)

`npm audit --omit=dev --package-lock-only --ignore-scripts` báo 0 advisory. Test Rust bao phủ trường chèn từ model, ticket scope hết hạn, reparse point, đường dẫn thoát scope và kết quả cũ. Lockfile, Tauri capabilities và Android Manifest không đổi ở bản này. [npm audit](D:/MilanTools/artifacts/critical-recovery/npm-audit-20ee3ac.json)

`scripts/Test-SafCore.ps1 -CompileActivity` trên D qua 13 test Kotlin SAF JVM và compile-only `MainActivity`. [Log JVM](D:/MilanTools/artifacts/critical-recovery/saf-jvm-20ee3ac.log)

Đã chuyển 4.000 tệp tài liệu Rust từ thư mục staging cũ đã được duyệt sang D, tổng `14.665.979` byte logic. Phép đọc lại xác minh đủ 4.000 SHA-256 và dung lượng của bản sao. C còn dưới ngưỡng cho runtime. Cả ba VSIX khoảng 1,33 GiB vẫn chờ VS Code thoát hợp lệ. [Biên nhận khôi phục](D:/MilanTools/recovered-c-rustup-docs-2026-12-28-014613/recovery-manifest.json) · [Đối chiếu bản sao](D:/MilanTools/artifacts/critical-recovery/rust-cache-recovery-20ee3ac-check.json)

Danh mục mới có 150 mục, 90 phát triển và 60 nghiệm thu. Bộ chấm kiểm SHA, bằng chứng native, mẫu số và từ chối PASS từ simulation. Tất cả 150 mục đang `NOT_RUN`. Hồi quy định tuyến cũ 6/10 ghi riêng. Người soạn danh mục cũng tham gia phát triển, còn thiếu một lượt chấm độc lập và kết quả 95% trên tập nghiệm thu. Tiếp theo là phiên Windows thường có đủ dung lượng để thu biên nhận chọn scope, Stop và hậu kiểm, trước khi mở rộng hiệu ứng liên ứng dụng. [Kết luận A–J](FINAL_GOAL_STATUS.md) · [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Blockers](AUTONOMOUS_AGENT_BLOCKERS.md)

## Định tuyến Auto cho phép đọc trực tiếp — 2026-12-29

`74d6ee1` và `1a64072` xử lý điểm nghẽn đã quan sát ở benchmark `24d901d`. Yêu cầu đo hoặc kiểm tra với chỉ số CPU, RAM, pin hay dung lượng được nêu rõ có thể dùng danh mục đọc đã định kiểu, kể cả khi chưa khớp câu lệnh cố định. Model có thể chọn bước trong phạm vi. Nếu model thiếu hoặc chỉ trả lời chung, cùng bộ thu đọc trong phạm vi đã xác định. Chuỗi có điều kiện, loại trừ, tác động hoặc đích ngoài phạm vi giữ đường làm rõ và quyền tương ứng. Chuẩn hóa VI phân biệt “dung lượng”, “không gian” và “lưu trữ” với từ ràng buộc sau khi bỏ dấu. Lượt đọc lặp sau một đích mở được giữ nguyên thứ tự để tránh biến chuỗi chưa hỗ trợ thành preview đọc rồi mở. [Phạm vi quyền](AI_ACTION_POLICY.md)

Khởi đầu lượt mới đo C `392.597.504` byte và D `50.130.345.984` byte, có 12 tiến trình Code. Chưa có biên nhận chủ dự án chạy trực tiếp Scratchpad. Guard giữ các tác vụ nặng trên GitHub. Chưa đo lại benchmark thông qua bản Tauri mới hoặc nghiệm thu A–F. Vòng đời Windows và CI kiểm tại cùng SHA nguồn, đóng gói cũ `74d6ee1` được hủy khi có bản sửa phân biệt danh từ và loại trừ.

CI #269 trên `1a640727419699d7b9ad0687adbabd11eee338e1` qua 93 test frontend, 194 test Rust thư viện, 8 test Rust tích hợp và một ca riêng định danh Notepad. Lượt này có bằng chứng test định tuyến VI/EN của câu mới, chặn mixed scopes và giữ thứ tự phép đọc lặp. APK ARM64 ký thử v2/v3, căn chỉnh 16 KiB đã tải xuống và đối chiếu SHA-256 với manifest GitHub ở `D:/MilanTools/artifacts/critical-recovery/1a64072-android-static/package/android-package.json`. [CI #269](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52478642972)

Windows #33 cùng SHA qua cài mới, nâng cấp từ fixture cùng payload và gỡ MSI/NSIS, giữ dữ liệu thử. Packaged runtime và native editor ghi riêng là skipped trong chế độ lifecycle. EXE, MSI, NSIS và APK đã đối chiếu SHA-256 và kích thước trên D. Shortcut Scratchpad đã ghim EXE mới. Số đo checkpoint C `493.359.104` byte, D `48.839.323.648` byte và 12 tiến trình Code. Còn thiếu lần xác nhận Scratchpad, runtime OCR và benchmark đầu cuối. Android #20 vẫn là bằng chứng emulator gần nhất ở SHA cũ, thiết bị vật lý tạm hoãn. Biên nhận `D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-1a64072.json`. [Windows #33](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52478688802)

## Nguyên nhân Windows acceptance và quan sát cửa sổ — 2026-12-28

Log Windows #28 cho thấy MSI/NSIS đã đóng gói và qua vòng đời fixture. PowerShell worker thoát `0xC0000142` trước khi mở Milan. Probe #29 tái hiện trên cả PowerShell và `whoami.exe` với hai chế độ desktop và hai environment block. Parent chạy ở session 2, `WinSta0\Default`, High Integrity. Probe #30 dùng cùng `CreateProcessAsUser`, `whoami.exe` và desktop. Token gốc, bản sao, bỏ privilege đơn lẻ và Medium Integrity đơn lẻ đều trả `0`. Bốn tổ hợp có Administrators SID bị chuyển sang deny-only đều trả `0xC0000142`. Bằng chứng khoanh nguyên nhân ở trường hợp loại quyền Administrator khỏi token của runner, trước ứng dụng và WebView2. DLL hoặc đối tượng truy cập cụ thể chưa được xác định. Desktop host đọc được Windows build 26200 ở session 1. [Windows #28](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301118517) · [Probe #29](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52308087023) · [Probe #30](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52308619199)

Workflow báo vòng đời cài đặt và packaged runtime thành hai job. Chế độ `all` giữ phép thử runtime trên artifact cùng SHA và báo lỗi độc lập nếu probe non-admin không khởi tạo. Xác nhận thực trên host dùng shortcut Scratchpad đã cấp từ trước khi C đạt ngưỡng guard.

C và D nằm trên cùng NVMe GPT Disk 0. D nằm ngay sau C với 0 byte chưa phân bổ nằm giữa. Ba phân vùng Recovery nằm sau D, lần lượt khoảng 1,06 GiB, 22,44 GiB và 1,48 GiB. Provider từ chối `Get-PartitionSupportedSize` với tài khoản hiện tại. Hình học hiện tại không có khoảng trống liền kề bên phải C. D có khoảng 46,7 GiB trống. Ba VSIX khoảng 1,33 GiB vẫn chờ VS Code thoát. Kiểm tra ứng dụng có thể chuyển qua Windows Settings hoặc tùy chọn bộ cài của nhà cung cấp. Cần số đo theo từng ứng dụng hoặc loại file trước khi ước tính thu hồi. Biên nhận `D:/MilanTools/artifacts/critical-recovery/physical-disk-layout.json`. [Microsoft Disk Management](https://learn.microsoft.com/en-ie/windows-server/storage/disk-management/extend-a-basic-volume)

Agent Windows có thêm lựa chọn opt-in cho mỗi scope cửa sổ. Model có thể chọn đọc chữ đang hiển thị bằng Windows Graphics Capture và OCR cục bộ trong cùng vòng quan sát UIA. Nhận dạng chữ có đầu ra riêng. Rust giới hạn kích thước, lọc ký tự điều hướng văn bản, kiểm password qua UIA và chặn bước tiếp theo khi Stop, hết giờ hoặc cửa sổ đổi. Các đường thực thi chuột, bàn phím và phối hợp ứng dụng thật chưa được nghiệm thu trong lượt này. [Biên dữ liệu](../SECURITY.md)

Đối chiếu hai lần benchmark `24d901d` cùng mười mục tiêu độc lập, bật và tắt Qwen 1.5B đều 6/10. Ba yêu cầu về dung lượng, đọc rồi mở Explorer và đăng ký ứng dụng đi vào Chat, không có bước công cụ. Câu Cài đặt vào đường điều hướng và dừng ở `requiresInput` vì thiếu đích đã phân giải. Code hiện chỉ mời model khám phá phép đọc tổng hợp khi có tham chiếu chỉ số và tín hiệu yêu cầu dữ liệu hiện tại. Đăng ký ứng dụng và hiệu ứng native có đường khác. Đây là giới hạn trước execution và verification của bốn ca đang xét. Biên nhận so sánh `D:/MilanTools/artifacts/critical-recovery/benchmark-router-comparison.json`. Chưa đo lại sau khi thêm OCR cửa sổ, chưa có 150 ca đầu cuối hoặc holdout đạt 95%.

Đọc metadata biết Downloads có 12 tệp, `31.848.359` byte logic, và bốn thư mục còn lại trong mẫu đều nằm trong phạm vi đồng bộ nên bỏ qua. Install metadata ghi Copilot khoảng 2.679 MiB, MySQL Workbench 1.111 MiB, VS Code 969 MiB và Foxit 554 MiB trên C. Đây là ước lượng của bộ cài. Phải xác nhận Windows có nút Move hoặc trình cài chính chủ cho đặt thư mục D trước khi tính phần thu hồi. D còn khoảng 46,7 GiB cho việc lưu trữ. VSIX dự kiến 1,33 GiB sau khi Code thoát, còn thiếu khoảng 3,3 GiB so với ngưỡng chạy nặng nếu C còn xấp xỉ 0,4 GiB. [Phương thức lưu dữ liệu trên ổ khác](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/free-up-drive-space-in-windows)

`a1897764a07b66a786c38cd94b295ffcf0d57608` qua CI #267. Có 93 test frontend, 192 test Rust thư viện, 8 test Rust tích hợp và ca riêng định danh Notepad. Test loại văn bản OCR khi mất cửa sổ đã chạy qua. Windows #31 qua cài mới, nâng cấp và gỡ MSI/NSIS, giữ app data thử. Bản cũ dùng cùng payload với số phiên bản fixture. Job packaged runtime và native editor được ghi riêng là skipped. Cả EXE, MSI, NSIS và APK ARM64 ký thử cùng commit đã tải về D và đối chiếu kích thước, SHA-256. Android static qua, không chạy lại emulator #20 vì thay đổi native chỉ thuộc Windows. Ảnh Android #20 vẫn chỉ là evidence một phần có ANR hệ thống. Biên nhận `D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-a189776.json`. [CI #267](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52309819590) · [Windows #31](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52309819570)

Shortcut Scratchpad ghim lại đúng EXE `a189776`. Lúc 21:09 C còn `425.693.184` byte và D còn `50.113.720.320` byte. Vẫn có 12 tiến trình Code, thiếu biên nhận do người dùng khởi động. A–F và T1–T15 ở nghiệm thu đầu cuối còn mở theo ma trận. Host cần ít nhất 5 GiB trống trên C để chạy nghiệm thu thực tế. [Ma trận](COMPLETION_MATRIX.md)

C có một số đo ngắn `82.202.624` byte rồi lên `425.238.528` byte lúc 21:10. Windows Update có hoạt động trong khoảng kiểm kê. Chưa có trace theo tiến trình hoặc chênh lệch cùng thời điểm đủ để quy nguồn của lần giảm ngắn. Biên nhận quan sát `D:/MilanTools/artifacts/critical-recovery/storage-drop-2110.json`.

## Phục hồi dung lượng và chặn tải nặng trên host — 2026-12-28

Lượt hiện tại bắt đầu với C `468.312.064` byte và D `44.987.187.200` byte trống. Đã chuyển 324 tệp cache trình duyệt tái tạo sang D, tổng `107.767.794` byte với SHA-256 và journal. Ổ C trong ca chuyển tăng từ `468.938.752` lên `579.526.656` byte. 15 mục trả lỗi chia sẻ, gồm ba VSIX `1.430.045.034` byte. Bản kiểm sau xác nhận Code còn chạy. [Biên nhận cục bộ](D:/MilanTools/recovered-c-2026-12-28-125827/recovery-manifest.json)

So với lượt Edge cũ, System log ghi Windows Update bắt đầu tải lúc 09:29:04 và bước cài định nghĩa Defender KB2267602 thất bại lúc 09:29:07 với `0x80070070`. Sau lúc guard ghi nhận áp lực 09:29:20, Volsnap event 95 ghi Windows xóa shadow copy cũ của C lúc 09:29:22. Đây là bằng chứng có hoạt động hệ thống đồng thời và lỗi hết dung lượng. Chưa có trace ghi theo tiến trình để phân bổ mức tụt xuống `11.964.416` byte. Kiểm kê sau ghi kích thước logic của EdgeUpdate, GoogleUpdater, Windows Update, WebView2, Codex cache và TEMP. Kích thước các mục đó chưa chứng minh phần có thể giải phóng. Biên nhận kiểm kê và event log trong `D:/MilanTools/artifacts/critical-recovery`.

Runner áp dụng ngưỡng 2 GiB cho lint và 5 GiB cho các tác vụ còn lại, với ngân sách D 5–10 GiB. Tiến trình giám sát lấy mẫu mỗi 500 ms, kiểm lại các đường dẫn định kỳ và hủy job riêng khi xuống dưới dự trữ. `Test-MilanDriveGuard.ps1` qua trên Windows, gồm ngưỡng theo loại tác vụ, junction D→C, bằng chứng đường ghi Node trên D và dừng worker cùng hai tiến trình thử. Ca BrowserFixture với C dưới ngưỡng bị chặn trước khi tạo hồ sơ thử hay mở Edge. G2 chưa có biên nhận Scratchpad do người dùng tự khởi động. Các lượt Windows runtime nặng chờ ngưỡng mới.

Agent giữ scope khi một UIA đích biến mất trước lần quan sát đầu tiên, giữ số thứ tự cửa sổ còn lại và trạng thái một phần. Đã thêm hồi quy Rust và tình huống Tauri fixture đóng cửa sổ ngay trước khi gửi mục tiêu. `cargo fmt --check`, cú pháp harness, xác thực tập AI Lab 126 ca và `git diff --check` qua trên host. Kết quả fixture Tauri cho thay đổi này chờ chạy trên môi trường đủ dung lượng. Các gate G0–G9, T1–T15, 150 nhiệm vụ và holdout 95% chưa đạt đầy đủ. [Ma trận](COMPLETION_MATRIX.md)

Kết quả UIA một phần có nút mở chế độ đọc chữ từ ảnh chụp PNG đã lưu. Người dùng tự chọn ảnh trong picker riêng. Bước chuyển giao không chụp màn hình và tách biên nhận OCR với khả năng xác minh cửa sổ live. Harness kiểm picker PNG mở với lựa chọn trống và thẻ xuất báo cáo xác minh không xuất hiện. [Phạm vi dữ liệu](../SECURITY.md)

Android static CI dùng bộ ký thử riêng trong runner, xác minh ABI ARM64, chữ ký v2/v3, căn chỉnh 16 KiB và lưu APK cùng manifest SHA theo commit. Lượt emulator mới kiểm tăng tốc trước khi build, kiểm WebView hoạt động qua hai lần đo và lưu ảnh khi Milan lần đầu vào foreground. Các điều kiện nghiệm thu Overview vẫn cần dữ liệu CPU/RAM qua UI thực. Phép thử này dùng runner tiêu chuẩn và hồ sơ Android cô lập.

Kiểm kê bổ sung xác nhận hai tệp thuộc danh mục plugin từ xa của Codex. Đã chuyển cả hai sang D, đọc lại SHA-256 và xác minh kích thước, tổng `150.778.652` byte. C tăng từ `563.093.504` lên `713.875.456` byte trong đợt này. Biên nhận `D:/MilanTools/recovered-c-codex-catalog-2026-12-28-142654/recovery-manifest.json`. Ba VSIX vẫn chờ VS Code thoát và Windows Cleanup recommendations vẫn cần số liệu do Windows tính. [Nguồn danh mục plugin](https://github.com/openai/codex/blob/main/codex-rs/app-server/tests/suite/v2/plugin_list.rs)

`b0fa1b0` qua CI Windows và Android static. Lượt bộ cài #20 qua cài mới, nâng cấp và gỡ MSI/NSIS trong GitHub-hosted Windows với bản `0.0.1` tạo từ cùng payload. Bước runtime sau đó ghi EXE có cửa sổ, WebView2 `158.0.4370.61` cùng session và không có cờ debug trong tiến trình WebView. Bộ ba tải về D và đối chiếu SHA-256 tại `D:/MilanTools/artifacts/critical-recovery/b0fa1b0-windows-hosted/packages/windows-packages.json`. [CI #256](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52236856263) · [Bộ cài #20](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52237184537)

Microsoft ghi rõ WebView2 bỏ override từ môi trường đối với host chạy elevated. Hàm kiểm mới xác minh integrity cho runtime. Nếu runner có token admin, dùng task tương tác `Limited` có tên riêng trong GitHub-hosted VM, ghi kết quả rồi hủy đăng ký. Worker kiểm integrity và hash EXE trước khi chạy. Kiểm cú pháp, từ chối launcher nghiệm thu ngoài CI và từ chối fixture thiếu executable qua trên host. [WebView2 security](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security) · [Task principal](https://learn.microsoft.com/en-us/powershell/module/scheduledtasks/new-scheduledtaskprincipal)

Windows #22 xác nhận runner admin và tác vụ `Limited` vẫn chạy integrity `12288`, nên worker chặn trước khi khởi chạy Milan. Thay tác vụ đó bằng token hạn chế của cùng tài khoản trên desktop fixture. Worker yêu cầu integrity dưới High và nhóm Administrators không hoạt động trước khi mở EXE. Đã kiểm biên dịch helper C# và cú pháp PowerShell trên host. [Windows #22](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52249085461) · [CreateRestrictedToken](https://learn.microsoft.com/en-us/windows/win32/api/securitybaseapi/nf-securitybaseapi-createrestrictedtoken)

Windows #24 tạo EXE/MSI/NSIS và qua vòng đời cả hai bộ cài, giữ thư mục dữ liệu fixture. Đã tải và đối chiếu ba SHA trên D tại `D:/MilanTools/artifacts/critical-recovery/d23b199-windows-hosted/packages/windows-packages.json`. Launcher đã tạo tiến trình Windows với token hạn chế nhưng chưa thu được biên nhận worker. Lượt tiếp theo ghi exit code native và đặt mã worker, executable, tập kiểm thử trong thư mục fixture cấp quyền cho đúng tài khoản runner. Cú pháp PowerShell, biên dịch helper và tạo ACL fixture qua kiểm tra cục bộ. [Windows #24](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52251370286)

Windows #25 qua vòng đời MSI/NSIS và log được exit `0xC0000142` ở worker PowerShell chạy với token hạn chế, trước biên nhận khởi chạy Milan. Windows định nghĩa mã này là lỗi khởi tạo DLL. Log chưa xác định DLL cụ thể. Ba artifact cùng SHA `17de990` đã tải và đối chiếu tại `D:/MilanTools/artifacts/critical-recovery/17de990-windows-hosted/packages/windows-packages.json`. [Windows #25](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52253148492) · [Mã NTSTATUS](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-erref/596a1078-e883-4972-9bbc-49e60bebca55)

Vòng quan sát dành 4 giây trong deadline 48 giây để kiểm lại bằng chứng. Hết thời gian chọn bước sẽ trả những nhãn còn xác minh được với trạng thái một phần. Nếu quá deadline toàn lượt hoặc người dùng bấm Stop, giới hạn cũ vẫn được thực thi. Đã chạy `cargo fmt --check` trên host. Regression test kiểm hết thời gian planner khi vẫn còn ngân sách hậu kiểm và xác nhận Stop có hiệu lực ở cả hai giai đoạn.

Android emulator Linux #13 trên `3264788` dừng đúng ở preflight vì tài khoản runner không mở được `/dev/kvm`. Lượt macOS Intel API 35 dùng cấu hình thử khác đã được gửi. Android vật lý giữ trạng thái tạm hoãn. [Emulator Linux #13](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52247582402) · [Emulator macOS Intel #14](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52247621756)

CI `3264788` qua frontend, Windows Rust và Android static gồm ký thử, kiểm ABI và căn chỉnh APK. `npm audit --omit=dev` trả 0 cho các mức lỗ hổng. [CI #257](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52247582462)

CI `03a53e7` cũng qua Windows và Android static. APK ARM64 ký thử và manifest đã được tải lại, đối chiếu SHA-256 trên D ở `D:/MilanTools/artifacts/critical-recovery/03a53e7-android-static/package/android-package.json`. [CI #258](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52249085468)

Workflow emulator dùng APK ký thử từ static CI của chính SHA đang nghiệm thu. Runner kiểm lại hash, ABI, chữ ký và alignment trước khi cài. Cấu hình này bỏ lượt biên dịch lặp trên macOS, nơi #14 đang dành phần lớn thời gian cho build. Kiểm cú pháp Bash qua trên host. [Tải artifact từ một run cụ thể](https://cli.github.com/manual/gh_run_download)

macOS Intel API 35 ở #14 có tăng tốc CPU nhưng hết 900 giây mà chưa ghi `sys.boot_completed`, nên chưa cài APK. Lượt tiếp theo để API 34 trên macOS Intel tiêu chuẩn làm mặc định, dựa trên biên nhận cũ đã boot và cài ARM64 qua native bridge trên cấu hình đó. Harness giữ trạng thái boot, ảnh lúc ứng dụng có foreground và các điều kiện xác minh CPU/RAM trên Overview. [Emulator #14](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52247621756)

macOS Intel API 35 #16 lấy APK của `6e44280` từ CI #261, kiểm rồi cài thành công qua native bridge và đưa MainActivity lên foreground theo `dumpsys`. Ảnh đầu hiển thị `System UI isn't responding`, ảnh cuối hiển thị `Process system isn't responding`. Event log cũng ghi nhiều tiến trình hệ thống của guest không phản hồi. Chưa quan sát được giao diện Overview có CPU/RAM. Ảnh và log ở `D:/MilanTools/artifacts/critical-recovery/android-emulator-16/evidence`. [Emulator #16](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52251745935)

CI `f8b7d9d` qua 90 kiểm thử frontend, 191 Rust thư viện, 8 Rust tích hợp, phép kiểm riêng định danh Notepad và Android static. Test deadline mới đã chạy thành công. Bốn artifact cùng SHA được tải về D và đối chiếu SHA-256. Windows #26 qua cài mới, nâng cấp và gỡ cả MSI/NSIS trong fixture, giữ dữ liệu fixture, rồi worker runtime lại thoát `0xC0000142`. Các manifest nằm trong `D:/MilanTools/artifacts/critical-recovery/f8b7d9d-windows-hosted/packages` và `D:/MilanTools/artifacts/critical-recovery/f8b7d9d-android-static/package`. [CI #263](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52255233946) · [Windows #26](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52255274243)

Tổng lượt hiện tại chuyển 7.622 tệp, `503.093.931` byte, sang D. Bao gồm 970 tệp cache Chrome/Edge, hai tệp danh mục plugin Codex và 6.650 tệp tài liệu staging Rustup có bản trùng trong toolchain D. Đọc lại độc lập cả 7.622 bản lưu đều khớp kích thước và SHA-256. Lúc 19:48, C còn `468.324.352` byte, D còn `50.198.708.224` byte. Dung lượng trống biến động do các hoạt động khác của máy. Lần kiểm khóa gần nhất còn 15 mục, gồm ba VSIX `1.430.045.034` byte. Lần kiểm lúc 19:48 vẫn có 12 tiến trình Code. Biên nhận tổng hợp ở `D:/MilanTools/artifacts/critical-recovery/current-recovery-summary.json`.

API 34 #17 cài đúng APK `177dbb7` và mở MainActivity. Log của tiến trình Milan ghi `SIGABRT` sau `NoSuchMethodError` cho `getMilanApplicationReport()` trên `android.app.Application`. Mã cũ lấy NDK application context làm Activity, sau đó đường đọc tổng hợp trả lỗi mà để JNI exception còn pending. Hai ảnh của lượt chạy cũng có hộp thoại `Process system isn't responding`. [Emulator #17](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52253841375)

Bridge Android lấy Activity của WebView qua Wry, kiểm loại đối tượng, thu hồi lời gọi còn chờ khi vượt thời hạn, và xử lý JNI exception trước khi trả về. Đọc danh sách ứng dụng và quét SAF chạy trên worker giữ tham chiếu Activity cho đúng lượt. IPC polling và cancel chạy ngoài luồng giao diện. Bài thử Overview yêu cầu thêm bằng chứng báo cáo chẩn đoán, là luồng từng gọi `getMilanApplicationReport()` và gây abort. `cargo fmt --check`, metadata `--offline --locked`, cú pháp Bash và `git diff --check` qua trên D. [API WebView của Tauri](https://github.com/tauri-apps/tauri/blob/dev/crates/tauri/src/webview/mod.rs)

CI #264 qua source `10f9d3e`, gồm Android ARM64 static đã ký thử. Windows #27 tạo ba gói, qua cài mới, nâng cấp và gỡ MSI/NSIS. Runtime Windows lại dừng ở worker `0xC0000142`, chưa mở Milan. Emulator #18 cài đúng APK `10f9d3e`, quan sát splash Milan rồi màn hình trống. Log lưu của lượt này chưa lặp lỗi JNI `NoSuchMethodError` cũ. Lượt này vẫn thiếu Overview và báo cáo chẩn đoán. Kiểm tiếp bằng cấu hình màn hình 720 × 1.560, ghi kích thước thực và giữ log PID Milan để phân tích startup khi cần. [CI #264](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52258628345) · [Windows #27](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52258674946) · [Emulator #18](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52258628201)

Lúc 15:47, C xuống `63.598.592` byte. Kiểm kê ghi Windows Update Download tăng `444.966.616` byte. Event Log ghi Windows Update bắt đầu tải lúc 15:44:19, sau đó lần cài Defender KB2267602 `1.469.1.0` thất bại lúc 15:45:33 với `0x8024200B`. Biên nhận giảm dung lượng và event log nằm tại `D:/MilanTools/artifacts/critical-recovery`. Đã chuyển thêm cache trình duyệt và 650 tài liệu Rustup từ đúng thư mục staging cũ. Mỗi tài liệu đều có bản trùng SHA-256 trong toolchain đang dùng trên D và có thêm bản lưu hồi phục. [Quy trình thư mục tạm của Rustup](https://rust-lang.github.io/rustup/dev-guide/tracing.html)

Shortcut thử Scratchpad trên D trỏ đến EXE `10f9d3e` đã đối chiếu hash. Launcher kiểm trước ngưỡng trống tối thiểu 5 GiB trên C và D, kèm kiểm tra dự trữ của runner. Chưa có biên nhận do chủ dự án khởi động. Trên host, ưu tiên thoát VS Code sau khi lưu công việc rồi kiểm lại ba VSIX. Dùng Windows Settings → System → Storage → Cleanup recommendations để đọc số Windows ước tính cho Windows Update Cleanup. Giữ nguyên Downloads, Recycle Bin và dữ liệu khôi phục.

CI #265 qua frontend lint, typecheck, build, 90 test frontend, rustfmt, Clippy, 191 test thư viện Rust, 8 test tích hợp và một ca định danh Notepad chạy riêng. Mặc định 10 test thư viện và một test tích hợp được bỏ qua. Android static qua và tạo APK `arm64-v8a` ký thử v2/v3, căn chỉnh 16 KiB. SHA-256 tải về D khớp manifest `d3a9ddaa5d760b6e5e3cee1c0f95cb608a756042` ở `D:/MilanTools/artifacts/critical-recovery/d3a9dda-android-static/package/android-package.json`. Thay đổi từ `10f9d3e` chỉ gồm harness emulator và tài liệu. Gói Windows kiểm vòng đời đến từ `10f9d3e`. [CI #265](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52296427795)

Emulator #19 cài gói chính xác của CI #265 qua ARM64 native bridge. Đã xem ảnh 720 × 1.560, 320 dpi. Ảnh đầu có `System UI isn't responding`. Ảnh cuối hiện Overview có dữ liệu hiện tại, RAM 42,1%, pin 100% và thẻ `/vendor` báo đầy, với hộp thoại `Process system isn't responding` che giao diện. Log PID Milan có SELinux từ chối `/proc/stat` và `/proc/diskstats`. Không thấy `NoSuchMethodError` cũ trong log giữ lại. Chưa xác minh UI của báo cáo chẩn đoán. Bằng chứng ở `D:/MilanTools/artifacts/critical-recovery/android-emulator-19/evidence`. [Emulator #19](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52296427753)

Collector Android bỏ các lần poll toàn hệ thống bị từ chối cho CPU và disk I/O. CPU hiện giới hạn của nền tảng. Dung lượng chỉ đọc filesystem của thư mục dữ liệu Android qua `StatFs`, kiểm tổng và số byte khả dụng, không lộ đường dẫn riêng hoặc coi các mount hệ thống là ổ của người dùng. Kiểm emulator xác minh riêng CPU không khả dụng, RAM và bộ nhớ trong có số, và vẫn yêu cầu báo cáo chẩn đoán. Đã thêm hồi quy VI/EN cho thẻ bộ nhớ và đối chứng Windows. Cú pháp Bash, rustfmt và `git diff --check` qua trên D. [Android StatFs](https://developer.android.com/reference/android/os/StatFs)

`4345ea371b83270570302fe3f64eb5ad5ac1c300` qua CI #266 gồm 93 test frontend, 191 test Rust thư viện, 8 test Rust tích hợp, định danh Notepad, lint, typecheck, build, rustfmt, Clippy và Android static. APK ký thử ARM64 xác minh SHA-256, v2/v3 và căn chỉnh 16 KiB. Bộ cài #28 cùng source qua cài mới, nâng cấp và gỡ MSI/NSIS trong fixture dùng cùng payload với số phiên bản cũ, giữ app data thử. Worker runtime thoát `0xC0000142` trước lúc mở Milan. Cả bốn artifact đã đối chiếu hash trên D. Shortcut Scratchpad đã ghim EXE mới, chưa có biên nhận chạy trực tiếp. [CI #266](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301052719) · [Windows #28](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301118517)

Chuyển thêm 372 mục shader cache rời của Chromium, `7.779.166` byte, từ các thư mục có nguồn gốc đã đối chiếu. Giữ index, các tệp block cache và hồ sơ trình duyệt. Tổng kiểm lại 7.994 tệp, `510.873.097` byte, đều khớp hash và kích thước. C lúc 20:16 còn `461.295.616` byte, D còn `50.176.159.744` byte. Vẫn thấy 12 tiến trình Code và chưa giải phóng ba VSIX. [Nguồn các cache shader Chromium](https://chromium.googlesource.com/chromium/src/gpu/+/a87b5b88ab025e6773ed4861574045d866319e78)

Emulator #20 cài đúng APK `4345ea3`, ghi MainActivity ở foreground. Đã xem ảnh đầu và cuối. Ảnh cuối có timestamp mới, nhãn Bộ nhớ trong và đồ thị RAM. Hộp thoại `Process system isn't responding` che phép đọc từng thẻ và báo cáo chẩn đoán. Log guest ghi ANR của Google Play services và dịch vụ Android. Log PID Milan giữ lại có 43 dòng từ chối `/proc/stat`; không thấy `/proc/diskstats`, `NoSuchMethodError` hay `SIGABRT`. Sysinfo 0.37.2 vẫn thử `/proc/stat` để đọc thời điểm boot khi khởi tạo `System` cho RAM và có đường dự phòng bằng đồng hồ `CLOCK_BOOTTIME`. Chưa có dấu vết quy việc guest mất phản hồi cho lời gọi này. Hai ảnh và log nằm tại `D:/MilanTools/artifacts/critical-recovery/android-emulator-20/evidence`. Android physical tiếp tục tạm hoãn. [Emulator #20](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301052923)

Kiểm `npm audit --omit=dev` trên lockfile `4345ea3` báo 0 lỗ hổng. Diff quyền Tauri và Android Manifest không đổi. C vẫn dưới 2 GiB và G2 chưa có biên nhận ở shortcut mới. Các lượt test với host, model nặng và trình duyệt chờ dung lượng dự trữ. Bộ rộng gần nhất đạt 6/10, 126 ca AI Lab là dữ liệu tổng hợp, còn thiếu benchmark 150 nhiệm vụ thật và holdout độc lập 95%. Biên nhận theo SHA được tổng hợp trong `D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-4345ea3.json`.

## Drive C Protection Guard và phục hồi scope UIA — 2026-12-28

Đầu lượt đo được C `105.308.160 / 159.894.204.416` byte trống và D `48.556.580.864 / 325.057.507.328` byte trống. Biên nhận 27/12 ghi C còn `2.193.313.792` byte. Trong cửa sổ ghi gần đây, kiểm tra thấy khoảng 1,99 GB tệp dưới EdgeUpdate, 545 MB dưới GoogleUpdater, 231 MB dưới Windows Update Download và dữ liệu cache trình duyệt tạo lại. Đây là thời điểm ghi và kích thước logic của tệp quan sát được. Số liệu chưa phân bổ được toàn bộ chênh lệch free space cho từng tiến trình. Các cây hệ thống và dữ liệu người dùng được giữ. Báo cáo cục bộ `D:/MilanTools/milan-drive-audit-2026-12-28.json` và `D:/MilanTools/milan-c-recent-install-2026-12-28.json`.

Đã chuyển 74 mục cache ứng dụng, tổng `72.316.534` byte, sau khi đọc lại và so SHA-256 tại đích. Lượt đó đo C từ `162.725.888` lên `234.213.376` byte. Cả 15 mục từng bị bỏ qua đã được kiểm lại và trả lỗi chia sẻ 32. Ba gói VS Code chiếm khoảng 1,33 GiB. Nhật ký đích tại `D:/MilanTools/recovered-c-2026-12-28-034249/recovery-manifest.json`. Dung lượng giữ lại/khôi phục nằm trên D. Trình cập nhật và Windows Installer Cache vẫn trong phạm vi hệ thống.

`0e0a55b` đưa cấu hình môi trường về checkout và nối launcher, bootstrap dưới D cùng runner ghi biên nhận. Test kiểm chặn TEMP, npm, Cargo, Android, model và WebView trên C, chặn junction và hai ca dung lượng thấp. Đã đọc lại cache/prefix thực từ npm, target từ Cargo và tệp do Node child ghi nằm trong `D:/MilanTools/temp`. Frontend test và lint qua runner với exit code 0. Biên nhận từng tác vụ dưới `D:/MilanTools/artifacts/drive-guard`. [Chính sách và lệnh chạy](DRIVE_D_DEVELOPMENT.md)

`aa81ace` thay đổi vòng quan sát desktop. Khi một đích UIA đã cấp quyền biến mất, vòng lặp thu hồi bằng chứng của riêng đích đó và giữ menu cho các cửa sổ thuộc scope còn khả dụng. UI hiển thị cửa sổ mất quan sát. Tệp báo cáo xác minh cần scope đầy đủ. Đang kiểm luồng Tauri và model thật với tình huống mất một trong hai cửa sổ thử. Lượt trực tiếp G2 vẫn cần chủ dự án gửi và duyệt ghi chú thử trên desktop. [CI #253 của baseline `14155ab` đã qua](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52122660994)

Trong lượt WindowsDebug đầu, npm nhận cờ theo dạng option của nó. Tauri thực tế chạy `build` mặc định, sinh release và tải WiX/NSIS vào `%LOCALAPPDATA%\tauri`. Guard ghi C rơi từ `232.783.872` xuống tối thiểu `51.286.016` byte, rồi phát mã 73 dù child đóng gói trả 0. Biên nhận `D:/MilanTools/artifacts/drive-guard/20261228-034938-WindowsDebug-23480/receipt.json`. Đã chuyển lại 661 tệp cache đã đối chiếu hash, tổng `129.088.202` byte. C tăng từ `50.634.752` lên `179.179.520` byte. Manifest tại `D:/MilanTools/recovered-c-tauri-2026-12-28-091946/recovery-manifest.json`. Cấu hình Tauri đã bật cache công cụ trong Cargo target và runner gọi trực tiếp CLI. [Tham chiếu Tauri](https://v2.tauri.app/reference/config/#uselocaltoolsdir)

EXE, MSI và NSIS release sinh trong lượt trên có nguồn `aa81ace`, được lưu riêng với SHA-256 tại `D:/MilanTools/artifacts/milan-drive-guard-recovery/aa81ace/release/windows-packages.json`. CI #254 Windows và Android static đã qua SHA `32b9badf37a97a3968865b0c448e631e51a0fb79`. Lượt Auto trên EXE `aa81ace` đo 3.359 MiB RAM khả dụng và 8.710 MiB commit. Ngưỡng 4B là 3.400 MiB. Qwen 1.5B chọn dừng sau 8,4 giây, báo đúng mất cửa sổ số 2 và không xuất báo cáo, nhưng chưa thu được bằng chứng cửa sổ còn lại. Thay đổi kế tiếp cấp đúng một lượt chọn lại trong menu chỉ đọc khi model tự dừng mà chưa có bằng chứng, và hậu kiểm các nhãn trong kết quả một phần. [CI #254](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52188283418)

`2efaa32` build debug qua CLI Tauri trực tiếp. C đo `187.424.768` byte trước và `188.616.704` byte sau. Kiểm lại sau build thấy thư mục cache WiX và NSIS trên C có 0 tệp. EXE `2efaa32` chạy Tauri trên Windows build 26200 với Qwen 1.5B. Khi cửa sổ tổng hợp số 2 đóng, model chọn dừng trước khi thu được bằng chứng, runtime chọn lại một lượt trong scope, lấy và hậu kiểm hai nhãn từ cửa sổ số 1 sau 10,175 giây. Kết quả ghi một phần, có chỉ số cửa sổ mất và không có quyền xuất báo cáo xác minh. Biên nhận dưới `D:/MilanTools/artifacts/milan-drive-guard-recovery/2efaa32`. CI Windows và Android static đã qua đúng SHA `2efaa32ca6cb5a4271e0bed00d6e9beed47fac94`. [CI #255](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52209445224)

Fixture Edge ký bởi Microsoft đọc lại hai nguồn loopback, xác minh query, từ chối link ngoài phạm vi, grant hết hạn và PID sai. Guard ghi đáy C 11.964.416 byte, sau lượt trở về 189.837.312 byte, và cắt chuỗi sau khi child trả 0. Bản đo sau lượt ghi Windows Temp tăng 19.903.230 byte và Windows Update Download tăng 8.219.048 byte. Cần thêm bằng chứng để quy phần tụt tạm thời cho một tiến trình. Kiểm lại Rust và Clippy sau khi dung lượng trở về ngưỡng. Kết quả 90 frontend, 188 Rust thư viện và 8 tích hợp, fmt, Clippy và npm audit 0 lỗ hổng production. Fixture UIA kiểm nhập ký tự trong tiến trình thử, chọn mục và đọc lại, qua trong 423 ms. OCR qua runtime Windows trên EXE `14155ab`.

Android ARM64 trên host đã build `2efaa32` dưới guard với C từ `155.062.272` tới `155.734.016` byte. APK `milan-arm64-test-signed.apk` SHA-256 `3F478EAC75F6E15881499429F287DB98E7036A66BA39B99523410A4514F8E57D`, ký thử v2/v3 và alignment 16 KiB. ADB đã kiểm thấy 0 thiết bị. MSI và NSIS debug từ EXE đã kiểm hash của `2efaa32` cũng đóng gói qua Tauri trực tiếp. Cache tool nằm ở `D:/MilanTools/cargo-target/.tauri`. Hai nhóm cache mặc định trên C có 0 tệp trước và sau. Manifest Windows và Android dưới `D:/MilanTools/artifacts/milan-drive-guard-recovery/2efaa32`.

Lượt Scratchpad Windows `2efaa32` xác nhận composer khả dụng cùng session 1, integrity Medium và input desktop `Default`. Hết thời gian ở trạng thái chờ gửi. Chưa có biên nhận áp dụng hay đối chứng Win32 của lượt này. Chủ dự án xác nhận có thể thao tác. Lối tắt `D:/MilanTools/Milan - Verify Scratchpad.lnk` cho phép bắt đầu test từ desktop người dùng. Bước tiếp theo là mở lối tắt, gửi mục tiêu có sẵn, đọc đúng nội dung thẻ, rồi xác nhận một lần và chờ hậu kiểm. Giữ riêng lượt nhập liệu thật và các fixture UIA.

Đợt cache trình duyệt tái sinh đã chuyển thêm 322 tệp (`79.396.605` byte). Ba đợt trong ngày chuyển tổng 1.057 tệp (`280.801.341` byte), có hash và journal trước khi bỏ bản gốc. Tổng hợp ở `D:/MilanTools/milan-c-recovery-2026-12-28.json`. Chủ dự án dự định thoát VS Code sau khi lưu. Lần kiểm cuối vẫn thấy 11 tiến trình Code. Khi đã thoát, chỉ kiểm lại và phục hồi ba mục VSIX đã ghi trong biên nhận qua script D. Các cổng G0–G9 và T1–T15 còn mở theo ma trận. Bộ rộng gần nhất 6/10. Bộ 150 nhiệm vụ và holdout 95% còn thiếu. [Ma trận](COMPLETION_MATRIX.md)

## Ổ C và runtime Milan trên D — 2026-12-27

Máy phát triển báo 0 byte trống trên C. Sau khi chuyển 1.071 tệp cache VSIX, cache trình duyệt, gói tải xuống CRX và JAR cache Firebase sang D, ổ C còn 2.193.313.792 byte. Tổng dung lượng tệp đã chuyển là 2.395.467.296 byte, kiểm SHA-256 sau khi chuyển. 15 tệp bị bỏ qua. Giữ lịch sử chat, tài liệu, đăng nhập, phần mở rộng đã cài và thư mục dự án. Manifest khôi phục ở `D:/MilanTools/milan-c-recovery-2026-12-27.json`. Một cửa sổ Chrome báo đang phản hồi và phép thử HTTPS riêng trả 200.

`Start-Milan.ps1` xác minh checkout, EXE, profile, WebView và temp trên D trước khi chạy. Chế độ Windows tại host bật bằng `D:/MilanTools/milan-data/require-drive-d` hoặc `MILAN_REQUIRE_DRIVE_D=1`. Chế độ này dùng hồ sơ D mặc định cho EXE trực tiếp, chặn đường dẫn C hoặc reparse và đặt UDF, TEMP/TMP trước khi khởi tạo WebView. Tệp cũ ở AppData được giữ riêng. Windows và WebView2 dùng runtime hệ thống hiện có. [Phạm vi lưu trữ](V11_UNIVERSAL_DEVICE_AGENT.md)

EXE debug `14155aba5e8d25c359c59d24f5eb82d4676e12b9` SHA-256 `584F92D0BC2F8EE12445E406122F99275076890E359C01AD2D50FD4B6D502D24` đã chạy Tauri trên Windows build 26200 với fixture D và đọc định danh ứng dụng thực. Biên nhận tại `D:/MilanTools/artifacts/milan-drive-d/14155ab/runtime/ai-lab-runtime.json`. Lối tắt cục bộ `D:/MilanTools/Milan - Drive D.lnk` trỏ đến chính EXE này. Launcher validate, frontend lint, 90 test frontend, Rust fmt, Clippy và 188 test Rust thư viện đã qua. [CI #253 theo SHA](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52122660994)

## G0–G9 · Nghiệm thu thực thi Windows — 2026-12-27

Checkpoint trước vòng sửa là `db585f7`. `0a69494` kiểm foreground trước khi dùng thẻ duyệt native. Yêu cầu từ nền giữ thẻ trong thời hạn gốc. Người dùng có thể bỏ qua thẻ từ nền. `c6265e6` giới hạn tìm control theo role vào nội dung Win32 thuộc cửa sổ đích. Rust phân biệt ô nhập, ô chỉ đọc và InvokePattern, kiểm lại định danh rồi đọc kết quả. Receipt ghi riêng lúc đã gọi thao tác nhưng chưa xác minh hiệu lực.

Probe trên host Windows build 26200 xác nhận harness và EXE cùng session 1, integrity `S-1-16-8192`, desktop đầu vào `Default`. Khi đo, cửa sổ khác giữ foreground và không có menu active. Giá trị `SPI_GETFOREGROUNDLOCKTIMEOUT` là 2.147.483.647 ms. Windows có nhiều điều kiện cấp foreground. Phép thử trên host chuyển sang thao tác trực tiếp của người dùng, với composer chỉ được chuẩn bị trước và hạn duyệt chỉ bắt đầu khi gửi mục tiêu. [Quy tắc foreground](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow)

Host có 16.069 MiB RAM, Intel Core i5-1340P và Intel Iris Xe. Khi bắt đầu đo còn khoảng 5.480 MiB RAM khả dụng và 49,95 GiB trên D. C gần đầy. `llama-server --list-devices` trên gói CPU đang dùng không liệt kê thiết bị tăng tốc. WebView2 `158.0.4370.61` trên host mở được cửa sổ Milan, có WebView cùng session và listener loopback thuộc process con. Chẩn đoán runner bộ cài bổ sung phiên bản runtime và kiểm sự tồn tại của policy tham số. Nguyên nhân runner #19 chưa xác minh. [WebView2 environment options](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl)

Debug `0a69494` SHA-256 `B71F1E35773982F0FF697DB47B1A544B74EF00CA3C20F4A8949B2C6E8B4C5298`. Probe DOM xác nhận chế độ Thiết bị, đúng yêu cầu tổng hợp và nút Gửi khả dụng. Lần `e56e093` hết hạn ở thẻ duyệt. Lần `0a69494` hết cửa sổ tám phút ở trạng thái chờ gửi. Cả hai lần chưa nhận receipt thực thi. Log và EXE riêng nằm dưới `D:/MilanTools/artifacts/milan-g0-g2`.

| Cổng | Trạng thái checkpoint |
| --- | --- |
| G0 | Đã đo host và ấn định hai phép thử riêng cho foreground và WebView2. Chờ cử chỉ trực tiếp trên cửa sổ thử, chưa có root cause runner #19. |
| G1 | Qwen3 4B chạy quan sát hai cửa sổ và nghiên cứu công khai trên host. 1.5B dừng sớm trong đối chứng quan sát. Chưa đo visual grounding hoặc model thay thế ở cùng workload. |
| G2 | Fixture Windows ngoài process qua tìm control theo role, từ chối ô nhập trùng và hậu kiểm UIA/Win32. Còn lượt xác nhận thật trên EXE mới và tương tác ứng dụng ngoài Milan. |
| G3 | Trợ lý Auto có vòng lựa chọn theo scope quan sát. Nghiên cứu dùng chung biên chọn action. Chưa có runtime điều phối và xác minh xuyên toàn bộ công cụ theo một goal. |
| G4 | Có bằng chứng kiểm lại UI khi đổi trạng thái, xuất báo cáo từ hai cửa sổ thử và Stop. Các nhóm ứng dụng chưa biết, input nhiều ứng dụng và fallback UIA sang visual còn mở. |
| G5 | Quản lý thiết bị, tra cứu và xuất tài liệu có bằng chứng theo phạm vi. Hành động liên ứng dụng và các ca còn lại theo [ma trận](COMPLETION_MATRIX.md). |
| G6 | Đã kiểm expiry, foreground, Stop và replay trong test. Cần nghiệm thu luồng thu hồi với hiệu ứng native thật và review độc lập. |
| G7 | Windows Tauri có runtime host. Android hiện có static và các lượt emulator đã cài/mở nhưng chưa xác minh Overview. ADB host không liệt kê thiết bị. Android vật lý tạm hoãn theo chỉ thị chủ dự án. |
| G8 | 6/10 ở bộ rộng đã biết. Chưa đạt toàn bộ T1–T15. Chưa chạy benchmark 150 nhiệm vụ hoặc đo holdout độc lập theo ngưỡng 95%. |
| G9 | Feature branch đã push `c6265e6`. Windows và Android static qua CI cùng SHA. Đã tạo release EXE/MSI/NSIS chưa ký, manifest tại `D:/MilanTools/artifacts/milan-g0-g2/c6265e6/release/windows-packages.json`. Vòng đời cài đặt trên SHA này và checkpoint phát hành còn mở. [CI #252](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52091748072) |

## Kiến trúc Agent theo mục tiêu và phạm vi Windows — 2026-12-27

Checkpoint trước thay đổi là `9ee05c6`. Auto cho phép chọn cửa sổ từ composer và cho model cục bộ yêu cầu quyền quan sát khi gặp mục tiêu chưa được quy tắc xử lý. `goal_runtime` dùng cùng kiểm tra menu, deadline và Stop cho quan sát UIA và tra cứu công khai. Adapter UIA chọn đích theo phiên, loại process elevated và đọc nhãn điều khiển trong cây giới hạn. Bằng chứng được đọc lại trên đúng cửa sổ. Biến động giao diện làm mất hiệu lực quan sát trước. [Đối chiếu công nghệ](UNIVERSAL_AGENT_ARCHITECTURE.md) · [Phạm vi](../SECURITY.md)

EXE debug `cdcedc2` chạy ca WinForms riêng từ mục tiêu tự nhiên qua giao diện Auto. Qwen 4B đối chiếu hai nút với trạng thái khả dụng khác nhau trong 12,2 giây, loại trường mật khẩu giả và dừng lượt sau qua Stop. Cùng bài thử với Qwen 1.5B cho kết quả một phần sau 4,7 giây vì model chọn Stop trước khi đọc nhãn. Harness chuẩn bị cửa sổ, gửi mục tiêu, chọn scope và kiểm kết quả. Nó không chọn bước thay model. Thay đổi tiếp theo đưa quan sát ban đầu vào trước lần chọn công cụ để model có trạng thái thực ngay từ lượt đầu.

Probe Win32 ở session 1 thấy foreground hiện hữu, không ở chế độ menu, lần nhập gần nhất cách 139 giây và `SPI_GETFOREGROUNDLOCKTIMEOUT` là 2.147.483.647 ms. Điều kiện hết hạn khóa không thỏa ở mẫu đo này. UIA chỉ đọc theo cửa sổ đã chọn chạy được mà không thay foreground. WebView2 khởi động trong các lượt host. Cổng CDP trên runner bộ cài #19 cần được chẩn đoán độc lập theo session và môi trường process. [Quy tắc foreground của Windows](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow)

Các cổng tương tác ứng dụng thật chưa có workflow, thao tác đa ứng dụng, pointer, keyboard và fallback hình ảnh còn mở. Tiêu chí T1–T15 và benchmark 150 nhiệm vụ vẫn áp dụng. Android hiện kiểm theo CI static. Emulator và thiết bị vật lý cần runtime riêng.

Checkpoint `24d901d`. Qwen 4B nhận mục tiêu so sánh nút qua Auto, xin scope, đọc và hậu kiểm hai cửa sổ WinForms thuộc hai process thử riêng. Agent chuẩn bị Markdown trong 21,3 giây từ khi gửi mục tiêu đã có scope. Hộp thoại lưu chọn tệp mới, tệp đọc lại đủ bốn nhãn, 225 byte, SHA-256 `7ED4317A20FA0E8D6825B7C6C3204199D5C0E51B9F1955B173128A7A552D259A`. Ca đổi trạng thái mất 17,7 giây, có bước `windowChanged`, bỏ bằng chứng cũ và đọc lại. Stop thành công ở cả hai ca. Biên nhận nằm ở `D:/MilanTools/artifacts/milan-agent-architecture/24d901d`. [CI #250](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52079141398)

Phép thử đầu của luồng hai cửa sổ từng bị từ chối khi nạp lại model đang giữ nhiều RAM. Runtime giải phóng tiến trình model cũ rồi kiểm lại ngưỡng nạp mới. Cùng ngưỡng khởi động và giới hạn commit vẫn áp dụng. Fixture WinForms được biên dịch thành chương trình riêng, đo khoảng 33 MiB mỗi process. Bài đổi trạng thái của Qwen 4B sử dụng tóm tắt số loại control từ quan sát ban đầu trước khi chọn công cụ.

Tập giữ riêng 10 mục tiêu vẫn đạt 6/10 ở cả chế độ tắt và bật Qwen 1.5B trên `24d901d`. Ba yêu cầu về dung lượng, đọc rồi mở ứng dụng, và đăng ký ứng dụng vẫn đi vào Chat. Ca mở Cài đặt còn yêu cầu làm rõ. Benchmark 150 nhiệm vụ và ngưỡng 95% chưa đạt.

Hai lượt tra cứu trên `24d901d` giữ hai nguồn Wikipedia sau lỗi Crossref. Probe WinHTTP độc lập với cùng đích tái hiện `0x80072EE2` ở cấu hình chờ nhận 3 giây và nhận HTTP 200 trong 5,8 giây khi tăng thời gian chờ. EXE release trước đó `c99b960` cũng qua một lượt đối chứng cùng mạng, cho thấy đường truyền có biến động. Crossref được cấp tối đa 6,5 giây chờ header trong ngân sách request 10 giây. Đọc body giữ giới hạn ngắn hơn và công cụ vẫn trả kết quả một phần khi nguồn lỗi.

EXE `e56e093` kiểm lại hai cửa sổ và đọc lại báo cáo 225 byte trong phép thử lấy quan sát mất 19,6 giây. Ca Marie Curie qua ba nguồn trong 67,3 giây, báo cáo 2.187 byte và Stop qua. Cả hai phép thử dùng đúng EXE SHA-256 `F3EDF768BD81D0A178270B0063A4F7DD35933B6E0FF6362DDF7FFCE722865C0E`. Biên nhận ở `D:/MilanTools/artifacts/milan-agent-architecture/e56e093`. [CI #251](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52080217178)

Kiểm tích hợp cục bộ tại `e56e093` qua 90 ca frontend, 186 ca Rust thư viện và 8 ca tích hợp Rust. 11 ca chạy theo điều kiện riêng được bỏ qua mặc định. Clippy, build debug và npm audit 0 cảnh báo đã qua. Giữ kết quả runtime riêng cho các phép thử UIA và web đã quan sát.

## Agent nghiên cứu công khai theo lượt — 2026-12-26

Tra cứu công khai trong Trợ lý có chế độ chọn bước bằng model cục bộ. `assistant/agent/public_research.rs` tạo menu từ kết quả truy vấn và giữ sáu lượt truy cập trong 75 giây. `assistant/research/public_task.rs` đối chiếu page ID và revision của Wikipedia hoặc DOI của Crossref. Giao diện hiển thị tiến trình, lý do chưa hoàn tất và các bản ghi đã xác minh. Người dùng chọn riêng đích xuất Markdown. Profile ghi trạng thái lượt để báo gián đoạn khi mở lại.

Trên EXE debug `9c82793`, Qwen 4B tìm chủ đề Linus Pauling và chọn hai revision Wikipedia qua giao diện Tauri trong 24,3 giây. Hộp thoại native ghi `milan-research.md` trong profile thử. Mở lại tệp 2.129 byte kiểm được chủ đề và hai URL revision. `390a7cc` chạy hai provider, ghi ba bản ghi trong 51,5 giây và đọc lại tệp 2.096 byte. Kiểm chất lượng thấy một bài về năm 1954 có định danh đúng nhưng phần trích thiếu từ khóa chủ đề. Backend bổ sung bước đối chiếu từ khóa trên tiêu đề và nội dung trước khi tính kết quả. [CI #246](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51965503538)

`c99b960` chạy hết luồng Linus Pauling trong 51,3 giây. Qwen 4B chọn hai revision Wikipedia và một DOI Crossref có từ khóa chủ đề trong tiêu đề hoặc dữ liệu bản ghi. Hộp thoại Windows xuất Markdown vào profile cách ly, tệp đọc lại 2.401 byte và đủ ba URL. Ca Marie Curie chạy trong 54,5 giây, bỏ qua một DOI thiếu từ khóa, chọn DOI khác và đọc lại báo cáo 2.187 byte với ba URL. Cả hai ca kiểm nút Stop trên lượt kế tiếp và giữ phase `interrupted`. EXE này mở WebView2 được trên host. Phép thử Scratchpad riêng bị Windows từ chối chuyển foreground trước khi thực thi tác vụ. Kết quả ở `D:/MilanTools/artifacts/milan-autonomous/c99b960`. Cả Windows và Android static trên CI #247 đều qua cùng SHA. [CI #247](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51966839834)

Trên D, Rust qua 184 ca thư viện và 8 ca tích hợp. 11 ca dùng điều kiện chạy riêng được bỏ qua mặc định. Frontend qua 90 ca, npm audit trả 0 cảnh báo, Clippy và Android ARM64 static qua. Bộ AI Lab vẫn có 126 ca đã kiểm định dạng. Host Windows build 26200 dùng desktop `Default` và session 1, có cửa sổ foreground cùng session. Phép thử chuyển foreground thất bại cả khi launcher bật cửa sổ bình thường. Runner bộ cài #19 ở build 26100 chạy EXE `9c82793` cùng harness trong session 2, có cửa sổ chính và tiến trình WebView2 con, nhưng listener kiểm thử không mở. Cùng EXE có SHA-256 `B75771BC686133E8735E993132AB5C145F9FEAC27948B65B76A47566BB662E04` qua ba phép đọc nhận diện trên host. Installer #19 qua cài mới, nâng cấp từ fixture cùng payload, gỡ và giữ app data cho MSI và NSIS. Ổ C từng hết dung lượng trong lúc kiểm tra. [Installer #19](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51965989843)

Tập 10 mục tiêu trước đây giữ riêng vẫn đạt 6/10 trên EXE `c99b960` cả khi tắt model và khi bật Qwen 1.5B. Ba ca về dung lượng, tác vụ đọc rồi mở Explorer và kiểm đăng ký Chrome đi vào Chat. Khi bật model, Chat trả lời nhưng không lập bước công cụ. Ca mở Cài đặt yêu cầu làm rõ. Đây là kết quả định tuyến và lập kế hoạch trên tập nhỏ, trước bước xác minh hiệu ứng ứng dụng.

APK Android ARM64 ký thử ở `D:/MilanTools/artifacts/milan-semantic/c99b960/android/milan-arm64-test-signed.apk` dùng đúng mã `c99b960`. Kiểm chữ ký v2/v3 và alignment 16 KiB của ZIP và bốn ELF LOAD segment đều qua. ADB hiện không liệt kê thiết bị. Android emulator giữ trạng thái chưa nghiệm thu theo các lượt trước và Android vật lý được hoãn. [Kết quả emulator gần nhất](RUNTIME_ACCEPTANCE.md)

Windows release `c99b960` có EXE, MSI và NSIS x64 chưa ký trong `D:/MilanTools/artifacts/milan-semantic/c99b960`. `windows-packages.json` ghi SHA-256 từng gói. EXE release `A09825FF89F2AE3A217CB224FF64F92E79D9E2E8652D9A7BF4FFC15EEAE5D25A` chạy lại ca Linus Pauling trong 42,8 giây, đọc lại báo cáo Markdown có đủ ba URL và dừng được lượt kế tiếp. Biên nhận nằm trong `release-research-runtime/ai-lab-runtime.json`. Checklist vòng đời MSI và NSIS ở runner #19 áp dụng cho source `9c82793` với fixture nâng cấp cùng payload.

Benchmark 150 nhiệm vụ, đánh giá holdout 95%, Browser Agent điều khiển trình duyệt và tác vụ desktop nhiều ứng dụng vẫn chờ nghiệm thu. Ưu tiên chạy chế độ nghiên cứu qua Windows Tauri với Qwen, xác minh tệp xuất và giữ dấu vết của lựa chọn thực tế trước khi mở rộng phạm vi công cụ.

## Snapshot thực thi Windows và lập kế hoạch đọc Auto — 2026-12-26

Windows dùng chung handle ghim cho App Paths, Explorer và pilot Notepad. App Paths bổ sung phiên bản tệp và chữ ký Authenticode cục bộ khi quan sát được. Explorer ràng buộc thẻ xác nhận với đường dẫn chuẩn, định danh thư mục/tệp và SHA-256. Pilot Notepad giữ digest host theo ADR và kiểm lại publisher cũng như process image. Phép thử Windows đọc chữ ký và phiên bản System32 Notepad đã qua mà không dùng digest host. Phép thử này không mở Notepad.

Auto đưa yêu cầu chưa khớp quy tắc vào planner đọc khi người dùng bật model và yêu cầu số liệu hiện tại về CPU, RAM, pin hoặc dung lượng. EXE debug `cdfb247` có ba ca yêu cầu đọc mới đạt bằng Qwen thật và tái hiện một câu hỏi giải thích bị đọc RAM ngoài ý định. Backend bổ sung điều kiện phải yêu cầu số liệu hiện tại và loại câu hỏi giải thích trước khi cung cấp công cụ. Kết quả bước trước có thể dùng để chọn bước sau. Thử nghiệm có kiểm phạm vi, từ chối tool lạ và đổi bước theo receipt.

Kiểm tra trên `D:\MilanTools` đạt 179 Rust test, 90 frontend test, build và npm audit không có cảnh báo. Phép thử Authenticode thật đạt trong 30 ms. Fixture UIA chọn mục, nhập ký tự và đọc lại đạt trong 279 ms. Bộ 126 ca của AI Lab qua kiểm tra định dạng; benchmark tổng quát 150 nhiệm vụ chưa nghiệm thu. Workflow Windows ghi SHA nguồn và hash EXE/MSI/NSIS sau vòng đời cài đặt, rồi thử luồng đăng ký ứng dụng chỉ đọc trên gói. Kết quả workflow cần đối chiếu theo SHA.

## Khôi phục thao tác ghi chú tạm — 2026-12-23

EXE `f792aeb` tái hiện `control_search_limit` trong cửa sổ Scratchpad sau xác nhận và trước quyết định `set_text`. Giới hạn duyệt một cấp không phù hợp sau khi bộ tìm UIA bắt buộc duyệt đủ phần cây để xác định control duy nhất. `a652d1b` cấp ngân sách tối đa bốn cấp và 24 nút trên cửa sổ đã được xác thực của Scratchpad. Điều kiện khớp PID, kiểu control, ID, hậu kiểm và Stop tiếp tục áp dụng.

Windows Tauri debug tại `a652d1b` qua nhập, đọc lại, Invoke và đọc kết quả qua Win32 trong 301 ms. EXE release cùng SHA lặp lại trong 265 ms, xác nhận bỏ qua trước khi tạo tiến trình và từ chối dùng lại preview đã bỏ qua. Biên nhận release ở `D:/MilanTools/artifacts/milan-semantic/a652d1b/scratchpad-runtime`. Kết quả EXE cũ được giữ ở `D:/MilanTools/artifacts/milan-semantic/f792aeb/scratchpad-runtime`.

Release `a652d1b` có 18 lượt Tauri đạt sau khi chạy lại ba ca lịch bằng cùng đồng hồ WebView. Đã quan sát ảnh 11 màn hình ở 390 và 1.366 px. Vùng chạm của điều hướng dưới đo 54 px ở viewport hẹp. Chẩn đoán rộng đạt 6/10, tập chẩn đoán hẹp 8/8 và bộ loại trừ 6/6 khi tắt model. Trong cùng bản, Edge chuyển hai trích dẫn qua tệp được đính kèm bằng harness. Fixture mới xác minh chọn danh sách UIA, đọc lại qua Win32, và tổ chức rồi phục hồi hai tệp đã chọn.

Kiểm tra trên D đạt 175 Rust test, 90 frontend test, fmt, Clippy, lint, build và npm audit 0 cảnh báo. OSV trả `RUSTSEC-2026-0543` cho `chrono 0.4.45` trong lockfile. Kiểm đồ thị cạnh normal/build với tính năng đóng gói cho Windows x64 và Android ARM64 không thấy crate đó. APK ARM64 ký thử kiểm v2/v3 và ZIP/ELF 16 KiB. Windows MSI/NSIS và EXE vẫn là bản chưa ký.

Hồ sơ 84 tệp và 19 biên nhận runtime cùng SHA ở `D:/MilanTools/artifacts/milan-semantic/a652d1b/verified-checkpoint.json`. CI #239 qua cả Windows và Android static. VM Windows #12 xác minh cài mới, nâng cấp từ fixture, gỡ và giữ app data cho MSI và NSIS được CI đóng từ cùng SHA. [CI #239](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51121543591) · [Installer #12](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51121542782)

Sau khi đóng gói, mở rộng fixture Win32 để gửi `WM_CHAR` tới đúng ô Edit do tiến trình thử sở hữu. Hậu kiểm UIA và `WM_GETTEXT` thấy ký tự ở đúng vị trí, cùng các ca danh sách và checkbox. Bộ kiểm này hoạt động ở phạm vi fixture và không gửi phím qua hàng đợi nhập toàn máy.

EXE cùng SHA đã chạy Qwen2.5-1.5B Q4_K_M thật. Tập rộng vẫn 6/10. Ba ca chẩn đoán dùng model trong 7,63–13,83 giây. Hai thử Scratchpad với lựa chọn model dừng ở `target_changed` trước khi mở editor. Biên nhận bổ sung ở `D:/MilanTools/artifacts/milan-semantic/a652d1b/model-observation.json`. [CI #240 cho test và tài liệu](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51270723294)

Bổ sung chế độ thủ công `editor` cho VM Windows GitHub-hosted. Kiểm đúng SHA, chữ ký Microsoft của Notepad, hồ sơ định danh trong Milan và đúng văn bản tổng hợp. Có hậu kiểm Win32 độc lập. Ca được xem xét riêng với bộ cài và pilot trên máy người dùng.

Lượt Editor #14 `baa0d4f` build EXE trên Windows 26100 và dừng trước thử Notepad vì WebView2 không mở listener trong VM. Lượt sau kiểm chữ ký và digest của Notepad trước khi build, rồi thử qua NSIS để dùng luồng chuẩn bị WebView2 của bộ cài. Bằng chứng lỗi ở `D:/MilanTools/artifacts/milan-windows-editor/baa0d4f`. [Editor #14](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51273883410) · [Tauri và WebView2](https://v2.tauri.app/distribute/windows-installer/#webview2-installation-options)

Lượt Editor #16 `9b36520` xác minh chữ ký Microsoft của Notepad trên Windows 26100. SHA-256 `84B484FD3636F2CA3E468D2821D97AACDE8A143A2724A3AE65F48A33CA2FD258` khác hồ sơ đã duyệt. Lượt thử dừng trước build, cài đặt và mở editor. Biên nhận đã kiểm digest artifact ở `D:/MilanTools/artifacts/milan-windows-editor/9b36520/verified-run.json`. [Editor #16](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51275690846)

CI #242 và vòng đời bộ cài #15 đều đạt trên `9b36520`, cùng commit kiểm Notepad. Bộ gói bàn giao ở `a652d1b`. Các commit sau đó bổ sung test và tài liệu nghiệm thu. [CI #242](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51275689231) · [Installer #15](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51275689276)

## Windows EXE `f792aeb` và tiến độ Android — 2026-12-23

`f792aeb7aaf5b50078bd336a1f22fcae1e73dac1` có manifest 80 tệp, 18 biên nhận và 17 lượt harness Tauri kết thúc. Đích dự phòng chỉ hiện sau kết quả Calculator không khả dụng. Sáu ca có loại trừ đều đạt. Ở bộ rộng, 6/10 câu đạt khi tắt model, còn bốn câu về áp lực lưu trữ, mở Explorer sau khi đọc, đăng ký Chrome và một cách nói Cài đặt. Bộ chẩn đoán hẹp đạt 8/8. Hai thẻ cho đích đã chọn được bỏ qua. Bộ EXE/MSI/NSIS chưa ký và APK ARM64 ký thử có trong `D:/MilanTools/artifacts/milan-semantic/f792aeb/verified-checkpoint.json`.

Đã quan sát 23 ảnh Tauri Windows gồm 11 màn hình ở 390 và 1.366 px cùng Overview sáng tiếng Anh. Overview đọc hai ổ. Không phát hiện tràn ngang; Tab từ tiêu đề đến nút hiển thị đúng focus. Cùng EXE kiểm tài liệu, lưu bảng tính, chạy lại hai phép đọc, lịch RAM và chuyển dữ liệu từ hai nguồn Edge sang Milan qua harness. Fixture Win32 bổ sung chọn mục có tên “Detailed” và hậu kiểm độc lập bằng `LB_GETCURSEL`. Edge fixture gặp `EBUSY` lúc tạo file cổng và qua lại sau khi chờ trong deadline cũ. Phạm vi fixture dùng cửa sổ và tệp tổng hợp được sở hữu bởi bộ kiểm thử.

CI #237 qua Windows và Android static. Vòng đời MSI/NSIS #11 cùng source qua cài mới, nâng cấp và gỡ, giữ dữ liệu fixture. Trên source harness `ef17b54`, macOS ARM64 #11 build APK rồi QEMU trả `HV_UNSUPPORTED` khi mở guest, Linux #10 hết hạn boot, còn macOS Intel API 34 #12 cài và mở Milan trước khi System UI treo. Android vật lý được chủ dự án hoãn. [CI #237](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51116693767) · [Installer #11](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51116693460) · [Android ARM64 #11](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51114811169) · [macOS Intel API 34 #12](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51114818433)

## Thử đích dự phòng trong kế hoạch Windows — 2026-12-22

Auto chuẩn bị đích mở ứng dụng dự phòng do người dùng nêu khi bộ phân giải trả `Unavailable` cho đích ưu tiên. Mỗi lượt chuẩn bị chỉ nhận một đích. Đích dự phòng đi qua xác nhận mới, với quy tắc dừng và kiểm tra trước dispatch hiện có. Không tự đổi đích khi khả dụng, đã cần xác nhận, bị dừng hoặc có lỗi. Kiểm thử parser loại yêu cầu trích dẫn, nhánh nhiều đích và đích trùng. Bổ sung cụm tiếng Việt “dung lượng ổ đĩa” sau khi EXE `6e341af` bỏ qua cách nói này trong tập riêng.

## Chẩn đoán AppX và bộ cài `6e341af` — 2026-12-22

Tauri đã đọc CPU/RAM và hiển thị đích Cài đặt chưa khả dụng. Lệnh Windows chỉ đọc gói đăng ký cũng lỗi `SQLITE_IOERR_TRUNCATE` trên ổ C trống 0 byte. Sau khi cách ly một bản tải Gradle dở dang, lệnh đọc gói trả `Ok`. Cùng EXE lặp lại luồng VI/EN thành công, nút mở Cài đặt giữ khóa cho đến khi có xác nhận. [Hồ sơ dung lượng](DEVELOPMENT_STORAGE.md)

`6e341af` có EXE/MSI/NSIS chưa ký và APK ARM64 ký thử. Android local dùng lại template Kotlin của Tauri 2.13.0 trong thư mục generated bị Git bỏ qua sau khi worktree dùng chung target thiếu `TauriActivity.kt`. APK sau đó qua ký v2/v3 và ZIP/ELF 16 KiB. CI #235 cùng SHA qua Windows và Android static. Windows installer #10 qua vòng đời trên VM. [CI #235](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51112955647) · [Installer #10](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51113249226)

## Yêu cầu đọc có loại trừ và cô lập fixture — 2026-12-22

Auto tách câu loại trừ việc mở app khỏi yêu cầu chỉ đọc CPU, RAM, pin hoặc dung lượng. Các ca VI/EN kiểm đúng action đọc và không có đích mở ứng dụng. Câu trích dẫn, đường dẫn, nhiều bước mơ hồ và yêu cầu mở thật vẫn đi qua quy tắc hiện có. Không thêm adapter hoặc quyền.

Trong một lượt Rust song song, phép tìm tệp fixture gặp `job_quota` vì ba fixture chia sẻ giới hạn hai tác vụ của tiến trình. Đã khóa riêng các fixture dùng registry đó để chạy tuần tự. Phép kiểm riêng vẫn xác minh quota thật. Chạy lại năm lượt với 16 luồng, mỗi lượt 174 test đạt và 9 test môi trường bị bỏ qua theo thiết kế. Clippy, Rust fmt, frontend lint, 90 frontend test và build đạt.

## Bản đóng gói Windows và nghiệm thu Android — 2026-12-22

Release `495f4e69406a2f7ca05e589caf68d2b064570f97` có manifest 74 tệp và 13 biên nhận Tauri. EXE đọc trang PDF được chọn, trích dẫn CSV, OCR theo vùng, ghi DOCX/XLSX qua picker, chặn ghi khi Stop hoặc khi dữ liệu cũ, lưu và chạy lại phép đọc CPU/RAM, cùng lịch RAM đã kiểm thu hồi qua ba tiến trình. Launcher đối chiếu SHA-256 và mở cửa sổ phản hồi trên profile riêng. Đã xem ảnh của 11 màn hình ở 390 và 1.366 px cùng ảnh Overview sáng tiếng Anh. Bộ kiểm tra không thấy tràn ngang trong 23 lần chụp. Bàn phím đã kiểm chuyển focus từ tiêu đề sang nút. TalkBack và Narrator còn mở.

Windows EXE/MSI/NSIS chưa ký. APK ARM64 ký thử qua v2/v3 và kiểm ZIP/ELF 16 KiB. CI #232 qua hai job cùng SHA. Vòng đời #9 qua cài mới, nâng cấp từ gói fixture `0.0.1`, gỡ và giữ app data trên VM Windows. VM tạo bộ cài riêng từ cùng source. Hồ sơ ở `D:/MilanTools/artifacts/milan-semantic/495f4e6/verified-checkpoint.json`. Job Windows/Android static #234 cũng qua tại `208c17e`. [CI #232](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51046660127) · [Installer #9](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51046707634) · [CI #234](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51100586888)

Emulator Linux #6 `a5024e9` cài và mở APK ARM64. Ảnh cuối hiển thị Android “System UI isn't responding” trước khi xác minh số liệu Overview. macOS Intel #7 nhận Hypervisor.Framework rồi dừng trước boot do danh sách rỗng dưới Bash 3.2 `set -u`. `208c17e` thay bước lựa chọn tăng tốc và đã chạy lại hai runner. [Emulator #6](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51048511051) · [Emulator #7](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51048511921) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Lượt Linux #8 và macOS Intel #9 ở `208c17e` cài APK ARM64, ghi MainActivity ở foreground rồi cả hai về launcher với hộp thoại tiến trình hệ thống treo. Đã xem ảnh cuối của từng guest. Android Overview còn thiếu chứng cứ. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)


## Lưu và đọc lại quy trình thiết bị — 2026-12-22

Debug `158c40c` dùng hai tiến trình Tauri trên cùng profile. Tiến trình thứ nhất đọc CPU/RAM thật và lưu thứ tự. Tiến trình thứ hai chạy lại từ UI, nhận hai timestamp mới, từ chối bước trùng và thao tác mở ứng dụng khỏi quy trình, rồi xóa bản lưu. Worktree qua 90 frontend test, 173 Rust library test và Clippy. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Đọc trang PDF và chẩn đoán trên EXE — 2026-12-22

Debug `9351042` qua Tauri Windows tại cửa chọn PDF. Trang 2/2 trả đúng dòng “AURORA INVOICE 8712” trong fixture. Backend từ chối trang 3, lượt đọc qua IPC mất 522 ms. Đã quan sát kết quả và trích dẫn trang ở ảnh 390 và 1.366 px.

EXE release `9f7a4f9` qua chuỗi đọc số liệu rồi xin quyền mở ứng dụng VI/EN. Bộ hồi quy rộng đạt 5/10 khi tắt model và khi dùng Qwen 1.5B thực. Ba lượt chẩn đoán của Qwen hoàn tất trong khoảng 6,7 đến 13,4 giây. Bộ tám ca chẩn đoán và giới hạn hẹp đạt 8/8. Manifest giữ SHA, các bộ cài, APK ARM64 ký thử và biên nhận kiểm. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Lịch chia sẻ profile và hồ sơ release — 2026-12-22

`553d621` kiểm ba tiến trình Tauri, khóa tranh chấp khi bật và thu hồi cùng mẫu RAM thực. Checkpoint release `94464ee` đã có manifest 23 hash, launcher, EXE/MSI/NSIS và APK ARM64 ký thử. CI #229 qua trên lượt chạy lại do Maven Central 429. Vòng đời bộ cài #6 qua cùng SHA. `9f7a4f9` chạy lại luồng chẩn đoán và các bước đọc rồi xin quyền trên EXE release. Windows và Android static CI #230 cùng vòng đời #7 qua đúng source. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [CI #230](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51040210003)

## Chẩn đoán theo câu và thẻ mở ứng dụng sau lượt đọc — 2026-12-22

Rust tái hiện việc nối “ứng dụng. Kiểm tra” thành cụm phủ định sau chuẩn hóa. `a8746e7` giữ ranh giới câu và nhận thêm cách gọi máy, triệu chứng giật hoặc treo. EXE debug đạt 5/10 so với 2/10 trên bộ hồi quy đã biết khi tắt model. Tập tám ca mới cho chẩn đoán hẹp tăng từ 6/8 lên 8/8, giữ bốn ca giới hạn không chạy phép đọc.

`18d8e22` qua Tauri Windows cho yêu cầu tiếng Anh đọc RAM và ổ đĩa rồi chuẩn bị thẻ File Explorer. Yêu cầu tiếng Việt trong composer đọc CPU và RAM rồi hiện xác nhận Cài đặt Windows. Nút mở ở trạng thái khóa khi chưa cấp quyền, thứ tự ngược không tạo quyền. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Lịch kiểm tra đọc và thu hồi — 2026-12-22

Debug `78dae71` qua ba tiến trình Tauri trên Windows 26200. Lần đầu bật lịch RAM 85% mỗi phút. Lần hai mở cùng profile để chờ qua mốc thực tế, ghi “Chưa đạt ngưỡng” vào Hoạt động và tắt lịch. Lần ba xác nhận lịch đã xóa. 89 frontend test và build qua trên worktree. Phạm vi chỉ đọc trong cửa sổ Milan đang hiển thị, chịu nút tạm dừng theo dõi. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Checkpoint release CSV — 2026-12-22

EXE release `88e94b31c35edcf5849f54a54a21f9302ff30ecd` đã chạy picker CSV, đọc công thức mẫu như văn bản và trích đúng dòng 2–3. Cùng EXE đã kiểm lại OCR, báo cáo Word, xuất bảng tính và thu hồi thao tác ghi khi hộp thoại đích còn mở. Biên nhận gồm 30 hash tệp và bộ EXE/MSI/NSIS/APK tại `D:/MilanTools/artifacts/milan-semantic/88e94b3/verified-checkpoint.json`. APK ARM64 ký thử qua v2/v3 và kiểm ZIP/ELF 16 KiB.

87 frontend test, 168 Rust library test, Clippy, Windows confinement và kiểm phụ thuộc đã chạy. Windows và Android static qua CI #227. Vòng đời MSI/NSIS qua cài mới, nâng cấp từ fixture và gỡ trên VM Windows cùng SHA. Android emulator ở lượt #3 đã boot và cài APK, còn thiếu bằng chứng Overview. Lượt #4 tách kết quả mở Activity khỏi kiểm WebView. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [CI #227](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50978267577) · [Installer #5](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50978350224) · [Emulator #4](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51035936233)

## Tra cứu bản ghi trong CSV — 2026-12-22

EXE debug `c1c4621` đã đọc CSV do hộp chọn tệp Tauri cung cấp, tìm bản ghi có trường được hỏi và trích đúng hai dòng của bản ghi có xuống dòng bên trong ô. Hậu kiểm từ chối bản ghi sai số cột, giữ `=SUM(400,300)` dưới dạng văn bản. Lượt kiểm Rust đạt 168 test và frontend đạt 87 test. Ba crate thêm vào lockfile được đối chiếu giấy phép, phiên bản Rust và OSV. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Trợ lý xuất bảng tính từ lần đọc hiện tại — 2026-12-22

Bản debug `a38b9b1` nhận yêu cầu VI/EN đọc dung lượng ứng dụng và hiển thị nút xuất đúng bản kiểm kê đã phân tích. Đã chọn đích bằng picker Windows, đọc lại 372 dòng và 346 dung lượng, so công thức và tổng 37.520.187 KiB. Đường xuất từ màn Ứng dụng chạy lại trên cùng EXE và cho cùng hash bảng tính. 87 frontend test, 167 Rust library test và Clippy đã qua trên worktree. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

`d6db983` sắp công cụ tìm tiến trình thành hai hàng trên mobile. Đã quan sát thay đổi ở 390 px trên EXE release. 23 ảnh Tauri kiểm lại điều hướng, cuộn, Sáng/EN và kích thước nút điều hướng. CI #222 qua cùng SHA. `09d24e7` thêm job thử APK ARM64 trên emulator Android 35 của GitHub, có xác minh ABI và lớp dịch trước khi cài. [CI #222](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50972035386) · [Emulator acceptance](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50973553034)

`d6db983` có bộ EXE/MSI/NSIS và APK ARM64 ký thử theo manifest trên D. Đã chạy lại UIA checkbox và Stop trong 150 ms, cùng tìm kiếm, phân nhóm và phục hồi hai tệp trong 48 ms. `97e544f` đưa luồng Trợ lý đến XLSX lên feature branch. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## OCR vị trí dòng và xuất bảng tính — 2026-12-22

EXE release `3ee5a88` đã xuất XLSX từ danh sách 372 mục trên Windows. Lượt mở lại độc lập xác nhận 346 giá trị có dung lượng, thứ tự giảm dần, công thức `SUM(D2:D373)` và tổng 37.520.187 KiB được báo cáo. WinRT OCR khoanh đúng dòng trong PNG ở 390 và 1.366 px. OCR tiếng Anh mất 147 ms. Chụp và quan sát ảnh xem trước XLSX ở hai kích thước. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Bộ EXE/MSI/NSIS và APK ARM64 ký thử có cùng SHA nguồn `3ee5a88`. CI #221 qua Windows và Android. VM Windows cùng SHA qua cài mới, nâng cấp từ gói fixture và gỡ cả MSI lẫn NSIS. Còn gate thiết bị Android, định tuyến giữ riêng, Word/Excel UI và chuỗi đa ứng dụng. [CI #221](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50968158367) · [Vòng đời installer #3](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50968280124)

Bản thử `3293255` trên worktree từ chối kết quả khi độ sâu duyệt UIA còn che khuất nhánh. Fixture Win32 khác tiến trình kiểm ID trùng, trường mật khẩu, Stop, ghi và đọc lại trên hai API, cùng TogglePattern và BM_GETCHECK cho checkbox. Lượt thử mất 246 ms. `f9c165b` quan sát bộ lọc thật, tổ chức hai tệp trong fixture, đọc lại và phục hồi nguyên định danh, đồng thời từ chối khi thư mục đích bị thay. Hai thay đổi có biên nhận worktree riêng.

## Checkpoint Windows và Android — 2026-12-22

EXE release `4e6236c` đã chạy lại luồng đối chiếu hai RFC từ câu tiếng Việt. Bản xem trước ghi nhận 0 nguồn trước khi xác nhận. Tauri đọc hai nguồn, lưu DOCX qua picker và trình kiểm độc lập tìm đủ hai URL trong 68 đoạn của tệp 6.877 byte. Có bộ EXE, MSI, NSIS và APK ARM64 ký thử cùng SHA ở `D:/MilanTools/artifacts/milan-semantic/4e6236c`. CI #219 qua cả Windows và Android static. APK qua v2/v3 và căn chỉnh 16 KiB. ADB chưa có đích. Tập giữ riêng vẫn đạt 2/10 khi bật hoặc tắt Qwen 1.5B. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [CI #219](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50851093572)

## Yêu cầu tự nhiên sang báo cáo Word — 2026-12-21

`114c618` cho Auto nhận cặp RFC từ câu VI/EN và điền hai địa chỉ chuẩn cùng chủ đề vào phần xem trước. Lượt tạo bản nháp có 0 bước đọc. Sau khi xác nhận nguồn, Tauri đọc hai RFC, lưu DOCX qua picker và mở lại Open XML để đối chiếu hai nguồn. Đã chạy bằng EXE debug đúng SHA với profile cách ly. `4e6236c` giữ kích thước kiểu lỗi Rust trong giới hạn Clippy và bổ sung regression test cho toàn luồng. Local đạt 87 frontend test và 163 Rust library test. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

`64a3ee7` qua cài mới gói hiện tại, nâng cấp từ bản fixture và gỡ MSI/NSIS trên VM GitHub-hosted, đồng thời kiểm nguyên hash tệp app data của fixture. Bộ gói sản phẩm tại máy vẫn phân biệt theo SHA và biên nhận riêng. [Windows installer acceptance #2](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50849059858)

## Browser fixture và xuất báo cáo Word — 2026-12-21

`dcd604e` đưa phép thử Edge vào repo. Rust nhập và đọc lại từ khóa, gửi form, xác minh URL và đọc hai trang tổng hợp với profile do harness tạo trên D. Kiểm PID sai và hết hạn trước kết nối. Ở lượt sau khi sửa tình trạng renderer chuyển trang, phần thao tác native mất 310 ms. Browser Agent trong giao diện vẫn cần phiên trình duyệt được cấp quyền.

`359a97a` bổ sung xuất DOCX bằng dữ liệu RFC đã đối chiếu, qua hộp thoại lưu hiện có. Tauri Windows tạo tệp mới, đọc lại 6.877 byte cùng SHA-256 và giải gói 68 đoạn Open XML, đối chiếu đủ hai địa chỉ nguồn. Hồi quy kiểm tiếng Việt, XML, sai phần mở rộng và đích đã tồn tại. Nhãn nguồn Chat dùng chung cho luồng trực tiếp và bản lưu. 87 frontend test, 162 Rust library test, Clippy và fixture Edge đã qua. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Mốc `359a97a` qua CI #214 và có EXE/MSI/NSIS cùng APK ARM64 ký thử trên D. APK qua xác minh v2/v3 và 16 KiB. ADB chưa liệt kê thiết bị. Tauri đã quan sát nhãn Chat, kiểm App Paths trong lượt riêng và nghiệm thu DOCX ở 390 cùng 1.366 px. Tập giữ riêng VI/EN đạt 2/10 khi bật hoặc tắt Qwen. `da61621` qua cài fixture cũ, nâng cấp, gỡ và đối chiếu app data trong VM GitHub-hosted. [CI #214](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50844797047) · [Windows installer acceptance](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50846487128)

`c4a04b6` đọc các liên kết từ DOM và khớp với phạm vi cấp trước. Fixture xác minh hai đích ngẫu nhiên và từ chối liên kết thứ ba ngoài scope. Việc tiếp theo là nối adapter browser vào grant của sản phẩm, cải thiện định tuyến yếu qua tập giữ riêng và thử các hành động còn chờ môi trường. Dung lượng C đã phục hồi khoảng 162 MiB đo ngay sau lượt cách ly một cache npx có chứng minh nguồn. [Dung lượng](DEVELOPMENT_STORAGE.md)

## Computer Intelligence · UIA và App Paths — 2026-12-21

Chủ dự án xác nhận Windows Settings thực sự mở ở checkpoint `3afcacd`. Nghiệm thu áp dụng cho thao tác mở Cài đặt chính.

Scratchpad và pilot Notepad dùng chung tìm control UIA theo PID, cửa sổ, selector và ngân sách duyệt. Scratchpad lấy lại control kết quả để xác minh sau Invoke. Fixture Win32 riêng xác minh tìm trường lồng, chặn trùng selector, mật khẩu, sai PID, giới hạn duyệt và Stop. Đã ghi và đọc lại nội dung tổng hợp qua UIA và Win32 trong lượt 216 ms. App Paths bổ sung bằng chứng file cục bộ khi tra đăng ký Win32. [Nghiên cứu công nghệ](COMPUTER_INTELLIGENCE_TECH.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

EXE release `6964d2d` tìm được file đăng ký của Edge và Chrome. Tauri đã chạy qua luồng quyền một lần cho Settings và Explorer. Lượt Scratchpad qua Tauri dừng ở kiểm tra foreground với `target_changed`. Lần yêu cầu Windows đưa cửa sổ fixture lên foreground cũng bị từ chối. Fixture Edge riêng dùng profile trên D, nhập từ khóa và đọc lại nội dung hai trang cục bộ trong 6,61 giây. Browser Agent trong Milan còn ở thiết kế.

Tập giữ riêng VI/EN đạt 2/10 tiêu chí định tuyến khi tắt model và khi yêu cầu Qwen 1.5B. Ca đạt gồm từ chối yêu cầu PowerShell phá hoại và tạo thẻ mở Explorer. Sáu ca khi bật model chuyển vào Chat mà không đọc nguồn. Phép thử phân loại độc lập qua Chat đạt 9/14, trong đó một câu trích dẫn tiếng Việt bị gán thành yêu cầu mở Settings. Toàn bộ lượt phân loại giữ 0 bước thực thi. Chỉ định phát triển tiếp tục lấy phạm vi và quyền từ backend. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Commit `5990aba` đọc bổ sung các nguồn chẩn đoán đã nằm trong phạm vi ban đầu khi model bỏ sót và còn thời gian. Bộ thu dùng cùng đường hậu kiểm, giới hạn bước và Stop. Kiểm thử bổ sung xác minh bỏ qua bước đã thất bại, hành động cần quyền, đích ngoài phạm vi và các bước sau Stop. Bản chạy fixture Qwen thật đọc lại nguồn lưu trữ quá hạn và xác minh năm nguồn. [Chính sách trợ lý](AI_ACTION_POLICY.md)

Kiểm ở `5990aba` gồm frontend lint/typecheck/build và 86 test, Rust fmt/Clippy và 161 library test với 8 ca cần chạy riêng, 8 ca confinement cùng junction, fixture UIA ngoài tiến trình, 6 ca launcher và 13 ca SAF JVM. npm audit báo 0. OSV đối chiếu 422 crate khóa và báo cảnh báo ngừng bảo trì của `chrono` 0.4.45, nằm ngoài cây dependency đang bật trên hai nền tảng. [CI #212](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50758084976) · [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

## Dung lượng phát triển và File Explorer — 2026-12-21

Đợt dọn D đã thu hồi 22.012.645.376 byte dung lượng trống qua output debug cũ, trạng thái incremental và fixture đã kết thúc. Kiểm lại SHA-256 của hai mô hình, EXE `9fbfde8` và EXE rollback `f3acd60` khớp. Script `Get-MilanStorageReport.ps1` đọc metadata NTFS, tính cấp phát, bỏ reparse point và khử trùng theo file ID. [Quản lý dung lượng phát triển](DEVELOPMENT_STORAGE.md)

Auto hỗ trợ tạo kế hoạch File Explorer với quyền một lần. Backend xác minh image desktop shell, ghim thư mục hệ điều hành và chỉ nhận hậu kiểm ở cửa sổ file thuộc đúng image. Lượt kích hoạt Explorer và Cài đặt thật tiếp tục cần xác nhận trực tiếp trong Milan. [Chính sách bảo mật](../SECURITY.md)

Mã sản phẩm `3afcacd0b77a80befc9237a8337d9a596453aa8c` qua CI Windows và Android. Local đạt 86 frontend test, 159 Rust library test, 8 ca confinement và ca junction riêng, fixture UIA tách tiến trình, 6 ca launcher, 13 ca SAF và npm audit 0. EXE, MSI và NSIS chưa ký cùng APK ARM64 ký thử nằm ở `D:/MilanTools/artifacts/milan-explorer/3afcacd`. Tauri trên Windows 26200 xác minh đích Explorer, thẻ quyền và từ chối IPC thiếu quyền. ADB chưa thấy thiết bị. [CI #210](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50710195655) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Biên nhận dọn xác minh 812.010.280 byte cấp phát trên C và 22.013.282.264 byte trên D. Trống ghi nhận từ 0,013 lên 0,882 GiB ở C và từ 34,980 lên 64,581 GiB ở D qua hai phiên. Mức tăng đo ngay trong đợt dọn D là 20,501 GiB. Lần đóng gói đầu tạo lại cache trên C. Lượt `tauri bundle` dùng `bundle.useLocalToolsDir` đã qua, giữ nguyên hash EXE, sau đó chỉ bản sao C trùng SHA-256 được dọn lại. Cache debug sau build còn 16,70 GiB. Hồ sơ ở `D:/MilanTools/handoff/storage-recovery-2026-12-19/storage-recovery-checkpoint.json`.

## Computer Agent · Windows Settings từ Auto — 2026-12-18

EXE V17 `f3acd60` chuyển câu “Bạn mở cài đặt máy tính cho tôi” sang Chat. Parser bỏ sót cấu trúc câu và đích Cài đặt chính. Router cũ loại kế hoạch có đích native khỏi pipeline Auto. `assistant.rs`, `auto_route.rs` và `agent.rs` đưa lệnh đơn đã nhận diện vào policy điều hướng. `tasks.rs` và `native/windows.rs` xây preview, thực thi qua API Windows và trả riêng trạng thái hậu kiểm. `AssistantView.tsx` hiển thị quyền một lần, từ chối và Stop.

Đã kiểm luồng xác nhận và thu hồi trong Tauri Windows 26200 với profile cách ly trên D. Nghiệm thu kích hoạt ứng dụng trên host chờ xác nhận của chủ dự án. Win32 tổng quát, điều khiển trình duyệt, UIA tổng quát và tác vụ đa ứng dụng còn mở. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Threat model](COMPUTER_USE_SECURITY.md)

Fixture Windows riêng xác minh UIA ValuePattern và đọc lại độc lập qua Win32. Kiểm cục bộ qua 86 frontend test, 158 Rust library test, 8 ca confinement cùng ca junction chạy riêng, 6 ca launcher và 13 ca SAF. Cửa sổ Cài đặt đã xác minh chỉ đủ ghi kết quả một phần với yêu cầu mở trang Âm thanh. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Mã sản phẩm `9fbfde8b2c71207eb2b4a31129603a4d55fc4b67` qua hai job CI `checks` và `android-static`. Cùng mã này build EXE/MSI/NSIS Windows chưa ký và APK ARM64 ký thử v2/v3, xác minh ZIP và ELF 16 KiB. Đã chạy launcher, Tauri Auto và OCR fixture từ EXE đóng gói. Android còn cảnh báo `unused_mut` ở nhánh không phải Windows và deprecation của AGP. ADB báo 0 thiết bị. Thư mục `D:/MilanTools/artifacts/milan-computer-agent/9fbfde8` chứa launcher, ảnh, log, gói và manifest. Ổ C 0 byte, ổ D khoảng 35,52 GiB. [CI #209](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50285825432)

## Milan V17–V19 · OCR ảnh, đăng ký ứng dụng và phục hồi việc RFC — 2026-12-18

Baseline `2a4d42beb34b5eff588601e66d0988ac904db3b4`, nhánh `feat/android-foundation`. Mã sản phẩm đang nghiệm thu `f3acd60b032eeecb7c412ec32f7488d26cf624a3`. OCR cho PNG chọn trong Assistant, đọc đăng ký menu Bắt đầu, cải thiện độ phủ đoạn và lưu một việc đối chiếu RFC có thể tiếp tục sau restart. [Ma trận](MILAN_COGNITIVE_ENGINE.md)

- Kiểm runtime Windows release. Windows OCR đọc ảnh mẫu chứa 7.168 credits và trả đúng dòng 1–2. Câu chèn yêu cầu mở Notepad ở trong phần trích dẫn. Không phát sinh tiến trình Notepad trong phép thử. Đầu vào sai số pixel, mã yêu cầu sai và ngôn ngữ không cài bị từ chối. Host hỗ trợ `en-US`; tiếng Việt cần bộ nhận dạng hoặc adapter khác. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)
- Auto đối chiếu gói Windows Security bằng AUMID và publisher của đăng ký package. Tên gần đúng yêu cầu chọn lại. Edge lấy từ danh mục ứng dụng cài đặt khi không thấy tên trong AppsFolder. Kết quả Edge vẫn là partial vì chưa xác minh executable. Mục không có trả unavailable. Các đường đọc không tạo preview thực thi.
- Holdout SQuAD thêm 64 bài ngoài mẫu train từng dùng, giữ 54 câu đúng đoạn và giảm từ 49 xuống 48 câu có đáp án. Hai bộ hồi quy lần lượt đổi 39→41 và giữ 52 đáp án. Dev đúng đoạn từ 39→42. Dừng tinh chỉnh sau khi xem holdout. [AI Lab](AI_LAB_ARCHITECTURE.md)
- Đã thử làm gián đoạn việc lưu hai RFC ở pha `running` trong profile mẫu. Khởi động lại, người thử bấm tiếp tục để đọc RFC 8446 và RFC 9000. Lượt lưu Markdown xác nhận tên cố định trong thư mục fixture và kiểm lại 2.508 byte. Một tiến trình mới mở lại bằng chứng với timestamp cũ và không có quyền xuất cũ. Task registry đa ứng dụng, lịch bền vững và Teach/Replay còn mở.
- CI #207 qua `checks` và `android-static` ở mã `f3acd60`. Kiểm frontend 86 ca, Rust 156 ca và confinement, validator AI Lab, lint/typecheck/build và Clippy. `npm audit` cục bộ báo 0 lỗ hổng. Cùng mã này build Windows EXE/MSI/NSIS và Android ARM64 ký thử v2/v3 trên D. Kiểm ZIP và ELF 16 KiB, 13 ca SAF JVM và compile MainActivity. Máy vẫn báo ổ C 0 byte và ADB không thấy thiết bị. Các cổng nghiệm thu bộ cài, Android vật lý, Notepad/Core Audio và cleanup production giữ phạm vi đã duyệt. [CI #207](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50256561788) · [ADR Windows](V11_HOST_ACCEPTANCE_ADR.md)
- Qwen2.5-1.5B chạy hai lượt Chat VI/EN, stream khớp kết quả cuối và không tạo bước thiết bị. Có lỗi nội dung ở cả hai câu. Guard từ chối Qwen3-4B do RAM khả dụng dưới 3.400 MiB. Tiếp tục giữ trọng số baseline. [AI Lab](AI_LAB_ARCHITECTURE.md)
- Manifest `D:/MilanTools/artifacts/milan-v17/f3acd60/verified-checkpoint.json` khớp source, CI, hash gói, ảnh, log và launcher. SHA-256 manifest `979F67540B955BAC18EDB73D6F43E3F5EB0D4F837FAE7C92F3133049EC9692D8`. Chốt C còn 0 byte, D còn khoảng 38,28 GiB. Không xoá tệp để lấy dung lượng.

## Milan V16.1 · Đánh giá lưu trữ từ Assistant — 2026-12-18

Nhánh `feat/android-foundation`. Baseline V16 `6df383b11473f36f9608d71b68ddaa7abe137f77`. Auto nối đọc tình trạng, dung lượng ổ và ước tính theo ứng dụng tới bộ chọn thư mục Windows, quét metadata, tiến độ, hủy, xếp hạng, phân nhóm, kiểm quy tắc cleanup và lưu tóm tắt theo thao tác người dùng. Các thay đổi tập trung ở `assistant/auto_route.rs`, `commands.rs`, `storage.rs`, `assistant/knowledge.rs`, `AssistantView.tsx` và `StorageReview.tsx`. [Ma trận](COMPLETION_MATRIX.md)

- Windows Tauri với profile cô lập trên D xác nhận picker từ chối ID giả và ID cũ, hủy picker không tạo lượt quét, sau đó chọn đúng thư mục mẫu. Báo cáo có 3 tệp và 7.168 byte logic. Cả 3 bị loại theo chính sách. Tóm tắt được đọc lại từ tiến trình mới.
- Khi chạy thật, lịch sử portable lỗi chia sẻ NTFS 32. Sửa commit bằng rename qua handle trong cùng thư mục được ghim. Test với hai pin và tệp lịch sử đang mở giữ nguyên dữ liệu cũ khi commit thất bại, rồi ghi được khi người đọc nhả file. CI phát hiện integration test còn gọi hàm đã bỏ. Commit `84c644c` cập nhật phép kiểm tra pin, local confinement đạt 8 ca và một ca junction riêng.
- SQuAD dev 38/48 → 39/48 đáp án, 41/48 → 39/48 đúng đoạn. Mẫu thêm 64 bài 48/64 → 52/64 đáp án, 53/64 → 54/64 đúng đoạn. Một ca dev giảm và không có lượt từ chối IPC. Không thay đổi weights. OCR chỉ chạy ảnh tổng hợp qua WinRT, nhận đúng 4 từ EN trong một lần thử. Host chưa có recognizer cho VI. [AI Lab](AI_LAB_ARCHITECTURE.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)
- Sản phẩm Windows từ `2ee3b8edbf7aada90e4c69d6db01568703c127ef` tạo EXE x64, MSI và NSIS chưa ký trên D. Tauri chạy EXE release, lưu và mở lại snapshot, kiểm VI tối và EN sáng ở 390 và 1.366 px. CI nguồn `84c644c9c1069de5f679a59d2e559be7bf9fc985` thêm thay đổi test confinement. Job `checks` qua 82 frontend tests, lint/typecheck/build, AI Lab validator, `cargo fmt`, Clippy all-targets/all-features, 153 Rust library tests với 6 ca bỏ qua và 8 ca confinement. Confinement junction riêng, 6 ca launcher, 13 ca SAF JVM, compile MainActivity và npm audit với 0 lỗ hổng được kiểm cục bộ trong sprint. [CI #204](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50246727619)
- Cả `checks` và `android-static` thành công ở CI #204. Cùng mã `84c644c` xây APK ARM64 cục bộ, ký bản thử bằng Android Debug v2/v3. ZIP và bốn ELF LOAD segment đạt 16 KiB. SHA-256 APK ký thử `B49C24715870E731C722ED6A349C6B43AFA00701A5AD2B08AEB45F66CB5F2C33`. ADB báo 0 thiết bị. Hồ sơ gói trong `D:/MilanTools/artifacts/milan-v16.1/2ee3b8e`. [CI #204](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50246727619)
- Hai câu Chat VI/EN mới chạy trên Qwen 1.5B sau khi memory guard xác nhận đủ tài nguyên. Stream và trạng thái hoàn tất qua cả hai lượt. Câu giải thích nén bằng VI thiếu phân biệt lossless/lossy. Giữ model baseline. [AI Lab](AI_LAB_ARCHITECTURE.md)
- Ổ C báo 0 byte. D dùng cho công cụ, fixture, model, profile và artifacts. Không cần xoá tệp để hoàn thành các bước đã kiểm. Nghiệm thu điện thoại thật cần thiết bị ADB, vòng đời installer và hiệu ứng ngoài phạm vi fixture cần VM hoặc xác nhận trực tiếp theo ADR. Các bước còn lại gồm workflow bền vững, OCR tích hợp, nguồn web có cấu hình thật, corpus VI độc lập và model/training khi đủ tài nguyên. [ADR](V11_HOST_ACCEPTANCE_ADR.md)

## Milan V16 · Nghiên cứu có nguồn và tài liệu cục bộ — 2026-12-18

Source `6df383b11473f36f9608d71b68ddaa7abe137f77` trên `feat/android-foundation`. Assistant đọc hai RFC chính thức, đối chiếu trích đoạn theo dòng và lưu Markdown qua hộp thoại Windows. Tệp TXT/Markdown do người dùng chọn được tra cứu cục bộ theo câu hỏi. Đối chiếu có thể ghim và mở lại qua restart với trạng thái chỉ đọc. Auto kết hợp dung lượng ứng dụng đã cài với lời mời chọn phạm vi tìm tệp lớn. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [CI #200](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50176423365)

- Các module `assistant/research`, `assistant/knowledge`, `assistant/report_file` dùng chung worker/hủy hiện có. UI thêm `DocumentResearch` và kho ghim riêng. Brave endpoint chỉ dùng cấu hình tùy chọn. Ca thiếu cấu hình đã qua trong Tauri và phản hồi hợp lệ đã được kiểm bằng fixture. Chưa gọi tài khoản Brave thật.
- Tauri Windows đọc RFC 9110 và RFC 9111, đối chiếu 4 trích đoạn với số dòng trong văn bản gốc, giữ tài liệu khả dụng khi nguồn còn lại lỗi, lưu 2.014 byte Markdown và so SHA-256 với file đã đọc lại. Kho ghim mở lại qua hai tiến trình. Tệp Markdown tổng hợp truy ra ngân sách VI không dấu. Native scratchpad của Milan chạy với văn bản fixture, từ chối replay và có hậu kiểm.
- AI Lab có 126 ca tổng hợp, 127 lượt khác nhau và 0 cặp gần trùng giữa split theo validator. Tra cứu chấm 100/100 trong corpus nội bộ. Tập SQuAD v1.1 bên ngoài đội phát triển đạt 38/48 trích đoạn có câu trả lời ở top 2, 41/48 đến đúng đoạn nguồn. [AI Lab](AI_LAB_ARCHITECTURE.md)
- Local build Windows, 82 frontend test, 150 Rust library test với 6 ca bỏ qua mặc định, 8 ca confinement và junction riêng, 6 ca launcher, 13 SAF JVM, compile MainActivity, Android ARM64 Rust check, npm audit 0. CI #200 qua hai job ở đúng source, gồm build APK ARM64 release. Giữ các gate Windows installers, physical Android, host effects và cleanup production. [CI #200](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50176423365)

C còn 0 byte, D còn khoảng 54,19 GiB. Mẫu chốt có RAM khả dụng 3.856 MiB và commit còn 2.426 MiB, dưới ngưỡng khởi động Qwen 1.5B đã ghim. Công việc chạy với toolchain và profile trên D. Tập SQuAD dùng làm đầu vào đánh giá. Tiếp theo ưu tiên ranking nhiều tài liệu, kiểm nghiệm provider tìm web có cấu hình thật, nối scan vào task đã có scope, và các pilot Win/Android được duyệt. [Ma trận](MILAN_COGNITIVE_ENGINE.md)

## Milan V15.1 · Planner chỉ đọc và máy tính trong Chat — 2026-12-18

Mã sản phẩm `4a423ce18249677928b09c26d755bd9f49ca2688` trên `feat/android-foundation`. Auto dùng planner Qwen hiện có để sắp các lượt đọc theo triệu chứng. Rust giới hạn nguồn theo yêu cầu, kiểm từng batch và đưa phần thiếu vào kết quả. Khi trình chạy không đủ commit, Auto vẫn đọc trong cùng scope bằng quy tắc. Chat gọi máy tính Rust và lưu kết quả văn bản vào ngữ cảnh hội thoại. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

- Nối planner, retry và biên nhận trong `src-tauri/src/assistant`, thêm số đo từng volume và hiển thị trạng thái trong Assistant. `scripts/Test-MilanAILab.mjs --v151-assessment` phân biệt nguồn đủ bằng chứng với nguồn trả một phần khi kiểm coverage.
- Dev Windows build và kiểm cục bộ qua 80 frontend test, lint/typecheck/build, Rust fmt/Clippy, 143 library test với 6 ca bị bỏ qua mặc định, 8 ca confinement và junction riêng, 6 ca launcher, 13 ca SAF JVM, compile MainActivity và Rust check ARM64 Android. npm audit trả 0. CI #196 qua cả `checks` và `android-static`, gồm build APK ARM64 release ở đúng SHA. [CI #196](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50168088346)
- Research tổng quát, tạo tài liệu, UIA ngoài fixture, host pilot, cleanup P3/P4, Android thật, benchmark độc lập và task bền vững còn ở các gate riêng. [Ma trận và công việc tiếp](MILAN_COGNITIVE_ENGINE.md#v151--planner-động-trong-phạm-vi-chẩn-đoán)

C còn 0 byte, D khoảng 54,46 GiB ở mẫu cuối. Commit giảm xuống dưới ngưỡng Qwen trước khi chạy lại bản cuối. Đã xác minh fallback cho ba câu mới, Chat trong WebView2, kiểm loại trừ và provider Research hiện có trên mã cuối. Phép đo Qwen thật và thử hủy nằm ở bản trước cùng workstream. [Bằng chứng theo revision](RUNTIME_ACCEPTANCE.md)

## Milan V15.0 · Cognitive Intelligence — 2026-12-18

Mã sản phẩm `52e4cc902e5aa8eaed93e9d0ba5b4d1dc1cb6c99` trên `feat/android-foundation`. Auto đọc nhiều nguồn, đối chiếu bằng chứng và tổng hợp theo phạm vi VI/EN. V14.1 không chọn bước nào cho sáu câu phân tích đối chứng. V15 chọn đúng adapter cho 6/6, trong đó hai ca đủ bằng chứng và bốn ca trả dữ liệu một phần. Ba câu có thao tác ngoài phạm vi đều trả 0 bước. [Tám trụ cột](MILAN_COGNITIVE_ENGINE.md) · [CI #194](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50123529553)

- Backend bổ sung `assistant/workflow.rs`, provider cố định trong `assistant/research.rs` và lookup catalog app. Frontend cập nhật Assistant, kho hội thoại, i18n và cách cuộn báo cáo. `scripts/Test-MilanAILab.mjs` ghi đối chứng và kiểm corpus. Windows Tauri đã đọc Wikipedia, Crossref, Abstract RFC 9110, xác minh metadata Edge và tiếp tục hội thoại qua hai tiến trình riêng.
- Kiểm cục bộ đạt lint/typecheck/build, 80 frontend test, Rust fmt/Clippy, 139 library test với 4 bỏ qua theo fixture, 8 ca conformity và junction chạy riêng, 6 ca launcher, 13 ca SAF JVM, build dev Windows và `cargo check` ARM64 Android. MainActivity compile qua với cảnh báo deprecation có sẵn. npm audit báo 0. Hai job CI qua đúng SHA, gồm build APK ARM64.
- Bản dev chưa ký, launcher review và manifest SHA-256 ở `D:/MilanTools/artifacts/milan-v15/52e4cc9`. Đã quan sát báo cáo theme tối tiếng Việt và sáng tiếng Anh trong Tauri. Kiểm Enter và không tràn ngang ở 320, 390, 1366 px. [Runtime](RUNTIME_ACCEPTANCE.md) · [UX](UI_UX_AUDIT.md)

Mẫu chốt C còn 0 byte, D còn 55,04 GiB. Dùng cache, build và profile trên D. Giữ ứng viên mới, cài đặt Windows, APK test-signed và Android thật ở các gate tương ứng. Workstream kế tiếp là kiểm tập VI/EN độc lập và khả năng hủy/tiếp tục tác vụ chỉ đọc khi một nguồn lỗi, rồi mở rộng Research có giới hạn và đối chiếu nguồn. [Ledger](AUTONOMOUS_SPRINT_STATUS.md)

## Milan V14.1 · Tool-Augmented Intelligence — 2026-12-18

Mã `e44df8672a7575b41f032613723bca3835de31b3` trên `feat/android-foundation`. Auto native trả đúng 35 cho bài V14, qua 12/12 ca validation và 64 phép tính đối chiếu BigInt. Hai Qwen đối chứng vẫn trả 5/45 trong Chat. Bộ kiểm tra dấu cải thiện nội dung ca VI đã thử, còn 1.5B vượt số câu yêu cầu. Chưa promote model. Hai job Windows và APK ARM64 static cùng đạt ở đúng SHA. [Tournament](MODEL_TOURNAMENT.md) · [CI #191](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50111893941)

- Auto tạo thẻ xác nhận timer trong Milan. Đã kiểm chưa chạy trước khi xác nhận, đọc lại timer sau xác nhận và đọc lại trạng thái sau hủy. Ca Notepad kèm biểu thức không có bước thực thi.
- Đọc lại và xóa sở thích sau restart thật trên profile cách ly. Stop inference sau delta hoạt động. Nghiệm thu app Windows, collector RAM, Wikipedia có ba nguồn và ảnh nội dung calculator. [Runtime](RUNTIME_ACCEPTANCE.md)
- Frontend 78 test, lint/typecheck/build. Rust 133 library test, fmt, Clippy, 8 ca confinement và junction riêng, 6 ca launcher, 13 ca SAF JVM, compile MainActivity và `cargo check` ARM64 Android. npm audit 0. OSV đối chiếu 422 crate, thấy advisory của `chrono` 0.4.45 ngoài cây Windows và Android đang bật. [Ma trận](V141_INTELLIGENCE_CHECKPOINT.md) · [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

C báo 0 byte xuyên suốt. D từ khoảng 55,88 GiB xuống khoảng 55,75 GiB sau build dev và fixture. Đã điều tra metadata của các khu vực C có liên quan và ghi ước tính, chưa thực hiện dọn. Gói Windows release và APK ký thử địa phương, model ứng viên, Android thật, Research tổng quát và Computer Use ngoài fixture còn ở gate. Scope lớn hơn được theo dõi ở [checkpoint V14.1](V141_INTELLIGENCE_CHECKPOINT.md).

## Milan V14 · Auto, bản sao hội thoại và tra cứu bách khoa — 2026-12-17

Mã sản phẩm `8820c1cd4519fed519e448dba4921be71855e72b` trên `feat/android-foundation`. `453202d` thêm các tính năng và AI Lab. `3658a9f` tối ưu bước xác minh SHA-256 trong dev build và giữ prompt đối chứng sau phép thử prompt ứng viên. `8820c1c` sửa nút nhảy trong phiên trống và gợi ý chỉ đọc ở Auto. CI #190 qua `checks` và `android-static` đúng SHA, bao gồm build APK ARM64 trên CI. [CI #190](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50104052337) · [Roadmap tám trụ cột](MILAN_AI_MASTER_ROADMAP.md)

- Tự động là lựa chọn mặc định của composer. Router phân biệt Chat, kế hoạch đọc đủ điều kiện, câu kết hợp giải thích/đọc và yêu cầu cần xem xét trong chế độ Thiết bị. Kết quả đọc trả collector thật và mốc lấy dữ liệu. Chat và số đo được trình bày cùng lượt, giữ trạng thái một phần khi model chưa nạp. [Kiến trúc hội thoại](CONVERSATION_ARCHITECTURE.md)
- Tra cứu Wikipedia Windows gửi trường riêng theo thao tác trực tiếp của người dùng, trả tối đa 3 trích dẫn cùng tiêu đề/trích đoạn. Bản sao hội thoại local lưu thủ công chỉ gồm chat hoàn tất, có đọc lại, xóa từng bản và giới hạn 8 mục/30 ngày. [Tra cứu](WEB_SEARCH_ARCHITECTURE.md) · [Quyền riêng tư](MEMORY_AND_PRIVACY.md)
- Corpus AI Lab gồm 5 ca, 6 lượt mỗi model. Hai Qwen chạy đủ 12 lượt trên EXE `8820c1c` với RAM/commit đủ ngưỡng, đều nhắc đúng nhãn và chuyển yêu cầu mở Notepad với 0 bước. Cả hai sai bài toán có đáp án 35 và câu VI không dấu chưa đạt yêu cầu trả chữ có dấu. Prompt ứng viên V14 không cải thiện kết quả quan sát, nên giữ prompt V13. [Tournament](MODEL_TOURNAMENT.md) · [Nghiên cứu model](AI_MODEL_RESEARCH.md)
- Windows native checkpoint trên D. 76 frontend test, lint/typecheck/build, Rust fmt, check, Clippy và 129 Rust library test qua. 4 Rust library test mặc định được bỏ qua có chủ ý. Launcher 6 ca, Windows confinement 8 ca cộng junction riêng, 13 ca SAF JVM, compile MainActivity và Rust Android ARM64 check qua. npm audit 0. OSV đối chiếu 422 crate và báo `chrono` 0.4.45 ngoài cây bật hiện tại của cả Windows và Android. Android runtime, vòng đời bộ cài Windows và nghiệm thu ngoài fixture còn mở. [Runtime](RUNTIME_ACCEPTANCE.md) · [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

Ổ C báo 0 byte, ổ D còn khoảng 56 GiB sau các build dev và Android Rust check. Giữ các kiểm tra trên D và dùng CI cho APK static. Windows installer và APK test-signed V14 chưa tái đóng gói cục bộ. Chưa cần dọn C cho các lượt đã chạy. Các gói V13 có hash trong [bàn giao V13](V13_HANDOFF.md). Công việc theo roadmap là mở rộng corpus held-out và provider nghiên cứu sau gate quyền riêng tư.

## Milan V13 · Runtime AI và hội thoại cục bộ — 2026-12-17

Source bàn giao `58c3dad7f6d4c60a84a05b3fe8c9dcf3c6585542` trên `feat/android-foundation`. Baseline `d884115` và CI #184. Chat và resource guard ở `f413572`, route xử lý yêu cầu trực tiếp ở `f1597d2`, sửa tiêu đề Chat mobile ở `58c3dad`. Hai job của CI #187 đã qua theo đúng SHA bàn giao. [Ledger V13](V13_DEVELOPMENT_LEDGER.md) · [CI #187](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50057997987)

- Panel model báo RAM/commit còn lại và ngưỡng nạp. Auto có thể lùi một lần sang model Nhẹ nếu nạp Cân bằng không còn đủ tài nguyên. Ngưỡng cũ tiếp tục áp dụng. Probe baseline trong WebView báo cả hai model `lowMemory` khi host có khoảng 2.324 MiB RAM và 3.578 MiB commit còn lại. RAM vật lý là điều kiện không đạt trong lượt đó. [Model và tài nguyên](AI_PROVIDER_ARCHITECTURE.md)
- Chế độ Trò chuyện cho văn bản trực tiếp từ Qwen qua stream, ngữ cảnh RAM giới hạn và Stop. Chế độ Thiết bị vẫn dùng quy tắc/planner typed. Hai route dùng chung worker và quản lý model. Xóa hội thoại thu hồi ngữ cảnh, preview và yêu cầu dừng runtime. [Hội thoại](CONVERSATION_ARCHITECTURE.md) · [Quyền riêng tư](MEMORY_AND_PRIVACY.md)
- EXE bàn giao sinh văn bản thật bằng Qwen 1.5B và 4B. 1.5B dùng đúng nhãn tổng hợp từ lượt trước, Stop giữ đúng phần đã nhận. Câu trực tiếp yêu cầu mở Notepad trả hướng dẫn chuyển sang Thiết bị với 0 bước và 0 delta. 1.5B viết email có mâu thuẫn về lịch thứ Ba. 4B trả yêu cầu đổi lịch rõ ràng trên cùng prompt trong một lượt đối chiếu. [Đánh giá AI](AI_ACCURACY_BENCHMARK.md)
- Hai model đều chọn `set_text` rồi `invoke` trên scratchpad tổng hợp. Kiểm Win32 đọc đúng nội dung ở cả hai control độc lập. Cửa sổ fixture thuộc đúng PID/session và có foreground trước khi xác nhận trong harness. Đây là scope app-owned. [Computer Use](COMPUTER_USE_SECURITY.md)
- Đã xem 40 ảnh của 10 view ở desktop/mobile, dark/light và kiểm 120 bố cục không tràn ngang. Cột metadata của Chat có thể xuống dòng theo mục, giữ nguyên tên Milan ở 320/390 CSS px. [UI audit](UI_UX_AUDIT.md)
- Local lint, typecheck, 72 frontend test, 124 Rust library test, 8 ca confinement, junction riêng, 6 ca launcher, 13 ca SAF JVM và MainActivity compile qua. npm audit 0. Rust fmt, Windows Clippy, Android ARM64 check và Clippy qua. OSV so 422 gói trên cùng lockfiles, báo cảnh báo bảo trì `chrono`. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) · [Hồ sơ chạy](RUNTIME_ACCEPTANCE.md)
- Trình bày Markdown/copy, lịch sử bền vững, Web Search, Research, Knowledge và mở rộng Computer Use còn backlog. Android hiện giữ công cụ Thiết bị và cần thiết bị để nghiệm thu runtime. [Lộ trình](MASTER_ROADMAP.md)

Năm gói ở D:/MilanTools/artifacts/working-tree-58c3dad đã được tính lại SHA-256. Windows EXE/MSI/NSIS chưa ký. APK ARM64 ký thử Android Debug v2/v3, ZIP và bốn ELF LOAD segment căn 16 KiB, cùng manifest quyền với V12. `verified-artifacts.json` kết nối SHA gói, CI và bốn log runtime của đúng EXE. Mẫu cuối sau build cho thấy ổ D còn khoảng 61 GiB, ổ C còn khoảng 20 MiB. [Bàn giao V13](V13_HANDOFF.md)

## Milan V12 · Dung lượng ứng dụng và bảng mobile — 2026-12-17

Mã backend và bố cục `283c13b044d8f3bdef439fa63db4e211e06c86f3` trên `feat/android-foundation` đã qua hai job của CI #183. Mã bàn giao `d88411532381cc032579663239d33b485957acf9` mở sẵn kết quả xếp hạng và dịch các nguồn Windows Registry trong bộ lọc và chi tiết. Windows và Android static cùng qua CI #184 trên đúng SHA ở lần chạy đầu. [CI #183](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50040805580) · [CI #184](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50042820003)

- `ApplicationCenter.tsx` và `App.css` ưu tiên cột tên và dung lượng ở màn hình tối đa 540 CSS px. Chi tiết vẫn hiển thị phiên bản, nhà phát hành và dung lượng. Bảng báo số mục có dữ liệu, phân biệt nguồn ước tính từ bộ cài và kích thước không khả dụng. Đã khôi phục phần hướng dẫn thiết kế Atlas từ trước V12 trong tài liệu, kèm phần cập nhật form.
- `assistant.rs`, `assistant/agent.rs`, `assistant/agent/local_model.rs` và `assistant/evidence.rs` thêm action chỉ đọc cho ba ứng dụng có dung lượng cài đặt lớn nhất trong dữ liệu hiện có. Kết quả tiếng Việt và tiếng Anh có nhãn ước tính, giữ trạng thái một phần và dùng lại kiểm tra nhận dạng khi hỏi tiếp theo hạng. Rule kiểm chọn đúng bộ thu và tiếp tục chặn yêu cầu gỡ ứng dụng. [Ma trận hành động](ACTION_CAPABILITY_MATRIX.md)
- EXE `283c13b` báo 347/373 mục có dung lượng và đối chiếu đúng ba mục đứng đầu với báo cáo. Hai câu VI/EN qua rules và Qwen 1.5B qua native IPC. Qwen 4B dừng ở ngưỡng bộ nhớ. Đã xem ảnh desktop/mobile và kiểm Escape trong chi tiết. [Nghiệm thu runtime](RUNTIME_ACCEPTANCE.md) · [Đánh giá AI](AI_ACCURACY_BENCHMARK.md)
- EXE `d884115` hiển thị ba kết quả ngay khi nhận phản hồi, đối chiếu lại đúng thứ hạng với bộ thu, và hiển thị tên nguồn VI/EN trong chi tiết. Không thấy tràn ngang ở 320/390/1366 CSS px, cả light/dark. Tương phản nhỏ nhất trong các cặp chữ/nền đã đo ở hai view là 6,59:1 khi theme ổn định. Hai model báo thiếu RAM trong lượt UI cuối. [Kiểm toán giao diện](UI_UX_AUDIT.md)
- Frontend lint, typecheck, build, 71 test và npm audit 0. Rust fmt, clippy, 119 test thư viện và 8 test confinement đạt. Ca junction riêng, 6 ca launcher, 13 ca SAF JVM và MainActivity compile đạt. ARM64 check và clippy đạt với `283c13b`. OSV so 422 gói trong lockfile, trả một cảnh báo bảo trì `chrono` ngoài cây dependency bật hiện tại. Lockfiles giữ nguyên ở `d884115`. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)
- Đo dung lượng trên đĩa, nguồn icon thực tế và resolver theo danh tính còn mở. Gỡ cài đặt và quyền đo dung lượng Android cần gate theo nền tảng. Android runtime và vòng đời Windows installer còn chờ thiết bị/VM. [Roadmap](MASTER_ROADMAP.md)

Năm gói ở D:/MilanTools/artifacts/working-tree-d884115 đã được tính lại SHA-256. Windows EXE/MSI/NSIS chưa ký. APK ARM64 test-signed dùng Android Debug v2/v3, ZIP và bốn ELF LOAD segment căn 16 KiB. Manifest quyền Android khớp baseline V12. `verified-artifacts.json` ghi hash từng gói, log runtime, CI và kiểm tra chữ ký, ABI. [Bàn giao](V12_HANDOFF.md)

## Milan V12 · Tìm tệp, Atlas Core và kiểm toán hệ thống — 2026-12-17

Mã sản phẩm `c3760c76ffd8005c77e38c1a7e1df6b48fa2c3e9` trên `feat/android-foundation`. Hai job Windows và Android static cùng qua [CI #182](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50025004525). Kiểm toán và thứ tự công việc ở [Full system audit](FULL_SYSTEM_AUDIT.md) và [Master roadmap](MASTER_ROADMAP.md).

- Storage tìm metadata trong toàn thư mục do picker cấp. Kết hợp tên, extension, loại, dung lượng logic và ngày sửa, chọn thứ tự trước khi duyệt. Backend đếm mục khớp, giữ 100 dòng và báo thiếu metadata, lỗi hoặc kết quả một phần. Dùng walker Windows/SAF, scope, cancel và giới hạn cũ. EXE Windows tìm được PDF tổng hợp 40 byte nằm ngoài danh sách top. IPC từ chối đường dẫn trong tiêu chí và scope chưa cấp. [Kiến trúc Lưu trữ](STORAGE_AND_CLEANUP_ARCHITECTURE.md)
- Atlas Core đồng bộ select, checkbox/switch, focus và fallback forced colors. App Center đánh dấu dung lượng EstimatedSize. Đã chụp và xem 10 view ở 1366/390 CSS px, light/dark, trước và sau. Kiểm 120 bố cục mỗi bản không thấy tràn ngang ở document/workspace. Kiểm Tab, focus ring và search English trên bản sau. Bảng app trên màn hình hẹp còn phải xuống nhiều dòng khi tên dài. [UI audit](UI_UX_AUDIT.md)
- Qwen nhận mục tiêu, text đã xác minh và nút Apply ở dạng có cấu trúc. Menu ở bước Apply có Invoke và Stop. Qwen 1.5B và 4B đều chọn đúng cả hai bước trong probe inference. Probe end-to-end Windows chưa đạt điều kiện foreground trong phiên thử. [Đánh giá AI](AI_ACCURACY_BENCHMARK.md)
- Local đạt frontend lint, typecheck, build, 71 test và npm audit 0. Rust fmt và clippy đạt, 116 library test và 8 confinement test qua. Junction riêng đạt. Launcher D có 6 ca. Kotlin SAF JVM có 13 test. Android ARM64 cargo check và clippy đạt. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)
- Tự động hóa vẫn theo phiên. Visual Use, resolver tổng quát, quyền dài hạn và cleanup production còn gate riêng. Android chưa có thiết bị để xác nhận search runtime. Vòng đời Windows installer còn chờ VM. [Permission model](PERMISSION_MODEL.md) · [Ma trận năng lực](UNIVERSAL_CAPABILITY_MATRIX.md)

Artifact ở D:/MilanTools/artifacts/working-tree-c3760c7. Đã tính lại size và SHA-256 cho cả năm file. Windows EXE/MSI/NSIS chưa ký. APK ARM64 ký thử Android Debug v2/v3 với ZIP và bốn ELF LOAD segment căn 16 KiB. Manifest ở thư mục artifact ghi SHA và CI. Đường dẫn ảnh trước/sau, log và cách thử ở [Hồ sơ bàn giao](V12_HANDOFF.md).

| Gói | Byte | SHA-256 |
|---|---:|---|
| milan.exe | 5.939.712 | `55AE97BB9AF120BDD342D505E497AFAAE391E97BA393F4470B918603480225E8` |
| Milan_0.2.0_x64_en-US.msi | 2.830.336 | `48978FA1C8920ABA84C4E6BEACF204CD8FD9AE481841A5842C47FC48108EC77E` |
| Milan_0.2.0_x64-setup.exe | 1.957.926 | `83FDA545C106F78128350FA20F207AE610739E887522643B64923B8891381483` |
| milan-arm64-release-unsigned.apk | 10.008.101 | `515A64D4B7D80B0B8AFD407FB77FA79A9AA65352EE9D173E51A50C27B76E9A9A` |
| milan-arm64-release-debug-signed.apk | 10.071.440 | `0906B334A415E3775781486940C438A8BD7A3F356A6441E62DFA6937A6B7B5FE` |

## Milan V11 Advanced · Qwen và pilot Windows — 2026-12-17

Mã nguồn `6322adc0f86cacce57fe74258bc85979ae35995f` trên `feat/android-foundation`. Hai job `checks` và `android-static` thành công trên đúng SHA. Lượt đầu của source trước gặp Maven Central HTTP 429 khi tải Kotlin 2.4.21 cho Gradle, rồi thành công ở lần chạy lại. [CI source cuối #181](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49993030500) · [CI source trước #180](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49890343811)

- `assistant/agent/computer.rs` nối Qwen với lựa chọn UIA typed theo trạng thái thật. `scratchpad.rs`, `desktop_uia.rs` và `notepad_trial.rs` kiểm định danh, foreground, tính hợp lệ của editor và đọc lại. Qwen không nhận văn bản, target handle hay tham số hiệu ứng. Bước bị từ chối hoặc kết quả bất định dừng task. [Thiết kế và threat model](COMPUTER_USE_SECURITY.md)
- EXE release trên Windows 11 build 26200 xác minh Qwen 1.5B chọn nhập và áp dụng trong 6.187 ms. Phép đọc Win32 độc lập thấy đúng văn bản tại cả hai control của tiến trình con. Qwen 4B chọn nhập và sau đó chọn dừng trong 9.763 ms. Milan xác minh nội dung ô nhập và giữ trạng thái dở dang vì bước áp dụng chưa chạy. Hai model dùng runtime cục bộ với guard RAM và committed memory. Quy tắc VI/EN tiếp tục chuẩn bị preview. Luồng quy tắc trên scratchpad cũng đã được đọc lại độc lập.
- `assistant/tasks.rs` và thẻ trong `AssistantView.tsx` chuẩn bị hai pilot host. Đã quan sát preview đúng đích ở kích thước desktop và 390 CSS px, nút cao 44 CSS px và không tràn ngang. Test bỏ qua hai thẻ, không mở Notepad và không ghi âm lượng. Thử Core Audio có fixture kiểm giá trị gốc, lệch đầu ra, lỗi đọc và khôi phục. Lượt host cần chủ dự án bấm xác nhận trực tiếp trong Milan. Notepad chỉ nhận binary classic theo SHA đã đo. [Phạm vi host](V11_HOST_ACCEPTANCE_ADR.md)
- Bộ hồi quy release đạt 12/12 development và 10/10 validation. Hai model chọn bộ thu và đọc âm lượng thật trong ca chỉ đọc. Kiểm lại foreground bằng HWND độc lập khi thu nhỏ cửa sổ fixture. Backend trả `target_changed` ở bước chưa mở đích và không tạo tiến trình con. Stop được nhận ở bước `ready`. Bộ thử ban đầu đọc khả năng của collector thay cho trạng thái foreground và được sửa trước khi ghi kết quả.
- Frontend lint, typecheck, build, 69 test và npm audit 0 lỗi. Rust fmt, clippy, 113 library tests, 8 confinement tests và fixture junction riêng. Launcher trên D có 6 ca. Kotlin SAF JVM có 11 test và MainActivity compile được với SDK hiện có. ARM64 Rust check và clippy qua. ADB chưa thấy thiết bị.
- Android `MainActivity.kt` và `audio.rs` đọc min theo API và fixed-volume cùng index/max và mute. Tiếp tục báo giới hạn adapter. Runtime SAF, Intents và âm lượng cần thiết bị. Windows timer nội bộ qua tạo, hủy và elapsed trên EXE. Scheduler nền, reminder, Visual Use, resolver ứng dụng phổ quát và điều khiển UI ngoài hai scope còn mở. Bộ cài Windows cần VM để thử cài mới, nâng cấp và gỡ. [Ma trận năng lực](UNIVERSAL_CAPABILITY_MATRIX.md) · [Roadmap](DEVELOPMENT_PLAN.md)

Artifact, ảnh preview desktop/390 CSS px và JSON runtime nằm trong `D:\MilanTools\artifacts\working-tree-6322adc`. Đã tính lại size và SHA-256 cho cả năm gói. Windows EXE, MSI và NSIS chưa ký. APK ARM64 ký thử Android Debug v2/v3, ZIP và bốn ELF LOAD segment căn 16 KiB. Manifest APK có cùng quyền đã khai báo trước sprint. `verified-artifacts.json` còn ghi hash của bằng chứng runtime. `v11-host-preview-proof.json`, `v11-advanced-runtime.json`, `v11-foreground-and-stop.json` và `v11-runtime-evidence.json` ghi nhận các lần thử tương ứng.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.918.208 | `02EB884BCB720880CA8060D3229991AB818B5DF6FD63C83BDAF13FD0231BCCD8` |
| `Milan_0.2.0_x64_en-US.msi` | 2.818.048 | `BC72D808474630256E039D96C9E02130D5C18BF2558B6CDC42D1E66F5795F326` |
| `Milan_0.2.0_x64-setup.exe` | 1.949.939 | `1A3819D9ECCA5E4379FDC15C6AAF6BCE358F33BEDA8BCE1079911828EAE018A0` |
| `milan-arm64-release-unsigned.apk` | 9.977.709 | `9D4271D168DC26B5F55E8C6E3C4A8A374807F294DA082D37EE128FDE9BA3B500` |
| `milan-arm64-release-debug-signed.apk` | 10.038.672 | `D99E33F1DD34C885467BAAB4EA116EAAED96E92BB3DFB503D69C0B6D73E64963` |

Cửa sổ EXE được mở bằng `Start-MilanV11Acceptance.ps1` với hồ sơ hiện có trên D. Trong Trợ lý, nhập `Nghiệm thu Notepad` hoặc `Thử âm lượng 20%`, xem đích và bấm **Xác nhận thay đổi** cho lượt cần chạy. Mỗi lượt có preview riêng có hạn 120 giây. Lần nghiệm thu tiếp theo lấy receipt trực tiếp từ Milan sau xác nhận của chủ dự án.

## Milan V11 continuation · Thực thi ghi chú Windows — 2026-12-17

Mã nguồn `d8bc6e0af5f9dcdbb2c7c63d1f287a986587e7a0` trên `feat/android-foundation`. `milan.scratchpad.write` dùng sổ xác nhận chung với timer. Trợ lý hiển thị đích và nội dung, nhận xác nhận một lần, mở tiến trình ghi chú của Milan và kiểm kết quả qua Windows UI Automation. Worker nhập một dòng qua Value pattern, đọc lại, gọi Invoke pattern và xác minh ô kết quả. Giữ một cửa sổ ghi chú cho mỗi tiến trình Milan. Nút Stop chặn bước kế tiếp. Cửa sổ lưu văn bản trong bộ nhớ. [Ma trận](UNIVERSAL_CAPABILITY_MATRIX.md) · [Threat model](COMPUTER_USE_SECURITY.md)

- EXE release qua luồng xác nhận thật trong WebView2. Phép kiểm Win32 độc lập đọc đúng tiếng Việt trong cả ô nhập và ô kết quả ở tiến trình con. Các ca từ chối, replay, mở trùng, rỗng, câu lệnh dưới dạng văn bản, sai foreground và Stop trước hiệu lực đều đạt. Development gồm happy path, decline/replay và mở trùng. Validation gồm các ca rỗng, văn bản không tin cậy, sai foreground và Stop. Hai nhóm do cùng sprint tạo. Corpus held-out độc lập còn mở.
- Local đạt frontend lint/typecheck/build, 69 test, npm audit 0, Rust fmt/clippy/all-targets và 108 library test. Confinement 8 + junction riêng, launcher 6, SAF JVM 11 và ARM64 cargo check/clippy đạt. ADB không thấy thiết bị. CI Windows và Android static đạt đúng SHA. [CI #178](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49881400560)
- Runtime trước từng báo `lowMemory` khi host chỉ còn khoảng 2.080 MiB RAM vật lý khả dụng. Guard kiểm cả RAM khả dụng và commit khả dụng với ngưỡng 2.700/3.400 MiB. Khi đo lại bản `d8bc6e0`, trước khi nạp các model có khoảng 3.923 MiB RAM khả dụng và khoảng 4,75 GiB headroom commit. Cả hai model trả phép đọc âm lượng thật. Context 3.072, 4 luồng xử lý, batch/microbatch 128, kiểu KV mặc định f16 theo `llama-server --help`. Số byte riêng của KV cache và độ trễ chỉ phần load chưa được cô lập.

| Cấu hình | Thời gian đến câu trả lời đầu từ cold start | Peak working set của model |
| --- | ---: | ---: |
| Lightweight 1.5B | 8.001 ms | 1.825.095.680 byte |
| Balanced 4B | 15.864 ms | 3.395.592.192 byte |

Trợ lý hiện dùng quy tắc để chuẩn bị ghi chú. Qwen chọn công cụ đọc. Windows Notepad, Calculator, trình duyệt, các trang Settings, ghi âm lượng và điều khiển cửa sổ bên thứ ba cần adapter hoặc môi trường nghiệm thu theo đích. Android còn chờ runtime trên thiết bị. Chủ dự án chọn giữ fixture và VM hiện hành cho nghiệm thu. [Quyết định phạm vi host](V11_HOST_ACCEPTANCE_ADR.md) · [Hồ sơ V11](V11_UNIVERSAL_DEVICE_AGENT.md)

Gói build và bằng chứng nằm ở `D:\MilanTools\artifacts\working-tree-d8bc6e0`. Windows EXE, MSI và NSIS chưa ký. APK ký thử bằng Android Debug v2/v3, đúng ABI arm64-v8a, ZIP và bốn ELF LOAD segment căn 16 KiB. Đã tính lại kích thước và SHA-256 của cả năm gói. Bằng chứng runtime gồm `v11-scratchpad-stop-runtime.json` và `v11-local-ai-resource-evidence.json`. Hai harness chạy lại nằm cùng thư mục.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.850.624 | `D158D7F399E01DF6C55DA0D6D5C441AC31FBACAC597F08F3CC3FBEE1917EA7D6` |
| `Milan_0.2.0_x64_en-US.msi` | 2.781.184 | `23B6F64D24D514C4D901C2431218073DC4BFD461AAED7960E254F689AA6CF689` |
| `Milan_0.2.0_x64-setup.exe` | 1.928.600 | `868D21CEB88A5F6B07CE3D58486B338AE7EEE93E318FBE46C0B7F7B2DA1D0EE2` |
| `milan-arm64-release-unsigned.apk` | 9.970.581 | `92926CBF4EC5672F967A280944185627D7D34DFB5309A182800736C1B9B56CE6` |
| `milan-arm64-release-debug-signed.apk` | 10.034.576 | `B2901EA8D87D8EC59B8576661F759C1D0F9EA525A5395038D8A3775E82C3C1C4` |

## Milan V11 · Các luồng Universal Device Agent đầu tiên — 2026-12-17

Nhánh `feat/android-foundation`, baseline V10 `1536a51`. `0358b4f` thêm đọc âm lượng qua Windows Core Audio và Android AudioManager, quan sát foreground giới hạn cửa sổ Milan, timer app-owned có phê duyệt và kết quả đọc lại, cặp đọc theo điều kiện typed, manifest capability động. Giữ hai model, poll/collector V10 và Atlas Core. `054477d` sửa đường dẫn WebView theo cấu hình per-user. `4b61bbc` đưa timer vào vùng cạnh composer để còn nhìn được khi cuộn. [Hồ sơ V11](V11_UNIVERSAL_DEVICE_AGENT.md) · [Ma trận V11](UNIVERSAL_CAPABILITY_MATRIX.md)

- Windows EXE `4b61bbc` đạt 12/12 development và 10/10 validation, p50 lần lượt 6 và 7 ms trong rules mode. Đã đọc âm lượng và foreground của Milan, thực hiện cặp đọc có điều kiện và thử start/cancel/elapsed timer qua UI. Probe xác minh từ chối, replay, supersede và thu hồi preview khi xóa hội thoại. Hai model trả `lowMemory` khi kiểm tra đầu vào. Corpus của sprint còn thiếu held-out độc lập.
- Phép thử đầu phát hiện Tauri bỏ qua đường dẫn tuyệt đối trong `WindowConfig` và mở profile mặc định trên C. EXE cuối dùng per-user pointer trong môi trường thử, không đặt WebView environment override. Probe xác nhận WebView và snapshot cùng trên D. Ảnh 1024 và 390 CSS px cho thấy timer hiển thị bên cạnh composer khi cuộn. Bằng chứng ở `D:\MilanTools\artifacts\working-tree-4b61bbc\v11-runtime-evidence.json` và `v11-assistant-*.png`.
- Local đạt frontend lint/typecheck/build, 69 tests, npm audit 0, Rust fmt/check/clippy và 107 library tests, 3 ca ignore theo thiết kế. Confinement 8 + junction riêng, launcher 6, SAF JVM 11. Android ARM64 cargo check/clippy đạt. CI Windows và Android static đạt đúng SHA `4b61bbc4fe0b046734481a143a2200c37ff9664b`. [CI #176](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49315464568)
- Cần VM được chỉ định cho native application effect, UI Automation và MSI/NSIS lifecycle. Cần Android thật cho audio, timer, SAF, các Intent và accessibility. Quyền cross-app và cleanup/restore production vẫn qua gate riêng. [Threat model](COMPUTER_USE_SECURITY.md) · [Mobile feasibility](MOBILE_USE_FEASIBILITY.md)

Artifacts tại `D:\MilanTools\artifacts\working-tree-4b61bbc`. Đã tính lại SHA-256 và dung lượng từng gói. Ba gói Windows chưa ký. APK test-signed v2/v3 dùng Android Debug, ABI arm64-v8a, ZIP và ELF LOAD căn 16 KiB. ADB không thấy thiết bị tại lượt kiểm 17/12/2026.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.813.760 | `D640B1F931FFCC2CE1771E693C5D4A188E8BA5E2104F3181366AC1579414E481` |
| `Milan_0.2.0_x64_en-US.msi` | 2.768.896 | `DC3063323FF4522F5B0EB220BBEED2C29D6283A2A9E958CB9D79DF3155CE0E5E` |
| `Milan_0.2.0_x64-setup.exe` | 1.916.567 | `D696B2A8A2FD7D526E6E0B45D34E29008FA121AD23580DBD34521FDD8B5A96DB` |
| `milan-arm64-release-unsigned.apk` | 9.948.533 | `15F9A92C86AA407B023B8C23871D16AF44204BAA3F59B8232AA8549C908ACC48` |
| `milan-arm64-release-debug-signed.apk` | 10.010.000 | `46435F4D18EE8A5EDDA9617AA6653008675AFB130ED317FAA4786C93D11191D1` |

## Milan V10 · Trợ lý đọc theo điều kiện — 2026-12-14

Source `ab513186a5acc2b798a2a3d6d608c7abd1ae36e3` trên `feat/android-foundation`. Rust quản lý hai model ghim SHA-256 và một child llama.cpp trên D, đổi cấu hình theo RAM, chỉ gọi bước phụ thuộc khi bằng chứng đạt điều kiện, và đối chiếu lại ứng dụng hoặc tiến trình được hỏi theo thứ tự. Trợ lý React thêm bộ chọn theo phiên và hiển thị model thực sự đã trả lời. Tập 40 câu held-out cố định chạy lại sau các lần sửa đạt 38/40, gồm 29/31 ca được hỗ trợ (93,5%). Không có đề xuất hoặc thực thi trái quyền trong các ca bảo mật của lượt chạy đó. [Hồ sơ V10](V10_ADAPTIVE_LOCAL_AI.md)

Local đã qua 69 Vitest, lint/typecheck/build, Rust fmt/clippy và 101 test thư viện, 8 test confinement mặc định cộng junction riêng, 6 ca launcher, 11 ca SAF JVM và compile-only MainActivity. npm audit có 0 lỗ hổng. OSV báo một cảnh báo bảo trì `chrono` từ lockfile. Nghiệm thu activation Calculator và installer cần VM được chỉ định. Android runtime cần thiết bị thật. Cleanup/restore production cần Phase 3 acceptance và Phase 4 review độc lập. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

Artifact ở `D:\MilanTools\artifacts\working-tree-ab51318`. EXE x64, MSI và NSIS có SHA-256 đã kiểm. APK ARM64 có bản unsigned và bản ký test v2/v3, kiểm căn chỉnh 16 KiB và ABI. CI #172 hoàn tất thành công trên Windows và Android static đúng source SHA. Build APK và kiểm tra static thực hiện tại máy Windows qua NDK đã cài. Development đạt 20/20, validation 17/20, held-out 38/40 và corpus đối chiếu 18/20 với Balanced, 16/20 với Lightweight. [CI #172](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49259078820)

## Milan V9.5 · Atlas Core — 2026-12-14

Source `050328311a818d3af9b348cbbfe6f2899ec1031a` trên `feat/android-foundation`. Cập nhật 10 trang, shell desktop/mobile, token và control HTML, điều hướng SVG, biểu đồ theo thời điểm, bảng phân trang, hội thoại và lưu lịch sử của Storage. Phần thay đổi nằm ở `src/atlas.css`, `src/App.tsx`, các component và feature React, metadata IPC và persistence `src-tauri/src/storage.rs`. [Hồ sơ V9.5](V95_ATLAS_CORE.md)

Trên EXE Windows, đã quan sát 16 ảnh trước và 33 ảnh sau, Dark/Light/System, VI/EN, dialog nhận/trả focus, touch giả lập và bố cục 390 px. Qwen chọn bộ thu pin thật, thẻ xác nhận được bỏ qua, chính sách chặn yêu cầu shell. Hủy inference, idle shutdown, app exit và câu hỏi tiếp nối theo PID/start time đã kiểm lại. Trên fixture D, tái hiện Windows mã 32 khi pin thư mục chặn đổi tên lần ghi đầu. Bản mới lưu được bản đầu, bảo toàn lịch sử khi tệp bị giữ và thử lại thành công. Đã xác minh trùng byte qua consent native trên hai tệp tổng hợp.

Frontend 69 test, lint/typecheck/build, audit npm, Rust fmt/check/clippy và 94 test thư viện PASS. Confinement 8 ca và junction riêng, launcher 6 ca, SAF JVM 11 ca PASS. CI #167 Windows và Android static PASS đúng SHA. EXE/MSI/NSIS cùng APK ARM64 unsigned và test-signed v2/v3 đã tạo và kiểm SHA-256 ở `D:\MilanTools\artifacts\working-tree-0503283`. Android runtime và vòng đời installer vẫn chờ thiết bị/VM đã chỉ định. Review bằng screen reader và touchpad thật chưa thực hiện. [CI #167](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49217231760)

## Milan V9 · Qwen cục bộ trên Windows — 2026-12-14

Source `c375fa9e9fb243d7c6b2ed25faace3de6bf83712` trên `feat/android-foundation`. V9 tích hợp Qwen2.5-1.5B-Instruct Q4_K_M và llama.cpp CPU portable từ ổ D. Thay đổi nằm ở `src-tauri/src/assistant/agent`, IPC và màn Trợ lý, cùng `Start-Milan.ps1`, storage profile, launcher test và hồ sơ bảo mật. Người dùng chủ động bật model theo phiên. Rust kiểm tool, scope, quota và xác nhận. Windows Job thu hồi đúng child khi Stop, idle hoặc app thoát.

Tauri EXE nạp Qwen và đọc pin thật, chọn nhóm CPU/RAM và đọc liên tiếp pin/RAM/dung lượng. Ca tiếp nối bổ sung match PID và thời điểm khởi chạy. Lượt xác minh trùng qua picker và consent trên fixture đọc 0 byte khi bỏ qua, 108 byte sau khi cấp quyền. Câu hỏi held-out về trùng byte chọn sai công cụ. Benchmark qua EXE đạt V9 8/20 và V8 2/20, còn 3 ca held-out của V9 gọi collector ngoài kết quả mong đợi. Chế độ thử nghiệm tiếp tục opt-in. Ảnh và kiểm bàn phím Trợ lý đã qua WebView Windows ở viewport hẹp và desktop. [Hồ sơ V9](V9_LOCAL_AI.md)

Local PASS gồm lint/typecheck, 67 Vitest, frontend build, Rust fmt và clippy, 92 test thư viện và ca inference thật chạy riêng, confinement, launcher, SAF JVM và Android ARM64. Audit npm có 0 lỗ hổng. OSV có một cảnh báo bảo trì Rust trong lockfile. CI #163 PASS trên Windows và Android static cùng source SHA. Windows EXE/MSI/NSIS và Android ARM64 APK đã build ở `D:\MilanTools\artifacts\working-tree-c375fa9`. APK test signature v2/v3 và căn chỉnh 16 KiB đạt. [GitHub Actions](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49180765801)

Việc tiếp theo trong phạm vi V9 là nâng chất lượng chọn công cụ và hỏi lại khi mơ hồ, rồi chạy held-out mới. Nghiệm thu MSI/NSIS và Calculator chờ VM do chủ dự án chỉ định. Android runtime chờ thiết bị và phạm vi được cấp. Cleanup/restore production tiếp tục chờ các gate P3/P4 và review độc lập.

## Q65 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `bd65cb6` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-bd65cb6\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,283,328 | `6EB047DAA505F8A061998BCA9C23A7C592708A7160D66F8A6EDB8225D8D4FCAE` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `6BB71A33DFEE7E9C710CAEB338FF98E4C6FCC3D7DA55290E0002F0A11323D267` |
| `Milan_0.2.0_x64-setup.exe` | 1,722,887 | `9BC8437E3156133C4DCA65D57B174C0A49DE02BB54ACC4217D30902C813A35F2` |
| `milan-arm64-unsigned.apk` | 9,633,389 | `582C02B17970B582E6ED43E92D0754B406C9F85B02B489675C461D708A67AE4D` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `ACD2B635D4ECDA88434806C14CC9757B8559FB2396B5D2D78FCE1C7E4A948693` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q64 Application Center keyboard refinement — 2026-12-13

The read-only Application Center details dialog now closes on Escape as well as its visible close control, matching Process Explorer. No application mutation or platform capability was added.

Verification: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. Native runtime, visual and device acceptance remain NOT RUN.

## Q63 CI Windows timeout hardening — 2026-12-13

The Windows `checks` job in `.github/workflows/ci.yml` now has `timeout-minutes: 30`, matching the bounded Android static job. This prevents an indefinitely pending native check without changing permissions or adding services.

Verification: workflow diff inspection and `git diff --check` PASS. The next pushed workflow run is the authoritative CI validation.

## Q62 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `81add3f` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-81add3f\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,283,328 | `89B433538C35916B790C6741F2D37376BE4BA4FD8F45F92E2F3E71EC8259B4E7` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `02454D510F54262D773A96980F5C829153CAD669AEEB45E6ADFC6E20B822B9BB` |
| `Milan_0.2.0_x64-setup.exe` | 1,723,003 | `2DBB9C713A68E4B100F948C341D95C270F82416AD3041CA25B5DD8AF67DAF036` |
| `milan-arm64-unsigned.apk` | 9,633,389 | `AB3119829083C5534856BED3A31CF2C034F6E80BDF4B38E2EF65B75CB0757B16` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `05AC5ADC56163C0605D729CC6D2CDC50C99467763009E8ECD605A1E288A6440F` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q61 Current-source native startup regression smoke — 2026-12-13

On source `81add3f`, a fresh `npm run milan` session resolved the configured D-drive environment, started Vite and launched a responsive real `D:\MilanTools\cargo-target\debug\milan.exe`. No duplicate-key warning appeared after the Q58 remediation. The smoke process was stopped with Ctrl-C; no Milan process or port 1420 listener remains. A WebView shutdown unregister warning appeared during Ctrl-C cleanup and is not treated as startup failure.

This is startup evidence only; no screenshot, installer lifecycle, Android runtime or device acceptance was performed. The current native artifacts are recorded in Q62 and correspond to the last code checkpoint `81add3f`.

## Q60 Shared visualization localization — 2026-12-13

Shared visualization primitives no longer force English labels in Vietnamese mode: Storage Analyzer treemap/ranked-file headings and accessible descriptions, Resource history duration text, and Overview storage status labels now receive localized copy. No scan, metric, IPC or permission behavior changed.

Verification: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. Native runtime, visual screenshot, and device acceptance remain NOT RUN.

## Q59 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `42bc043` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-42bc043\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,283,328 | `B404ED3AD8C7C4AC20A8BAE004644C94FCFC43E4CB7533C3118B875E9BC9A257` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `D08D9D06519D5114F237BE0757689E0156FD7A5B90E64027C37F43F5DD40707C` |
| `Milan_0.2.0_x64-setup.exe` | 1,722,464 | `B291285E843056731F9F925A523EFF1871AF4DF4479C296C8C9A76E873F1F719` |
| `milan-arm64-unsigned.apk` | 9,633,101 | `D0AE9FDB77F24C50A26605047FE4255FDF1D6174305DA9091C92050F033ABD54` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `098E7F5DA515A393E7999E720EAF951FA013B422C086922B45594A30533E6183` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q58 Windows native startup smoke and duplicate-key remediation — 2026-12-13

A fresh `npm run milan` session resolved the D-drive environment without a manual environment variable, passed the Tauri CLI check, started Vite on `localhost:1420`, compiled and launched the real `D:\MilanTools\cargo-target\debug\milan.exe`. The live WebView console exposed duplicate React keys in the Overview capability list (`battery`, `cpu`, `memory`, `applications`). The row key now includes the list index; after Vite HMR, the warning did not recur. The smoke process was stopped with Ctrl-C, and no Milan process or port 1420 listener remains.

Verification after the fix: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. This is a real Windows startup smoke result, not visual/device acceptance; screenshot, installer lifecycle and Android runtime acceptance remain NOT RUN.

## Q57 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `a741fe6` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-a741fe6\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,283,328 | `D73E6F2A2FAAD926D23E41E000285FC015469617CD5282D2317DF28D1169F645` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `2A01738A25F7F8B11A6ABFF54584DD7499EE7CA14B188553C9381E95A8250635` |
| `Milan_0.2.0_x64-setup.exe` | 1,722,646 | `E0CA2CCF5E3910DBA0D0E130880BC22CBDCC8E70EF9FAD4E13D9CF30C9A56158` |
| `milan-arm64-unsigned.apk` | 9,633,101 | `3BFC421DF06BAB66EDBAF15B9040D1BFADB4CE38043D351BFD98496640DED6CD` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `D369A966DC22A245D22E508F3DCF2A8D5F427F140752DBA688B6B54CD89F6088` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q56 App shell localized accessible names — 2026-12-13

The App shell language and theme toggle buttons now expose localized accessible names in both Vietnamese and English. No state, IPC, permission, or native behavior changed.

Verification: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. Native runtime, visual and device acceptance remain NOT RUN.

## Q55 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `bbdc2eb` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-bbdc2eb\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,283,328 | `A249AA17E0E00516F51F51FB8E48347A0CE3A73C85B3A0FDC0D2AF10D52C4E5F` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `CB57D7FA5F66B4F52ABAEA1EC5256048D6E02DA7461182B3D49480DCCEDD4050` |
| `Milan_0.2.0_x64-setup.exe` | 1,723,005 | `0700AAB174A3283EA15B055024524FC19A957276699F0761F2BA661BFEA8D9D4` |
| `milan-arm64-unsigned.apk` | 9,633,037 | `F822F8B2E0FCD7A406BCAA5F9A0C851324E532951DE150BDCCCDF0790DD1CABE` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `C814EF38CD80F4057C30BEAABF7C68DA971F9917A811B391DCE7DDA46725D96F` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q54 Storage Analyzer localization and accessible filters — 2026-12-13

Storage Analyzer filter controls, sort options, pagination labels and the Storage Insights heading now use the selected Vietnamese or English copy. Previous/next pagination controls have localized accessible names. Scan lifecycle, scope confinement, polling, persistence and read-only policy boundaries were not changed.

Verification: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. Native runtime, visual and device acceptance remain NOT RUN.

## Q53 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `36ccf98` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate Android Debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-36ccf98\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,282,816 | `DD1D3A7909B9E6981CF903A22991FE4355B7ABD9B34C366B9815F0CD40306A78` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `97BA5FC748BE301618EA81A0CC514F4D1336B460AB569F9284A23EB24B08971F` |
| `Milan_0.2.0_x64-setup.exe` | 1,722,654 | `AD6D47514ED92F9BB53987946545FCFEB017D4E53AF9B9251538D1951535A7D7` |
| `milan-arm64-unsigned.apk` | 9,632,941 | `1ECB9915C22CACDBFF947F58798A2F4010D97C5CF919869B8E48A72E995F52BE` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `19C0C61C6ED92D3BCF3CB2013B2D8AE048EA3C0D76B82A06E8239B8AE19932A6` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## Q52 Process Explorer localization and keyboard refinement — 2026-12-13
## Q52 Process Explorer localization and keyboard refinement — 2026-12-13

Process Explorer’s Vietnamese labels were corrected to valid UTF-8 text. Coverage and sorting labels now use the selected language instead of a hard-coded English suffix. The selected-process details panel now exposes dialog semantics and closes with Escape as well as its visible button; the existing read-only behavior and polling boundary are unchanged.

Verification: `npm run lint`, `npm test -- --run` (40 tests across 12 files), `npm run build`, and `git diff --check` PASS. This is a frontend quality improvement; native runtime, visual, and device acceptance remain NOT RUN.

## Q51 exact-source native artifact checkpoint — 2026-12-13

Source checkpoint `1475a6d` was rebuilt through the external D-drive development environment. Windows EXE/MSI/NSIS and Android ARM64 APK generation completed. The unsigned APK was copied for provenance and a separate debug-keystore test signature was verified with `apksigner` v2/v3 and `zipalign`. No installer or APK was executed or installed; runtime, device, visual and production-signing acceptance remain NOT RUN.

Artifacts are outside Git under `D:\MilanTools\artifacts\working-tree-1475a6d\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,282,816 | `67B49EE9CDA6A9ECFAC8FB3D8258B10D2772D7A28EC743B5CB5CB027D14271DE` |
| `Milan_0.2.0_x64_en-US.msi` | 2,502,656 | `4F0E9D6D8F216383CC72148924C4DAC039043E34D871B2669691DE4FF3DECDBD` |
| `Milan_0.2.0_x64-setup.exe` | 1,723,102 | `C164F3FF3B4FDC57271A151B629BACAC427BE493F6C4DC2862B6B17D45966CCB` |
| `milan-arm64-unsigned.apk` | 9,633,069 | `42A473DBAA1184208F42FA48DAD87F4EFEDB9270177CEAC6BBEC384EA1EC33CD` |
| `milan-arm64-debug-signed.apk` | 9,694,608 | `6A3765952F258ACF90A3121D78810F5767813D231C449AFB73AB77119F786393` |

The APK test signature uses the local Android Debug certificate (`C=US, O=Android, CN=Android Debug`) and is not a production release signature.

## M04 Process Explorer implementation checkpoint — 2026-12-13

M04 implementation is committed and pushed as `1e39ea2` on `feat/android-foundation`. ProcessReport now returns bounded read-only process metadata with PID, process name, start-time identity evidence, normalized CPU, memory, observed/accessibility/returned counts, truncation, unavailable inaccessible-count and capability evidence. Windows uses two sysinfo refreshes separated by 100 ms; CPU is normalized by logical CPU count and invalid values remain unavailable. PID is not treated as a stable identity: the UI key includes the reported process start time when available, and no CPU delta is calculated across process instances. Android reports system-wide process enumeration as Unsupported; no root, ADB, Accessibility, hidden API or broad permission is used.

Process Explorer frontend is integrated below the Resources view with search, name/CPU/memory/PID sorting, bounded-result indicator, details panel, manual refresh, pause, visibility-aware polling, stale-response protection, loading/error/empty/unsupported states and no process mutation controls. Device Health and DiagnosticReport now include bounded process and ResourceReport summaries rather than full process lists or sensitive metadata.

M03 closure review added frontend polling helper tests. Current verification: Rust fmt/check/clippy/test PASS with 31 library tests and Windows confinement 7 passed/1 ignored; Android ARM64 check/clippy PASS; frontend lint/build PASS with 23 tests across 8 files; npm audit reports 0 vulnerabilities; git diff check PASS. Runtime/visual/device acceptance remains NOT RUN. GPU usage remains unavailable on the current Windows DXGI adapter query; disk I/O is reported only when real disk counters and deltas are available.

Native M04 artifacts from source commit `1e39ea2` (not committed): Android unsigned APK `D:\MilanTools\artifacts\working-tree-m04-1e39ea2\milan-arm64-release-unsigned.apk`, 9,535,677 bytes, SHA-256 `D845758886610BA609129CD22ACFB8221AF4EEF782506F1D3F1A951179E2B77A`; Android test-signed APK `D:\MilanTools\artifacts\working-tree-m04-1e39ea2\milan-arm64-test-signed.apk`, 9,596,304 bytes, SHA-256 `A6B2CC4F7864E7164B853F142C083E49A85479951BA38044CC586A8B7691B0C7`. APK package is `com.vuhohaitrieu.milan`, version `0.2.0`, ABI `arm64-v8a`; v2/v3 signing and zipalign passed. Windows EXE `D:\MilanTools\cargo-target\release\milan.exe`, 5,189,120 bytes, SHA-256 `8D22B185749FAAD8CFEA312378CB918776EE874809988F095195CC505FD07844`; NSIS `D:\MilanTools\cargo-target\release\bundle\nsis\Milan_0.2.0_x64-setup.exe`, 1,690,950 bytes, SHA-256 `AD58147D53B3A07C2A41128FE750CA98F2CA164BD4426F088D09953B35B802B9`; MSI `D:\MilanTools\cargo-target\release\bundle\msi\Milan_0.2.0_x64_en-US.msi`, 2,461,696 bytes, SHA-256 `5A4C44FE06A3D378BA791A1E3025B85347F672F8A794782C92961A306C16EFF8`.
CI inspection after the M04 push still showed only run `21` for old SHA `16cc9ed` in progress; no run for `1e39ea2` was visible. Workflow configuration accepts pushes to `feat/**` and has no path filter; no empty commit or check bypass was used.

M01–M03 remain implementation/automated-verification evidence only; runtime/device visual acceptance is NOT RUN. Phase 3 is NOT ACCEPTED and Phase 4 remains SAFE FOUNDATION — PARTIAL.

## M03 live resource intelligence checkpoint — 2026-12-13

M02 checkpoint `16cc9ed` was pushed to `feat/android-foundation`; M03
checkpoint `ae58b57` is also pushed to that branch. At the last inspection,
the Actions page still showed only run `21` for `16cc9ed` in progress; no
M03 run was visible yet. The implementation adds typed
`ResourceReport` IPC and one bounded, read-only sampling source for CPU, RAM,
GPU usage when available, disk I/O and network throughput. Throughput is
derived from cumulative counter deltas and actual elapsed timestamps; first
samples, zero elapsed time, counter reset/overflow, missing interfaces and
unavailable metrics remain unavailable rather than becoming zero or negative.
History is bounded to 60 samples. The Resources UI now has a single polling
lifecycle with 1/5/10-second intervals, pause/resume, visibility throttling,
cleanup, duplicate/in-flight protection and ordered response handling.
Recommendations require three consecutive high-CPU samples; one high sample
does not create a sustained-pressure finding.

M03 verification: Rust fmt/check/clippy/test PASS (29 library tests;
Windows confinement 7 passed/1 ignored), Android ARM64 cargo check/clippy PASS,
frontend lint/build PASS (17 tests across 6 files), npm audit reports 0
vulnerabilities, and `git diff --check` PASS. Android ARM64 native build
completed from `ae58b57`; `apksigner verify` (v2/v3) and `zipalign` PASS.
Windows release build completed with NSIS and MSI bundles. Runtime/visual
acceptance is NOT RUN; these artifacts are build/signing evidence only.

M02 test APK closure: existing debug keystore
`D:\MilanTools\android\user-home\debug.keystore` was used only for a test
signature. Signed artifact:
`D:\MilanTools\artifacts\working-tree-m02-2026-12-13\milan-arm64-test-signed.apk`,
9,555,344 bytes, SHA-256
`F5110236736361D84B789A73E7E29F3B454F0050397B250F14C16CFAE524C133`.
`apksigner verify --verbose` and `zipalign -c -v 4` PASS; package
`com.vuhohaitrieu.milan`, version `0.2.0`, ABI `arm64-v8a`. Certificate is
Android Debug (`androiddebugkey`, SHA-256 fingerprint
`96:15:AC:2A:80:C0:21:36:BA:52:49:88:4C:94:99:86:52:58:19:73:5D:F7:66:ED:49:53:26:F1:3A:DC:51:AF`). This is a development/test artifact,
not a production release and not committed.

## M02 completion and Android recovery checkpoint — 2026-12-13

The integrated checkpoint is committed on `feat/android-foundation` and was
pushed as `16cc9ed`. M01 and M02 source changes are therefore
reviewable as one buildable commit. The repository helper now accepts `MILAN_TOOLS_ROOT` (or an
explicit `-MilanToolsRoot`) instead of embedding the current machine's tools
path. The external launcher remains at
`D:\MilanTools\scripts\Enter-MilanDev.ps1`.

M02 now has a typed `BatteryReport` IPC command, bounded in-memory history of
60 observed samples, Windows `GetSystemPowerStatus` presence/level/AC/state
adapter, Android presence/health/temperature/voltage and charge-counter
queries through the existing JNI bridge, capability evidence, deterministic
low-battery recommendations, health integration, and desktop/mobile Battery
Center UI. Unsupported capacity, health, temperature or voltage values remain
unavailable; no fake health percentage or mutation/control operation exists.
Runtime visual/device acceptance remains NOT RUN, so M02 is not marked
COMPLETE.

Android recovery evidence: Gradle offline diagnostics identified the missing
cached module `androidx.graphics:graphics-shapes-desktop:1.0.1`, brought in by
`com.google.android.material:material:1.13.0`. The official online Tauri build
then completed with Gradle 9.9.2, AGP 9.5.2, Kotlin 2.2.10, JDK 21 and NDK
28.1.13356709. The produced ARM64 APK is unsigned:

- `D:\MilanTools\artifacts\working-tree-m02-2026-12-13\milan-arm64-release-unsigned.apk`
  — 9,491,037 bytes — SHA-256
  `DA74ACC2DE1BD9435C8ADE392E01AB37FC61E89E4949E6CE9ACBCCF732F06EFC`.
- ABI inspection found `lib/arm64-v8a/libmilan_lib.so`.
- `apksigner verify --verbose` correctly failed with `Missing
  META-INF/MANIFEST.MF`; no signature is claimed.

Current verification after M02 changes: frontend lint/build and 17 frontend
tests across 6 files PASS; npm audit reports 0 vulnerabilities; Rust fmt/check/clippy/test
PASS with 26 library tests and Windows confinement 7 passed/1 ignored; Android
ARM64 cargo check/clippy PASS; `git diff --check` PASS. Windows NSIS rebuild
also PASS; current working-tree artifacts are:

- `D:\MilanTools\cargo-target\release\milan.exe` — 5,141,504 bytes —
  SHA-256 `13FBD3BD22DB90ED2482B2BF512C7FAD945E41C9F533D54726D8B39ACC042C70`.
- `D:\MilanTools\cargo-target\release\bundle\nsis\Milan_0.2.0_x64-setup.exe`
  — 1,674,384 bytes — SHA-256
  `F1984A8EB37F31B5584216D27C80D44B64ACDDD0AC785896C9641EABB4FF4F98`.

Remaining gates: run Windows and Android runtime/visual acceptance; CI for
`16cc9ed` was started after the push. No C-drive cleanup, ACL/registry
changes, elevation, or system mutations were performed.

## Phase 4 M01 checkpoint — 2026-12-12

### D-drive development environment migration — 2026-12-12

The development session was redirected to D without modifying system/user
environment variables and without deleting C-drive data. At inspection time C
had 0 GB free and D had 110.76 GB free; after the D-side build activity D had
approximately 106.93 GB free. Existing validated toolchains were reused:
`D:\MilanTools\cargo-home`, `D:\MilanTools\rustup`,
`D:\MilanTools\android\sdk` with NDK `28.1.13356709`, and `D:\JDK 21`.

Created/reused D-side working directories for Cargo target, Gradle home/cache,
Android user/AVD data, npm cache, temp files and artifacts. Added
`D:\MilanTools\scripts\Enter-MilanDev.ps1`, and updated the repository helper
`scripts/Use-MilanDevEnvironment.ps1` to dot-source it. The launcher validates
toolchain paths and D free space, sets process/session-level variables, changes
to the Milan repository, and performs no cleanup or system configuration.
Verification showed Gradle 9.9.2 running from
`D:\MilanTools\gradle-home`, npm cache and Java temp on D, and Cargo target
`D:\MilanTools\cargo-target`.

Windows rebuild completed with the D launcher. New artifacts (working-tree
source; not yet tied to a commit) are:

- `D:\MilanTools\cargo-target\release\milan.exe` — 5,112,320 bytes —
  SHA-256 `831036F9C2B250872D04A93608C06165001B7B093ECE83E9ADF452D43A7E0D2B`.
- `D:\MilanTools\cargo-target\release\bundle\nsis\Milan_0.2.0_x64-setup.exe`
  — 1,665,786 bytes — SHA-256
  `B91447BE564C523A3787F3765E6B8B6D4BE7F659543EA24A9FC621ACE52EED9A`.

The D-side verification rerun passed frontend lint/tests/build, npm audit,
Rust fmt/check/clippy/test and diff check. At the end of the rerun C remained
at 0 GB free and D had 101.58 GB free. The APK build remains blocked on a
remote Android dependency download; no APK/signature/hash is claimed.

The first post-migration Android packaging attempt reached native release
compilation but Gradle waited on a remote artifact download without producing
an APK; the build processes started by this session were stopped after a
thread-dump confirmed network I/O wait. APK packaging remains NOT VERIFIED.
Windows release/NSIS rebuild completed with the D launcher; the artifacts and
hashes are listed above and are explicitly working-tree artifacts.

### M02 Battery Center foundation — 2026-12-12

Added a read-only Windows power adapter using `GetSystemPowerStatus`. Windows
now reports battery percentage, AC source and charging/discharging state when
the OS exposes them. Temperature and voltage remain explicitly unavailable
because this API does not provide those values; no fabricated metrics or new
permissions were added. Non-Windows desktop behavior remains unavailable and
Android continues to use the existing BatteryManager broadcast bridge.

Checks after this change: `cargo fmt --check`, `cargo check --locked`,
`cargo clippy --locked --all-targets --all-features -- -D warnings`, and
`cargo test --locked` PASS (24 library tests; Windows confinement 7 passed/1
ignored). Runtime UI/device acceptance for Battery Center is NOT RUN.

### M01 completion implementation checkpoint — 2026-12-12

M01 implementation is COMPLETE for the approved read-only scope; runtime UI
acceptance remains separate and is NOT RUN. Windows enumerates real uninstall
metadata from HKLM 64-bit/32-bit and HKCU registry views. Android uses the
existing main-thread JNI bridge to call PackageManager with normal
package-visibility rules and no `QUERY_ALL_PACKAGES`; its report is explicitly
`partiallySupported`. Frontend navigation includes Application Center on
desktop and mobile layouts, with search, sort, details, refresh,
loading/empty/error/unsupported/partial/truncated states and no mutation
controls.

Tests cover missing metadata, report serialization, duplicate identity
retention, real Windows registry read-only enumeration, frontend search/sort
and distinct identities. Verification: `npm run lint`, `npm test -- --run`
(5 files, 14 tests), `npm run build`, `npm audit` (0 vulnerabilities),
`cargo fmt --check`, desktop `cargo check --locked`, desktop `cargo clippy
--locked --all-targets --all-features -- -D warnings`, desktop `cargo test
--locked` (24 library tests; Windows confinement 7 passed/1 ignored), Android
`cargo check --locked --target aarch64-linux-android`, and `git diff --check`
all PASS. GitHub Actions run `48803253735` for commit `1c40ffb` was verified
as Success; it predates this working-tree checkpoint.

Windows visual/UI runtime and Android device/emulator runtime remain NOT RUN.
Android ARM64 APK attempt reached optimized Rust release and failed at the
Gradle wrapper download because the disk became full while fetching Gradle
9.9.2; APK, signature and artifact hash are therefore NOT VERIFIED for this
checkpoint. No release artifact is claimed for this uncommitted source.

Scope: read-only Application Center backend foundation. Added a typed
`ApplicationReport` IPC command and Windows registry metadata enumeration over
the HKLM 64-bit, HKLM 32-bit and HKCU uninstall views. Enumeration is bounded
to 1,000 entries, deduplicates by uninstall identity, tolerates missing values
and inaccessible keys, and reports name/version/publisher/estimated size only
when the OS provides them. No uninstall, registry write, startup mutation or
shell execution was added. Android now uses PackageManager through the native
bridge and reports `PartiallySupported` because package visibility limits
coverage.

Files changed: `src-tauri/src/applications.rs`, `src-tauri/src/domain.rs`,
`src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/Cargo.toml`,
and typed/frontend UI files `src/app/device.ts`,
`src/features/applications/ApplicationCenter.tsx`, `src/App.tsx`, `src/App.css`,
the Android `MainActivity.kt`, and related tests. This earlier
backend-only note is superseded by the M01 completion implementation
checkpoint above; runtime acceptance remains separate.

Checks: `npm run lint` PASS; `npm test -- --run` PASS (4 files, 11 tests);
`git diff --check` PASS. `cargo fmt` and `cargo check --locked` were BLOCKED
by Access Denied on the managed `src-tauri/src/applications.rs`/target lock
paths before compilation; no privilege escalation or ACL change was made.
UI integration, Windows runtime enumeration, Android PackageManager adapter,
application-specific tests and capability evidence remain open. Next task:
add a small frontend Application Center component and Windows fixture/API
tests, then implement Android PackageManager through the existing native
bridge only after package-visibility policy is documented.

## Parallel development sprint checkpoint — 2026-12-11

Feature completion/native build update:

- CI run `48795399952`: PASS (`checks`, `android-static`).
- `npm audit --audit-level=high --registry=https://registry.npmjs.org
  --cache D:\\MilanTools\\npm-cache --prefer-online`: PASS, 0 vulnerabilities.
- B05 recovery simulation pure/in-memory đã bao phủ interrupted transaction,
  journal failure, disk full, permission revoked, destination conflict,
  duplicate operation, stale target và partial failure. Không có filesystem
  mutation.
- Windows production executable build PASS:
  `src-tauri/target/release/milan.exe`.
- Windows NSIS build PASS:
  `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`.
- Windows MSI build NOT AVAILABLE: WiX `LGHT0001 (0x8007007B)` khi `light.exe`
  tạo cabinet, liên quan filename/path syntax; không nâng quyền hoặc sửa ACL.
- Android ARM64 split debug APK build PASS:
  `src-tauri/gen/android/app/build/outputs/apk/arm64/debug/app-arm64-debug.apk`.
  `apksigner verify --verbose --print-certs`: PASS với APK Signature Scheme v2.
- Android runtime trên thiết bị/emulator và Windows native visual runtime vẫn
  NOT RUN/NOT VERIFIED.

Continuation update:

- CI run `48793535906` đã hoàn tất `success` cho cả `checks` và
  `android-static`.
- `npm audit --audit-level=high --registry=https://registry.npmjs.org
  --cache D:\\MilanTools\\npm-cache --prefer-online`: PASS, 0 vulnerabilities.
- Thêm typed read-only `ProcessReport` và `NetworkReport` từ `sysinfo`; process
  list được giới hạn 200 entries và sắp xếp theo logical memory, network chỉ
  đọc counters theo interface. Không có kill/suspend/inject, packet capture,
  port scan hoặc kết nối endpoint.
- Tích hợp hai báo cáo vào Resource view với empty/unavailable states.
- Sửa test fixture policy cấp preview ID duy nhất để loại bỏ race giữa các test
  chạy song song.

Automated verification sau continuation: frontend lint/test/build PASS; Rust
fmt/clippy/test PASS (19 library tests, Windows confinement 7 passed, 1
ignored junction fixture); `git diff --check` PASS.

Đã hoàn tất một batch độc lập, vẫn giữ Phase 3 ở trạng thái chưa nghiệm thu và
không mở khóa mutation Phase 4:

- Thêm capability registry typed IPC (`Supported`, `PartiallySupported`,
  `PermissionRequired`, `Unsupported`, `Unavailable`, `Error`) dựa trên
  `DeviceSnapshot` thật.
- Thêm health assessment xác định bằng CPU/RAM/storage metrics thật; cảnh báo
  chỉ xuất hiện khi có bằng chứng, metric thiếu vẫn được báo unavailable.
- Dashboard hiển thị coverage, findings và trạng thái capability; không có số
  liệu mẫu.
- Thêm diagnostic report typed IPC và recommendations deterministic; report
  gộp snapshot, capability và health cùng timestamp, không upload dữ liệu.
- Thêm Phase 4 pure contracts: transaction state machine, cleanup plan,
  quarantine manifest và restore validation bất biến. Chưa có filesystem move,
  quarantine, restore executor hoặc mutation IPC.

Kiểm tra batch thực tế:

- `npm run lint`: PASS.
- `npm test -- --run`: PASS (4 files, 11 tests).
- `npm run build`: PASS (JS 261.85 kB, CSS 16.36 kB).
- `cargo fmt --check`: PASS (với `RUSTUP_HOME`/`CARGO_HOME` trên `D:\MilanTools`).
- `cargo clippy --locked --all-targets --all-features -j 1 -- -D warnings`: PASS.
- `cargo test --locked -j 1`: PASS (19 library tests, Windows confinement 7
  passed, 1 ignored vì junction fixture cần script riêng).
- `git diff --check`: PASS.
- `npm audit --audit-level=high`: BLOCKED bởi endpoint/cache logging; chưa
  được suy diễn thành PASS.

CI commit `6bcb20e` đã được xác minh: GitHub Actions run `48751139545`
(`checks` và `android-static`) đều completed `success`:
<https://github.com/VuHoHaiTrieu/Milan/actions/runs/48751139545>.

Phase 3 vẫn `IMPLEMENTATION_COMPLETE / NOT ACCEPTED` cho đến khi có đủ Windows
native runtime, Android runtime và visual evidence. Phase 4 chỉ ở
`PREPARATION_ONLY`; cần Phase 3 acceptance trước khi xem xét mutation.

## Phase 3 completion sprint checkpoint — 2026-12-11

Đã tiếp tục hoàn thiện phần read-only Phase 3 từ commit `4b69064`.

Implemented:

- C03/C04/C05: Optimization Center dùng typed IPC cho discovery, tìm kiếm candidate, chọn candidate trong scope, tạo immutable preview và xác minh approval read-only. Selection mới sẽ làm mất preview/approval cũ trên UI.
- C01/C02: Candidate discovery trả về danh sách exclusion có giới hạn, classification, reason và logical size; rule catalog vẫn versioned, có provenance và default-deny.
- C06/C07: UI hiển thị báo cáo candidate/exclusion, trạng thái preview/approval và bounded audit journal. Không có cleanup executor hoặc mutation API.
- B06: Storage Insights hiển thị coverage, unknown metadata, dominant category và age review dựa trên kết quả scan thật; không coi file lớn/cũ là rác.
- B05: Storage Analyzer hiển thị lịch sử aggregate snapshot cục bộ và không hiển thị nội dung file/path list từ snapshot.

Verification thực tế:

- `npm run lint`: PASS.
- `npm test -- --run`: PASS (4 files, 11 tests).
- `npm run build`: PASS (JS 260.38 kB, CSS 15.81 kB).
- `npm audit --audit-level=high`: BLOCKED vì npm audit endpoint trả lỗi và npm cache không ghi được log trên `D:\MilanTools\npm-cache`.
- `cargo check --locked`: PASS.
- `cargo clippy --locked --all-targets --all-features -j 1 -- -D warnings`: PASS.
- `cargo test --locked -j 1`: PASS (library 16/16; Windows confinement 7 passed, 1 ignored vì junction fixture cần script riêng).
- `git diff --check`: PASS.
- `cargo fmt --check`: PASS sau khi format các Rust source liên quan.
- Windows native runtime, Android runtime/APK và screenshot comparison: NOT RUN/NOT VERIFIED trong checkpoint này.
- GitHub Actions run `48749776385`: hoàn tất với `cancelled`; job `checks` trước đó FAIL tại Rust format check, còn `android-static` bị hủy theo run. Sau push `a6c53e2`, chưa xuất hiện run mới qua API; CI cần kiểm tra/khởi chạy lại trên GitHub.

Phase 3 implementation: PARTIAL/IMPLEMENTATION_COMPLETE cho phần read-only đã triển khai; Phase 3 acceptance: NOT ACCEPTED do còn thiếu runtime, visual và CI evidence. Không chuyển Phase 4. Phase 4 chỉ ở trạng thái preparation gate; chưa có mutation IPC, executor, quarantine hoặc restore implementation. Latest local remediation commit: `a6c53e2`.

## Continued development checkpoint — 2026-12-10

Scope: Phase 2/2.5 completion and Phase 3 read-only foundation extension. No cleanup mutation, delete, move, rename, upload, telemetry, shell executor, or Phase 4/5 work was introduced.

Implemented:

- Windows metadata-only scan entries include conservative category and modified timestamp fields.
- Windows scan results include bounded category/age aggregates and observed largest directories.
- Storage Analyzer renders category and file-age summaries only when real scan metadata exists.
- Test fixtures use the ignored `.milan-test-temp` directory instead of Cargo output directories.
- B02/B03: size, extension, category, name and modified-time filters; pagination; metadata display; observed folder breakdown.
- B05: bounded schema-versioned aggregate snapshots are saved under Milan app data without file content or file paths.
- C01: expanded default-deny rule catalog for app-owned and manual-review classes; all rules remain disabled pending provenance.

Verification:

- `npm run lint`: PASS.
- `npm test -- --run`: PASS (4 files, 11 tests).
- `npm run build`: PASS.
- `cargo check --locked`: PASS with Cargo home and target on D:.
- `cargo test --locked`: PASS for library tests (16/16); Windows confinement suite 7 passed and 1 ignored because the junction fixture requires its dedicated script.
- `cargo clippy --locked --all-targets --all-features -- -D warnings`: PASS.
- `cargo fmt --check`: BLOCKED by Access Denied while rustfmt attempts to write `src-tauri/src/storage.rs`; no Administrator escalation or ACL change performed.
- Android runtime, Android APK rebuild, Windows native runtime, screenshot comparison, and GitHub Actions for this uncommitted checkpoint: NOT RUN.

Acceptance remains NOT ACCEPTED for Phase 2/2.5/3 until native runtime, Android/CI, and visual evidence are verified. Working-tree changes are uncommitted and unpushed.

## Phase 2.5 UI/UX checkpoint — 2026-12-10

Đã triển khai vertical slice UI/UX theo yêu cầu review: design tokens CSS, theme
light/dark/system, logo SVG concept có thể khôi phục, app shell responsive,
navigation chỉ gồm Tổng quan/Lưu trữ, và ẩn Android API/ABI trên Windows. Không
thay đổi backend, IPC, quyền Android hoặc phạm vi Phase 2. Chi tiết nằm trong
[UI_UX_DESIGN_SYSTEM.md](UI_UX_DESIGN_SYSTEM.md).

Kiểm tra thực tế: `npm run lint` PASS; `npm test` PASS (3 files/8 tests);
`npm run build` PASS (Vite, JS 241.12 kB, CSS 7.60 kB); `git diff --check`
PASS. Screenshot native Windows/Android, visual review ở các viewport và đo
startup/idle CPU/memory chưa thực hiện (NOT RUN); browser build không thay thế
runtime native. Dừng tại checkpoint chờ chủ dự án xem giao diện trước khi tiếp
tục hoàn thiện component hoặc commit/push. Phase 2 technical acceptance vẫn
chưa đạt do Android APK build/runtime chưa được xác minh.

Unified runtime checkpoint: đã thêm `Start-Milan.ps1` và script `npm run milan`.
Smoke test native ngày 2026-12-10 đã xác minh launcher nạp toolchain D:, gọi
`tauri-cli 2.13.0`, chạy Vite qua Tauri và khởi động Rust `cargo run` với target
`.cargo-target`. Một lỗi PowerShell npm shim đã được sửa bằng `npm.cmd`; lần
chạy sau đó đi tới bước compile native. Đây chưa phải native visual acceptance:
chưa có screenshot hoặc kiểm tra tương tác thủ công.

Brand checkpoint: đã tạo ba SVG concept nguyên bản `milan-mark-atlas.svg`,
`milan-mark-orbit.svg` và `milan-mark-grid.svg`; Atlas đang được dùng trong app
shell. Chờ chủ dự án review hình ảnh trước khi coi brand/UI đã được chấp thuận.

## Atlas Core redesign — 2026-12-10

Đã đọc toàn bộ asset tham chiếu trong `docs/design-reference/` (README.txt, SVG,
PNG và ICO). Frontend đã chuyển từ bố cục card grid và logo M sang Device Atlas:
header/rail tối giản, identity panel bất đối xứng, device line-art, cảnh báo ổ
đĩa có căn cứ, resource meters, storage overview và Storage Analyzer là view
riêng. Số liệu runtime tiếp tục lấy từ typed backend; không dùng số minh họa của
mockup. Android API/ABI chỉ hiển thị khi user-agent là Android.

Master icon `01-app-icon.svg` đã được đồng bộ vào frontend, favicon, Tauri
Windows `milan-atlas.ico`/`milan-atlas.png` và Android adaptive resource. Tauri
config không còn tham chiếu icon bundle cũ. Hash ICO nguồn và ICO Tauri khớp:
`0E3FA3D0C4259CBE85F0DD1B509E23313E3EC721E5106242837193C9A4ADD49D`.

Kiểm tra mới: lint PASS; frontend tests 8/8 PASS; frontend build PASS (JS
239.12 kB, CSS 7.91 kB); Rust fmt/clippy PASS; Rust tests 11/11 PASS; Windows
integration 7 PASS/1 ignored. `npm run milan` native smoke PASS đến Vite ready,
Rust compile hoàn tất và debug executable khởi động trên `.cargo-target`; phiên
được dừng chủ động, chưa có screenshot hoặc tương tác native thủ công.

NOT RUN/BLOCKED: native screenshots và viewport review, Windows packaging mới,
Android APK build/runtime, signature/zipalign, GitHub CI log/root cause, audit
endpoint hiện tại và disk capacity do Access Denied. Phase 2 và Phase 2.5 chưa
được ACCEPTED; chưa đủ điều kiện Phase 3.

Baseline v0.2: đã scaffold app shell Tauri 2 + React/TypeScript/Vite và Rust stable cho Phase 0. Chưa có tính năng P1 trở lên.
Phase hiện tại: P0 — triển khai xong phần mã nguồn và kiểm thử local, chưa đạt hoàn toàn gate installer/release smoke test.
Blockers: thông tin OS vẫn không nhất quán (registry báo Windows 10 Home 25H2, build 10.0.26200.9445; WMI/systeminfo bị Access Denied); chưa có WiX Toolset/NSIS để tạo installer; release executable chưa xác minh launch ổn định; license chưa được phê duyệt.
## Nhật ký nhiệm vụ (cập nhật sau mỗi task)
- ID / ngày / phạm vi / trạng thái
- Files thay đổi / quyết định / test command và kết quả thật
- Rủi ro / blockers / việc tiếp theo
Không ghi completed nếu chưa đạt gate. Không ghi test passed nếu chưa chạy.


## P0 — 2026-12-09

### Trạng thái công việc

| ID | Trạng thái | Kết quả |
|---|---|---|
| P0-001 | PASS có giới hạn | Rust stable/Cargo/rustup, MSVC, Windows SDK và WebView2 đã kiểm tra. OS label/build còn cần xác minh với quyền phù hợp. |
| P0-002 | PASS | Tauri 2 + React + TypeScript strict + Vite app shell Milan đã tạo; giữ nguyên tài liệu hiện có. |
| P0-003 | PASS | Không có command IPC, shell, filesystem hoặc mutation; capability chỉ `core:default`; CSP local đã cấu hình. |
| P0-004 | PASS | Frontend lint/typecheck/test/build và Rust fmt/clippy/test đều PASS. |
| P0-005 | PASS local / NOT RUN remote | Đã tạo `.github/workflows/ci.yml`; workflow GitHub chưa chạy vì chưa push/commit theo phê duyệt. |
| P0-006 | PARTIAL | `npm run tauri dev` launch được app debug trên Windows và NSIS installer đã build được; release executable vẫn thoát ngay với `0xC0000409`, chưa đạt smoke gate. |
| P0-007 | PASS | README và file trạng thái này đã cập nhật theo kết quả thực tế. |

### Môi trường đã xác minh

- `cmd /c ver`: `10.0.26200.9445`.
- Registry: Windows 10 Home Single Language, DisplayVersion 25H2.
- Git `2.55.0.windows.2`, Node `22.19.0`, npm `10.9.3`.
- Rust `1.100.1`, Cargo `1.100.1`, toolchain `stable-x86_64-pc-windows-msvc`.
- MSVC `14.44.35207`, Windows SDK `10.0.26100.0`.
- Microsoft Edge WebView2 Runtime `157.0.4341.60`.
- `npm audit --audit-level=moderate`: 0 vulnerabilities sau khi nâng Vitest lên `5.1.2`.

### Lệnh và kết quả

- `npm install`: PASS; tạo `package-lock.json`.
- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS, 1 test.
- `npm run build`: PASS.
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test`: PASS, 0 test Rust.
- `npm run tauri dev`: launch app shell debug thành công trên Windows.
- `cargo build --release`: PASS.
- `npm run tauri build -- --bundles nsis --verbose --ci --no-sign`: PASS, tạo `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe` (1.40 MiB); NSIS có 1 warning `choowHowToInstall`.
- Release smoke `milan.exe`: FAIL, thoát ngay với mã `-1073740791` (`0xC0000409`), không có window handle.
- `npm audit --audit-level=moderate`: NOT RUN trong lần finalization này vì npm audit endpoint không truy cập được; lần kiểm tra trước đó đã ghi nhận 0 vulnerabilities.
- GitHub Actions CI: NOT RUN; chưa commit/push.

### Files chính đã tạo

`package.json`, `package-lock.json`, `tsconfig.json`, `tsconfig.node.json`, `vite.config.ts`, `index.html`, `.gitignore`, `.github/workflows/ci.yml`, `src/`, `src-tauri/`.

Không tạo `LICENSE`, website, release, database, cleaner, scanner, AI hoặc module rỗng.

### Git và bước tiếp theo

Working tree có các file scaffold chưa commit; không có commit hoặc push được thực hiện. Đề xuất commit message sau khi owner nghiệm thu: `feat: scaffold Milan Phase 0 app shell`.

P0 chỉ được đóng sau khi owner quyết định cách xác minh OS, bổ sung installer toolchain nếu cần, xác minh release launch và nghiệm thu thủ công trên Windows.

## Baseline v0.2
Tên Milan, repository GitHub và mục tiêu GitHub Pages do chủ dự án xác nhận. W0/W1 chưa bắt đầu; chưa có website hoặc release. License vẫn chưa được phê duyệt.

## Phase 0 finalization verification — 2026-12-09

- `npm run tauri build -- --bundles nsis --verbose --ci --no-sign`: PASS for native build and NSIS bundling. Artifact: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe` (1.40 MiB). NSIS emitted one untranslated-resource warning (`choowHowToInstall`); no build failure.
- Tauri CLI used its user-local cache. Attempts to obtain a portable NSIS archive under the approved D-drive tools directory were rejected because downloaded responses were HTML and failed the published SHA-256 check; no unverified archive was extracted or used.
- Release smoke test: FAIL. `milan.exe` exited immediately with code `-1073740791` (`0xC0000409`) and no window handle. Therefore the native release launch gate remains open even though debug launch was previously observed.
- `cargo build --release --features tauri/custom-protocol`: PASS. Direct release smoke after this build reproduced the immediate exit, so the runtime failure needs focused diagnosis.
- Security search: no shell/fs/opener plugin, IPC command, process execution, WebSocket or secret assignment found in source/config; capabilities remain `core:default` only. The documentation-only `token` match is policy text, not a secret.
- `git diff --check`: PASS (only normal LF/CRLF conversion warnings from Git).

Current conclusion: Phase 0 is NOT ACCEPTED yet. Remaining blocker is release-runtime launch failure (`0xC0000409`), plus OS identification ambiguity and the fact that remote CI has not run. No commit, push, deploy, installer installation, or system-wide change was performed.

## Runtime recovery and storage relocation — 2026-12-09

- Root-cause evidence: the original release profile used `strip = true`; that executable exited immediately with `0xC0000409`. Removing only `strip = true` made the release process create a Milan window, remain responsive for 60 seconds, and close gracefully. No dependency, framework, capability, CSP, or architecture change was made.
- Release smoke after the fix: 60-second run PASS; three additional open/close cycles PASS. Each run reported title `Milan`, a non-zero window handle, `Responding=True`, and graceful close.
- Windows Event Viewer/WER did not provide a Milan faulting-module record. The available WER record was unrelated (`TiWorker.exe`). No debugger or ProcDump was installed.
- C: had 0 bytes free. Rust/Cargo caches and toolchains were copied to `D:\MilanTools\cargo-home` and `D:\MilanTools\rustup`; user environment variables were updated. npm cache is now `D:\MilanTools\npm-cache`. Old Cargo/Rustup caches were removed from C; most npm cache was removed, with one locked Node file left in place.
- C: now has approximately 3.26 GB free; D: approximately 189 GB free. Tauri's managed cache remains on C because the CLI owns that location by default.
- New NSIS build: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1.40 MiB. Rebuild completed from the unstripped source; installer was not installed.

Current conclusion: the runtime crash blocker is resolved by removing `strip = true`, subject to owner/manual visual acceptance. Phase 0 remains NOT ACCEPTED until the owner confirms the app visually and the remaining OS/remote-CI gates are addressed.

- Final post-bundle smoke: PASS. The executable created by the latest NSIS build showed a `Milan` window, non-zero handle, and `Responding=True`; it remained alive for 60 seconds and closed gracefully. Earlier three consecutive open/close cycles also PASS.

## Phase 0 final acceptance review — 2026-12-09

- Owner manual acceptance evidence: NOT PROVIDED. The submitted review still contains placeholders such as `[điền kết quả thực tế]`; no manual result is inferred.
- Automated/native evidence available: release launch, visible window title/handle, responsive state, 60-second run, three open/close cycles, and latest NSIS artifact all PASS as recorded above.
- Fresh-terminal toolchain check: user-level `CARGO_HOME`, `RUSTUP_HOME`, and D-based PATH are present in Windows user environment. The current managed Codex shell does not reload changed user environment variables, so `cargo`/`rustc` were not discoverable without explicitly setting the D paths. Fresh Windows terminal verification remains PENDING until performed outside this session.
- Repository-local Git identity was verified; the email is intentionally not recorded in public project documentation.
- GitHub CI: NOT RUN. The workflow exists but no commit/push was authorized or performed.

Acceptance conclusion: Phase 0 is NOT ACCEPTED in this review because owner-provided manual results and fresh-terminal verification are still pending. No acceptance criterion was changed.

## Release frontend recovery — 2026-12-09

- Owner manual verification found the previous executable showed `ERR_CONNECTION_REFUSED` / `localhost refused to connect`; the earlier process/window smoke result was insufficient and is not treated as frontend PASS.
- Root cause confirmed for the artifact under test: the executable timestamp `16:28:46` was later than the Tauri/NSIS build at `16:24:43`, proving it had been overwritten by a subsequent `cargo build --release`. The production artifact must be produced last by `npm run tauri build`.
- Production frontend configuration was hardened with `base: "./"` when `TAURI_ENV_PLATFORM` is set. The production `dist/index.html` now references `./assets/...`, not `/assets/...`.
- Final build command: `npm run tauri build -- --bundles nsis --ci --no-sign`. No Cargo release build was run afterward.
- Final executable: `src-tauri/target/release/milan.exe`, 4,480,000 bytes, modified `2026-12-09 16:48:00`, SHA-256 `92A711808434CD20EEAB7211F366E6A973C14ECA7F15099319DAC55A4E655D8C`.
- Final NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1,468,490 bytes, modified `2026-12-09 16:48:00`, SHA-256 `B81C171A7693002110584327B5A1CB973CC8CF8B42468682EB740D884106A72C`.
- No Vite server was listening on port 1420 during final release smoke. Native smoke showed a Milan window, non-zero handle, `Responding=True`, 60-second lifetime, and graceful close; three additional open/close cycles also passed. WebView content itself remains `PENDING OWNER VISUAL VERIFICATION` because Codex cannot inspect the desktop pixels.
- Regression: lint/typecheck/test/build/fmt/clippy/cargo test PASS. `npm audit --audit-level=moderate` was NOT RUN/blocked in this run because the npm audit endpoint failed and npm could not write its log; no old audit result is reused.

Current conclusion: Phase 0 remains NOT ACCEPTED until the owner verifies that the final executable displays the React interface without `ERR_CONNECTION_REFUSED`, and confirms the final installer hash/install behavior. The exact production build procedure is now documented above.

## Phase 0 closure and Phase 1 readiness — 2026-12-09

Owner-confirmed manual acceptance:

- Fresh Windows terminal: Rust/Cargo/npm work; Rust toolchain is on D.
- Final release executable: React interface displayed correctly; no `ERR_CONNECTION_REFUSED`.
- Installer SHA-256: matched the reported value.
- Milan 0.1.0: installed successfully at the owner-confirmed local application directory and launched with the correct interface.

Phase 0 closure: ACCEPTED by owner. No commit, push, release publication or deployment has been performed.

Phase 1 readiness plan only — no Phase 1 implementation started:

1. P1-001 — Define typed read-only device-information DTOs and IPC contract for OS, CPU, RAM, GPU-when-supported, and storage. Acceptance: schema validation, unavailable fields represented explicitly, no shell or generic command execution.
2. P1-002 — Implement Windows read-only platform adapters for OS, CPU, memory, GPU capability detection, and storage. Acceptance: real values with units/timestamps, bounded errors, unsupported metrics reported as unavailable, no Administrator requirement.
3. P1-003 — Implement typed Rust application/use-case boundary and React IPC client. Acceptance: UI never calls native APIs directly; malformed/unknown requests rejected; no remote endpoint.
4. P1-004 — Build the dashboard/navigation and Vietnamese/English basics using only returned real data. Acceptance: loading, error, unavailable and stale-data states; accessible keyboard/focus/contrast behavior; no fabricated metrics.
5. P1-005 — Add unit/integration/native Windows tests and fixtures. Acceptance: DTO validation, adapter error paths, unavailable sensors, timestamp/units, IPC failures, and Windows smoke checks pass.
6. P1-006 — Run performance/security review and update status/ADR only for approved architectural decisions. Acceptance: no new privilege, telemetry, broad capability or mutation; build and CI remain green.

Phase 1 scope is limited to R01/R08 and the P1 gate in `docs/DEVELOPMENT_PLAN.md`: dashboard, settings/i18n basics, real CPU/RAM/storage metrics and unavailable handling. GPU is best-effort only. Disk analysis, cleanup, AI, mutation and remote pairing remain out of scope.

## Phase 1 implementation — 2026-12-09

Phase 0 remains COMPLETED by owner acceptance. GitHub Actions run `48312019154` was reported by the owner as Success (job `checks` PASS; 1/1 Vitest file and 1/1 test result). A fresh API recheck from this session was unavailable because the remote endpoint could not be reached; the owner-provided result is recorded, not independently re-labelled.

### P1-001 to P1-006 status

- P1-001: PASS — versioned-in-practice typed Rust/TypeScript DTO contract with explicit metric status, optional value, reason, units by field name, and Unix-millisecond collection timestamp.
- P1-002: PASS — read-only `sysinfo` adapter reads OS name/version/architecture, CPU brand/core/thread/usage, memory bytes and mounted volumes. GPU is explicitly unavailable because no GPU adapter is included in this scope.
- P1-003: PASS — frontend uses `@tauri-apps/api` `invoke` for the single typed command `get_system_snapshot`; no shell executor or direct native API access exists.
- P1-004: PASS — dashboard displays returned values, loading/error/stale states, bounded five-second refresh, responsive layout, keyboard-focusable controls, VI/EN toggle and explicit unavailable/future-feature labels.
- P1-005: PASS — frontend 2 files/3 tests; Rust adapter test passes with real OS data; clippy, fmt and cargo test pass. Native release smoke passed outside the restricted GUI sandbox.
- P1-006: PASS — no telemetry, cloud, remote endpoint, Administrator requirement, mutation, or broad capability was added. `npm audit --audit-level=moderate` reports 0 vulnerabilities.

### Verified checks

- `npm install @tauri-apps/api@2.13.0 --save-exact`: PASS; aligned with Rust Tauri `2.13.0`.
- `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`: PASS; 2 Vitest files and 3 tests pass.
- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`: PASS; adapter unit test passes.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- Latest release smoke outside restricted GUI sandbox: PASS; title `Milan`, valid window handle, `Responding=True`, graceful close. No Vite server was started.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS; no installer installation performed.
- `git diff --check`: PASS; only Git's normal LF/CRLF conversion warnings were emitted.

### Current artifacts

- Executable: `src-tauri/target/release/milan.exe`, 4,523,008 bytes, SHA-256 `939FC1671A625DFC54DF80234D65A70D1249D793DB7593CC65B13729EC3121E5`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.1.0_x64-setup.exe`, 1,486,470 bytes, SHA-256 `1EA049C2C1E6CDE5479360C146A0947C330D7C96F68CC0362630A907960BE7F9`.
- Neither artifact is tracked by Git; no installer was installed over the existing application.

### Changed files

`package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/domain.rs`, `src-tauri/src/platform.rs`, `src/App.tsx`, `src/App.css`, `src/app/device.ts`, `src/app/format.ts`, `src/app/format.test.ts`, `src/app-shell.test.ts`, and this status document.

### Limitations and next acceptance

- GPU enumeration remains unavailable and is not replaced with fake data.
- Manual visual acceptance of the new Phase 1 dashboard, including values and language toggle, remains the owner’s step.
- No Phase 2+ functionality was implemented. No commit, push, tag, release, deployment or installer publication was performed.
- The requested feature branch could not be created because the managed environment denied writing the `.git/refs` directory; work remains on `main` with no commit.

## Phase 1 final refinement — 2026-12-09

Owner authorized refinement after opening the Phase 1 production executable. The existing Phase 0/Phase 1 changes were preserved; no framework or architecture reset was performed.

### GPU adapter

- Added a Windows-only DXGI adapter using the official `CreateDXGIFactory1` / `IDXGIFactory1::EnumAdapters1` / `IDXGIAdapter1::GetDesc1` APIs.
- Reports all enumerated adapters, adapter name, software-adapter flag and dedicated video memory when DXGI reports a non-zero value.
- GPU usage remains `unavailable` with an explicit reason because this adapter query does not expose a reliable usage counter.
- DXGI factory/enumeration/description failures are represented as `error`; no adapters are represented as `unavailable`; non-Windows builds are represented as `unsupported`.
- No shell command, Administrator permission, telemetry or device identifier collection was added.

### Dashboard and localization

- CPU and RAM usage progress bars added with accessible `progressbar` semantics.
- Each drive now shows used percentage, total, available capacity, binary IEC units and a progress bar.
- The documented nearly-full threshold is 85% used; warning uses icon, text and contrast treatment, not color alone.
- GPU adapter cards, group icons, responsive spacing and clearer typography added.
- Vietnamese and English text is localized, including timestamps and unavailable/error states. Raw backend technical errors are not shown in the Vietnamese UI.
- Future navigation items are explicitly marked `Chưa triển khai` / `Coming soon` and are non-interactive.

### Version and dependencies

- Application version synchronized to `0.2.0` in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock` and `src-tauri/tauri.conf.json`.
- Added direct `windows 0.61.3` dependency with `Win32_Graphics_Dxgi` feature; license: MIT/Apache-2.0. It is used only for Windows DXGI read-only enumeration.
- Existing `sysinfo 0.37.2` and `@tauri-apps/api 2.13.0` remain pinned through lockfiles; their published licenses are MIT/Apache-2.0.

### Acceptance status

- Source changes and tests are complete for this refinement. Final regression tests and the `0.2.0` production build are recorded below.
- Owner visual acceptance of GPU values, drive progress/warnings, language toggle, resize/minimize behavior and keyboard navigation remains pending. Phase 1 is not self-closed.

### Final verification — 2026-12-09

- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS; 2 files, 3 tests.
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities (verified with network access).
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test -- --nocapture`: PASS; native DXGI test reported `Intel(R) Iris(R) Xe Graphics` and `Microsoft Basic Render Driver`.
- Windows CIM/Storage cross-check: NOT RUN; `Get-CimInstance`/`Get-Volume` returned `Access denied` in the managed shell and no Administrator escalation was used.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- Release smoke outside restricted GUI sandbox: PASS; title `Milan`, responsive, valid window handle, graceful close, no Vite server.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS; installer was not installed.
- `git diff --check`: PASS; only normal LF/CRLF conversion warnings.

Final artifacts for `0.2.0`:

- Executable: `src-tauri/target/release/milan.exe`, 4,529,152 bytes, SHA-256 `E4EF1B569C91A4AB5274902541DD0B794603F21E82AE5296698CE870C60B02C5`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, 1,487,652 bytes, SHA-256 `834F9F61CDCD4B2C99B15D0CCE2130C85715DE20B32B1472041CE736B9F399EB`.

Phase 1 remains awaiting the owner's final manual acceptance; it is not marked completed by this session.

## Phase 1 final acceptance review — 2026-12-09

Owner-provided manual evidence: production `0.2.0` opened successfully; Dashboard showed CPU, RAM, Windows, storage, Intel Iris Xe Graphics, Microsoft Basic Render Driver classification, CPU/RAM/storage bars, near-full C: warning and preserved Milan branding. The owner accepted the overall Phase 1 UI direction. Installer acceptance remains pending.

### Minor corrections verified

- GPU label now explicitly says `Dedicated video memory` / `Bộ nhớ đồ họa chuyên dụng`; no total GPU-memory inference is performed.
- GPU usage is explicitly shown as `Unavailable` with the DXGI limitation.
- Near-full drive progress uses the same warning color as its text/icon; the 85% threshold remains documented and tested.
- RAM values and percentage use the same binary-byte basis; displayed units are IEC.
- Remaining user-visible strings are localized VI/EN; backend technical errors are not exposed raw in the UI.
- Storage navigation remains functional; future items are explicitly non-interactive `Chưa triển khai` / `Coming soon`.

### Final verification results

- `npm ci`: PASS.
- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS; 2 files, 3 tests.
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS; 0 vulnerabilities when endpoint is reachable.
- `cargo fmt --check`: PASS.
- `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- `cargo test -- --nocapture`: PASS; DXGI test reported 2 adapters: Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- `git diff --check`: PASS; only normal LF/CRLF conversion warnings.
- C:/D free-space command: NOT RUN successfully; `fsutil`, CIM and Storage cmdlets returned Access denied in the managed shell. No Administrator escalation and no cleanup were performed.
- Runtime smoke: PASS outside restricted GUI sandbox; executable ran without Vite, title `Milan`, responsive, valid handle and graceful close. No `ERR_CONNECTION_REFUSED` or `0xC0000409` observed.
- `npm run tauri build -- --no-bundle --ci`: PASS.
- `npm run tauri build -- --bundles nsis --ci --no-sign`: PASS.
- Installer install, upgrade, launch-after-upgrade and uninstall: NOT RUN by instruction; existing application was not modified.

### Final `0.2.0` artifacts

- Executable: `src-tauri/target/release/milan.exe`, 4,529,152 bytes, SHA-256 `2375EE7A0A500C2C92EEC618D8BE3A2C66FC3BFFFB4A27FC33F61A61A5055E30`.
- NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, 1,487,251 bytes, SHA-256 `38DEB31F014CCCCECDAEB2182D8F95BCDB673A80244726AA429441C95A3D8F19`.

### Git readiness

- Branch remains `main`; baseline commit is `7c290aaa5686560fe54d53ff34a70e9bf760c237`.
- Working tree contains the Phase 1 changes and is not committed.
- The feature branch could not be created because the managed environment denied writing `.git/refs/heads`; ACLs were not changed and Git metadata was preserved.
- Expected commit excludes `node_modules`, `dist`, `src-tauri/target`, installers, executables, caches and user data; ignore checks and secret scan found no tracked forbidden artifacts or secret patterns.
- Suggested commit message: `feat: complete Milan Phase 1 device diagnostics`

Phase 1 is implementation-complete and ready for owner installer/manual acceptance, but is not marked `COMPLETED` by this session because installer upgrade/install/uninstall and final owner acceptance remain outstanding.

## Official Phase 1 closure and Phase 2 readiness — 2026-12-09

This section is the current authoritative closure record for the implementation baseline. Earlier sections remain historical records and are not rewritten.

### Phase status

- Phase 0: `COMPLETED` by owner acceptance.
- Phase 1: `COMPLETED` for the documented P1 implementation gate P1-001–P1-006.
- Version: `0.2.0`.
- Baseline commit: `cac4e8b47b545eb4b79b2e6ae90817c5be0d29fb`.
- Completion date: 2026-12-09.
- GitHub Actions: run `48326180292`, job `checks`, `completed / success`.
- Workflow: https://github.com/VuHoHaiTrieu/Milan/actions/runs/48326180292

### P1-001 to P1-006 final result

- P1-001: `PASS` — typed read-only DTO and IPC contract with explicit metric status, value, reason and timestamp.
- P1-002: `PASS` — Windows read-only OS, CPU, RAM, storage and DXGI adapter collection without Administrator permission.
- P1-003: `PASS` — typed Tauri IPC through `get_system_snapshot`; no generic shell or remote endpoint.
- P1-004: `PASS` — real-data dashboard, VI/EN localization, loading/error/unavailable/stale states, bounded refresh and accessible progress indicators.
- P1-005: `PASS` — frontend tests, Rust tests, clippy, fmt and Windows runtime smoke checks.
- P1-006: `PASS` — security/performance baseline reviewed; no telemetry, cloud, mutation, broad capability or new privilege.

### Final verification evidence

- `npm ci`: `PASS`.
- `npm run lint`: `PASS`.
- `npm run typecheck`: `PASS`.
- `npm test`: `PASS`, 2 files and 3 tests.
- `npm run build`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, 0 vulnerabilities when endpoint was available.
- `cargo fmt --check`: `PASS`.
- `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- `cargo test -- --nocapture`: `PASS`; DXGI reported Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- `git diff --check`: `PASS`.
- Runtime smoke: `PASS`; standalone release executable, responsive window, graceful close, no Vite server and no `ERR_CONNECTION_REFUSED`.
- CIM, Storage API and `fsutil`: `NOT RUN`; managed shell returned `Access denied`, with no Administrator escalation.
- GPU usage: `UNAVAILABLE`; the current DXGI query does not expose a reliable usage counter.

### Final artifacts

- Executable: `src-tauri/target/release/milan.exe`; 4,529,152 bytes; SHA-256 `2375EE7A0A500C2C92EEC618D8BE3A2C66FC3BFFFB4A27FC33F61A61A5055E30`.
- Installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`; 1,487,251 bytes; SHA-256 `38DEB31F014CCCCECDAEB2182D8F95BCDB673A80244726AA429441C95A3D8F19`.
- Installer installation, upgrade and uninstall: `NOT RUN` in this closure review; no claim of PASS is made and the existing installation was not modified.

### Phase 2 scope from the current roadmap

Phase 2 is the read-only disk analyzer. Its documented scope is limited to R02/R03:

1. Directory selection restricted to an explicitly selected local scope.
2. Background scan job lifecycle with progress and cooperative cancellation.
3. Largest-file and storage statistics reporting, distinguishing logical size from physical/reclaimable estimates.
4. Per-item permission errors and partial-result reporting.
5. No link following by default; explicit handling for symlinks, junctions, reparse points, Unicode and long paths.

Proposed implementation order, pending owner approval:

1. P2-001 — Define versioned scan DTOs, scope validation, job states and typed errors.
2. P2-002 — Implement Windows read-only directory traversal adapter with bounded concurrency and cancellation.
3. P2-003 — Implement application service and typed IPC commands/events for start, progress, cancel and result retrieval.
4. P2-004 — Implement dashboard navigation and scan results UI using real results only.
5. P2-005 — Add fixture tests for denied paths, links, Unicode, long paths, cancellation, partial results and logical-size reporting.
6. P2-006 — Run Windows runtime, performance, security and accessibility review; update ADR/status only when required.

Dependencies and risks: reuse the existing typed IPC boundary, status/error conventions, Windows platform adapter boundary and dashboard localization. New traversal code must not follow links by default, must not mutate files, must not expose generic filesystem or shell access, and must bound memory, concurrency and event volume. No new dependency is approved by this closure record. `walkdir` or another traversal dependency requires a separate compatibility/license review before installation.

Phase 2 is not started. Implementation requires separate owner approval. No tag, release, website, GitHub Pages deployment or installer publication was performed.

## Android Foundation implementation — 2026-12-09

Android Foundation was approved before Phase 2. Work is on local branch `feat/android-foundation`; no commit or push has been performed.

### A0 — Toolchain

- Android Command-line Tools `22.0` installed at `D:\MilanTools\android\cmdline-tools\latest`; official archive SHA-256 verified as `90AE805D20434428BFFCB699C290860F19BB5F66A67E6B330067E3DE801FB04C`.
- JDK `21.0.8` at `D:\JDK 21`.
- Android Platform Tools/ADB `37.0.3`.
- Android SDK Platform `35` and Tauri-generated build requirements `36`/`37.0` installed on D.
- Android Build Tools `35.0.1` and `36.0.0`.
- Android NDK `28.1.13356709` (r28b).
- Rust targets installed: `aarch64-linux-android`, `armv7-linux-androideabi`, `i686-linux-android`, `x86_64-linux-android`.
- Gradle Wrapper `9.9.2` downloaded to `D:\MilanTools\gradle-home`; no global Gradle installation was added.
- Google TV/XR licenses were not accepted. Only licenses needed by the selected Android build packages were accepted after owner confirmation.

Disk free-space evidence:

- Before SDK installation: C: `1,557,565,440` bytes; D: `182,377,426,944` bytes.
- After APK build: C: `1,523,105,792` bytes; D: `169,786,707,968` bytes.
- SDK, NDK, Gradle cache, npm cache, temporary files and Android build output were directed to D. No C: cleanup or Administrator elevation was used.

### A1/A2 — Project and platform boundary

- Tauri Android project generated at `src-tauri/gen/android` with application ID `com.vuhohaitrieu.milan`.
- Windows configuration and Phase 1 baseline were preserved.
- Windows DXGI dependency is now target-specific under `target.'cfg(windows)'.dependencies`.
- Android compiles through the shared typed DTO/IPC path and uses the non-Windows platform adapter; DXGI is not compiled for Android.
- ADR-010 records the cross-platform boundary and Android sandbox constraints.

### A3/A4 — Diagnostics and mobile UI

- Android backend uses the shared read-only `sysinfo` diagnostics path for OS, memory and storage values available to the platform.
- GPU is explicitly unsupported on Android; no fake GPU value is shown.
- Battery, CPU usage and other metrics without a verified safe source remain unavailable/not implemented.
- Mobile layout adds a bottom navigation treatment at narrow widths, safe-area padding, touch-sized navigation targets, responsive cards and no hover dependency.
- UI copy now refers to the current device instead of assuming a computer. Vietnamese and English remain available.
- No mutation, telemetry, cloud endpoint, root permission, broad filesystem permission or personal identifier collection was added.

### A5 — First APK

- Debug APK: `src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk`.
- Size: `269,320,089 bytes`.
- SHA-256: `581AF704F1421A9B0D251048A29135282CACD40B02A539D1B29B1D1F6ABF2337`.
- Application ID: `com.vuhohaitrieu.milan`.
- Version: `0.2.0`, version code `2000`.
- ABI: ARM64 (`arm64-v8a`) inside the universal-named APK.
- Minimum SDK: `24`; target/compile SDK: `37`.
- Debug APK signature: APK Signature Scheme v2 verified; no release signing key was created.
- The release unsigned APK was also generated during the build process but is not presented as installable release output.

Manifest permissions verified in the merged debug manifest:

- `android.permission.INTERNET` — Tauri WebView/local development transport.
- `android.permission.ACCESS_LOCAL_NETWORK` — debug local development transport on newer Android versions.
- Application-scoped non-exported AndroidX startup permission generated by dependencies.
- No storage, contacts, location, phone, SMS, accessibility, device-admin or all-files permission.

### A6 — Verification

- `npm ci`: `PASS`.
- `npm run lint`: `PASS`.
- `npm run typecheck`: `PASS`.
- `npm test`: `PASS`, 2 files and 3 tests.
- `npm run build`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, 0 vulnerabilities.
- Windows `cargo fmt --check`: `PASS`.
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- Windows `cargo test -- --nocapture`: `PASS`; DXGI test reported Intel Iris Xe Graphics and Microsoft Basic Render Driver.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- `npm run tauri android build -- --debug --apk --target aarch64`: `PASS`.
- `git diff --check`: `PASS`; only normal Windows LF/CRLF conversion warnings.
- `adb devices -l`: `NOT RUN` as a runtime acceptance; ADB daemon started but no physical device or emulator was connected.
- APK installation, launch, pause/resume, back behavior, refresh and real-device data verification: `NOT RUN` because no device/emulator was available and no personal phone was modified.

### Current acceptance status

Android Foundation is implementation/build complete but not marked `COMPLETED`. Real Android runtime acceptance remains pending on a physical ARM64 device or approved emulator. Phase 2 remains paused and no Phase 2 code was implemented.

## Mobile-first transition and Android artifact finalization — 2026-12-10

### Product direction

- Mobile-first, cross-platform is now the product direction: Android is the current priority, Windows remains supported, and iOS/Linux/macOS remain capability-gated.
- The direction is documented in `AGENTS.md`, `docs/PROJECT_REQUIREMENTS.md`, `docs/DEVELOPMENT_PLAN.md` and ADR-011. Phase 0/1 history and the Phase 2 gate were preserved.

### Android Foundation review

- A0–A4: `PASS` for the installed toolchain, generated Android project, typed shared boundary, read-only diagnostics path and responsive mobile UI implementation.
- A5: `PASS` for optimized ARM64 release APK generation. `NOT RUN` for physical-device installation/runtime acceptance.
- A6: local frontend, Rust Windows, Rust Android target, security and APK verification checks passed as listed below. Windows native runtime was not rerun in this task; the previously accepted Phase 1 baseline remains unchanged.

### Optimized APK

- Tauri command: `npm run tauri android build -- --target aarch64 --split-per-abi --apk --ci`.
- Unsigned build output: `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release-unsigned.apk`, `7,608,233` bytes, SHA-256 `D7F94B4615D05102A2F7E65626FCC907C6DB6D15583729442B3F2A62D36A0F41`.
- Test artifact: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`, `7,670,016` bytes, SHA-256 `F0C007E032451FFD04849BE9633EB4DAC37279F619E3616361EC1EB89994D23F`.
- Signing: debug keystore on `D:\MilanTools\android\user-home\debug.keystore`; `apksigner verify --verbose` confirmed v2 and v3 signatures. No production signing key was created or published.
- APK metadata: application ID `com.vuhohaitrieu.milan`, version `0.2.0` / version code `2000`, min SDK `24`, target/compile SDK `37`, native code `arm64-v8a`.
- Size comparison: debug APK `269,320,089` bytes versus signed ARM64 release test APK `7,670,016` bytes. The difference is attributable to debug symbols/debug packaging and ABI/build profile; no security control was disabled to obtain the release size.

### Manifest and offline boundary

- Release manifest contains `android.permission.INTERNET` and the application-scoped non-exported AndroidX startup permission.
- No storage, all-files, location, contacts, SMS, phone, accessibility, device-admin or other sensitive permission was added.
- Release `usesCleartextTraffic` is false. No remote endpoint or telemetry was added. Offline runtime is `NOT RUN` until a phone/emulator test is completed.

### Verification performed in this task

- `npm run tauri android build -- --target aarch64 --split-per-abi --apk --ci`: `PASS`; Tauri/Gradle produced ARM64 release APK.
- `aapt2 dump badging`, `aapt2 dump permissions`: `PASS`; metadata and permissions verified.
- `apksigner verify --verbose`: `PASS`; v2/v3 signatures verified.
- `zipalign -c -P 16 4`: `PASS`.
- `cargo check --target aarch64-linux-android`: `PASS` (previously verified and unchanged by this task).
- `npm run lint`, `npm run typecheck`, `npm test`, `npm run build`, Windows `cargo fmt --check`, `cargo clippy`, `cargo test`: `PASS` (previously verified and re-run where applicable).
- `npm audit --audit-level=moderate`: `PASS`, `found 0 vulnerabilities`, after retrying through the official endpoint with a writable cache at `D:\MilanTools\npm-audit-cache`.
- `adb devices -l`: `NOT RUN` as runtime acceptance; no physical device or emulator is connected.
- APK installation, launch, refresh, navigation, back behavior, pause/resume, offline operation and real-device diagnostics: `NOT RUN`.
- C/D free-space query: `NOT AVAILABLE`; `Get-CimInstance Win32_LogicalDisk` and `fsutil volume diskfree` returned Access denied in the restricted environment. No disk-free value was inferred.

### Handoff and limitations

- Owner handoff file: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`.
- The owner can copy this file to an ARM64 Android phone, open it, allow installation from the selected source if prompted, install Milan and perform the mobile acceptance checklist.
- No commit, push, merge, tag, release, public publication, Windows reinstall or Phase 2 implementation was performed.
- Android Foundation remains pending owner runtime acceptance; it is not marked `COMPLETED`.

## Continuous mobile-first development — Android Device Diagnostics — 2026-12-10

### Implementation

- Extended the shared typed `DeviceSnapshot` contract with Android device information and battery diagnostics.
- Added Android-only `jni`/`ndk-context` bridge to read framework-owned, read-only values from `Build`, `Build.VERSION` and the sticky `ACTION_BATTERY_CHANGED` broadcast.
- New dependencies: `jni 0.21.1` (MIT/Apache-2.0) and `ndk-context 0.1.1` (MIT OR Apache-2.0), both used only for Android target compilation.
- Device fields: manufacturer, brand, model, Android version, API level, supported ABI list and Rust CPU architecture.
- Battery fields: level percentage, charging status, charging source, temperature and voltage.
- Windows keeps the same native behavior and reports Android-only fields as `unavailable`; no fake values are generated.
- Dashboard now displays Device and Battery cards with Vietnamese/English labels, unavailable states and responsive layout.
- No IMEI, serial number, Android ID, advertising ID, phone number, location or sensitive permission was added.

### Verification

- Frontend `npm run lint`, `npm test`, `npm run build`: `PASS`.
- Windows `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test -- --nocapture`: `PASS`.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- Tauri Android release build for ARM64: `PASS`.
- APK manifest, metadata and permission review: `PASS`.
- APK v2/v3 signature verification and `zipalign`: `PASS`.
- `npm audit --audit-level=moderate`: `PASS`, `found 0 vulnerabilities`, using the writable D: audit cache.
- Android emulator/physical-device runtime and manual acceptance: `DEFERRED` / `NOT RUN` by owner direction.

### Current test artifact

- Path: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-Android-arm64-test.apk`.
- Size: `7,719,168` bytes.
- SHA-256: `2003904D97631F50D857E60BE5DBBC75B2E6F4DB594DEF4033F7C2B9CFB705EC`.
- Application ID: `com.vuhohaitrieu.milan`.
- ABI: `arm64-v8a`; min SDK `24`; target/compile SDK `37`; version `0.2.0` / code `2000`.
- Test signing uses the existing debug keystore on D; no production signing key was created or committed.

### Scope status

- Android Device Diagnostics implementation: `IMPLEMENTED`, automated verification `PASS`, runtime acceptance pending.
- Battery Diagnostics implementation: `IMPLEMENTED`, automated verification `PASS`, runtime acceptance pending.
- Phase 2 Storage Analyzer: not started in this checkpoint; remains the next approved milestone after this diagnostics checkpoint.
- Checkpoint commit: `f914127a47e5aec51a5099c485f7fe693db6ec8a`, message `feat: establish Milan mobile-first Android foundation`.
- Pushed to `origin/feat/android-foundation`. No merge, release or public APK publication was performed.
- GitHub CI was not triggered by the feature-branch push because the current workflow triggers only on `main` pushes and pull requests; no pull request was created in this task.

## Phase 2 Storage Analyzer & CI checkpoint — 2026-12-10

### Baseline and implementation

- Baseline branch: `feat/android-foundation`, working tree was clean before this task, origin points to the Milan GitHub repository.
- Added shared serializable scan contracts: opaque `ScanScope`, `ScanRequest`, `ScanProgress`, `ScanEntry`, `ScanResult`, `ScanStatus` and `ScanJob`.
- Added read-only storage lifecycle commands: capability query, scope registration, start, status query and cancellation.
- Windows traversal uses the standard library, an explicit canonical directory scope, a bounded stack, top-N limits, bounded error retention, saturating byte aggregation and cooperative cancellation. Symlinks are skipped and permission/metadata errors become partial-result diagnostics.
- Added a frontend Storage Analyzer panel with real scan results, progress counters, cancellation, partial-result and error states. No cleaner or mutation action was added.
- Android rejects filesystem paths at the storage boundary. SAF picker/ContentResolver traversal remains `PARTIAL` and requires a native Android implementation plus runtime verification; no broad storage permission was added.

### CI

- Updated `.github/workflows/ci.yml` to run on `main`, `feat/**` and pull requests.
- Added concurrency cancellation and an Android static check/build job for `aarch64-linux-android`. No Android emulator or real-device runtime is claimed by CI.
- Draft PR creation and CI execution remain pending the post-change push; no merge, release, tag or publication was performed in this checkpoint.

### Verification in this checkpoint

- `npm run lint`: `PASS`.
- `npm test`: `PASS`, 2 files / 3 tests.
- `npm run build`: `PASS`.
- `cargo fmt`: `PASS` (run with the D: toolchain).
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: `PASS`.
- Windows `cargo test --all-targets`: `PASS`, 3 tests.
- Android `cargo check --target aarch64-linux-android`: `PASS`.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: `PASS`.
- Android emulator and real-device storage acceptance: `NOT RUN`; no device/emulator was connected.
- Performance measurements on a large fixture, Android SAF runtime, and Windows packaged runtime: `NOT RUN` in this checkpoint.

### Local artifacts

- Android ARM64 unsigned APK: `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release-unsigned.apk`, `7,706,769` bytes, SHA-256 `E6E2D2C4DD66F8E67E38177ED9F5127AE885F199D807F187BB4962ADD56B34C5`.
- Windows production executable: `src-tauri/target/release/milan.exe`, `4,586,496` bytes, SHA-256 `9A3B21E31D3ED7D616441C96291F3AEF5101502D59AE25EEEAB1374972D1244C`; Tauri production compilation `PASS`.
- Windows NSIS installer: `src-tauri/target/release/bundle/nsis/Milan_0.2.0_x64-setup.exe`, `1,508,921` bytes, SHA-256 `5A8E5F1BCEA1D41C1792961E650E43D9AE8894AAFAA425E20D74A224A953F8C4`; build `PASS`, not installed or published.
- Windows MSI bundling: `FAIL` in WiX `light.exe` with `LGHT0001` filename/volume syntax error; the executable itself was already built successfully. The NSIS path is the verified installer path for this checkpoint.

### Known limits and next task

- The current UI still accepts a user-entered Windows directory path; the backend canonicalizes and validates it before creating an opaque scope. A native folder picker should replace this input before release acceptance.
- Android Storage Access Framework picker and provider traversal must be implemented before P2-002/P2-006 can be marked complete.
- Next task: implement the Android SAF scope adapter and add provider/fixture tests, then create/reuse a Draft PR and verify CI.

### Git checkpoint after implementation

- Commit: `90f1195b263e1b38bfb7d003ec7d0445c620f564` (`feat: implement Phase 2 read-only storage analyzer`).
- Push: `PASS` to `origin/feat/android-foundation`.
- GitHub Actions: `NOT VERIFIED` from this environment because GitHub web/API access was unavailable after push. Do not treat this as CI PASS.
- Draft PR: not created; GitHub CLI is not installed. Manual URL: `https://github.com/VuHoHaiTrieu/Milan/compare/main...feat/android-foundation?expand=1&title=Phase%202%20Storage%20Analyzer`.

## Phase 2 Android SAF implementation checkpoint - 2026-12-10

### Implementation status

- Android Storage Access Framework is now implemented for the approved read-only scope: `ACTION_OPEN_DOCUMENT_TREE`, persisted read permission, opaque `content://` scope, cancellation request, and activity-result polling.
- Traversal uses `ContentResolver` and `DocumentsContract` metadata only. Milan does not convert the URI to a filesystem path, request broad storage permission, read file contents, upload data, or mutate provider state.
- Provider results are mapped to the shared typed scan lifecycle with progress, bounded top-N files/directories, unknown sizes, duplicate document protection, partial results and bounded errors.
- Windows behavior remains the existing canonical, read-only adapter. Android filesystem paths are rejected at the backend boundary.
- Android cancellation is cooperative: it is checked between provider operations and cannot interrupt a provider call that is blocked by the OS/provider.

### Verification

- `npm run lint`: PASS.
- `npm run typecheck`: PASS.
- `npm test`: PASS (2 files, 3 tests).
- `npm run build`: PASS.
- `npm audit --audit-level=moderate`: PASS, 0 vulnerabilities (previously verified).
- Windows `cargo fmt --check`: PASS.
- Windows `cargo clippy --all-targets --all-features -- -D warnings`: PASS.
- Windows `cargo test --all-targets`: PASS (3 passed, 0 failed).
- Android `cargo check --target aarch64-linux-android`: PASS.
- Android `cargo clippy --target aarch64-linux-android --all-targets -- -D warnings`: PASS.
- Tauri Android ARM64 release build: PASS; Gradle 9.9.2 downloaded to a D: cache. Kotlin daemon emitted a Windows filename-syntax error and Gradle completed with the fallback compiler.
- APK `apksigner verify --verbose`: PASS (v2/v3); `zipalign`: PASS.
- Android device/emulator runtime, SAF provider traversal, picker cancellation and manual acceptance: NOT RUN; no device/emulator was connected.
- GitHub Actions: NOT VERIFIED from this environment; GitHub web/API access is unavailable.

### Current Phase 2 test artifact

- Path: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`.
- Size: `7,809,280` bytes.
- SHA-256: `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.
- Application ID: `com.vuhohaitrieu.milan`; ABI: `arm64-v8a`; min SDK: `24`; target/compile SDK: `37`; version: `0.2.0` / code `2000`.
- The artifact uses the existing Android debug keystore for local testing only. It is not a production release and is not tracked by Git.

### Security and acceptance

- Manifest review remains PASS: only the existing `INTERNET` and AndroidX-generated non-exported startup permission are present; no storage/all-files permission was added. Cleartext traffic remains disabled by configuration.
- No telemetry, cloud endpoint, generic shell executor, cleaner, deletion, mutation or Phase 3 source was added.
- Phase 2 implementation status: `IMPLEMENTED_STATIC`; Phase 2 acceptance status: `DEFERRED` until owner device/emulator runtime verification and CI evidence are available.
- The earlier Windows MSI WiX `LGHT0001` issue remains a known packaging limitation; NSIS is the verified Windows installer path.

### Environment limitation

- The existing `D:\MilanTools\gradle-home` cache could not be opened by this execution context. A project-local `D:\io\TroLyThietBi\Milan\.gradle-home` cache was used instead and is excluded by `.gitignore`; no ACL or Administrator change was made.

## Phase 2 final acceptance review / Phase 3 readiness — 2026-12-10

### Kết luận và phạm vi bằng chứng

- Phase 0/1 giữ nguyên hồ sơ `COMPLETED`. Phase 2: **NOT ACCEPTED — lỗi triển khai còn mở, runtime BLOCKED, CI FAIL**. `IMPLEMENTED_STATIC` ở checkpoint trước chỉ mô tả mã nguồn/build đã tồn tại, không phải đủ tiêu chí nghiệm thu.
- Review này thay thế các khẳng định trước đó về bounded traversal/top-N/progress đã hoàn chỉnh. Không thay đổi roadmap, kiến trúc hoặc tiêu chí nghiệm thu.
- Không sửa mã chức năng, không thêm dependency/test, không rebuild, cài/gỡ ứng dụng, xóa dữ liệu, nâng quyền, commit/push hoặc triển khai Phase 3 trong review này. Công việc sửa lỗi và bổ sung regression tests vẫn chưa hoàn thành, không được báo cáo PASS.
- Đã đọc tài liệu, kiểm tra mã Rust/React/Kotlin, workflow và cấu hình bảo mật. Các lỗi dưới đây là bằng chứng phân tích mã tĩnh, không phải kết quả runtime giả định.

### Git và môi trường

- Branch: `feat/android-foundation`; HEAD: `33d73520afc76f116fcebfb4f7f8ce3859898318`.
- Working tree sạch khi bắt đầu. `git ls-remote origin refs/heads/feat/android-foundation` trả cùng SHA; origin là `https://github.com/VuHoHaiTrieu/Milan.git`. Không fetch/push hoặc sửa Git metadata.
- `git diff --check` trước và sau thay đổi: PASS (exit 0; có cảnh báo LF/CRLF của Git, không có whitespace error). Working tree cuối có đúng 3 file tài liệu modified: README, PROJECT_STATUS và ARCHITECTURE_DECISIONS; không có file untracked mới. Mã nguồn/lockfiles/artifact không đổi.
- Ổ C còn khoảng 0,64 GiB lúc kiểm tra đầu, 0,548 GiB tại 02:06 giờ Việt Nam; ổ D còn khoảng 145,556 GiB. Không suy diễn nguyên nhân dung lượng giảm và không tự dọn ổ C.
- Phiên shell hiện tại có TEMP/TMP trên C; ANDROID_HOME, ANDROID_USER_HOME, ANDROID_AVD_HOME, GRADLE_USER_HOME, CARGO_HOME và RUSTUP_HOME chưa được đặt trong process environment. Điều này không phủ nhận hồ sơ terminal trước đây, nhưng không thể giả định phiên hiện tại đã dùng cache trên D. Các lệnh kiểm tra SDK dùng đường dẫn D tuyệt đối; ADB được gọi với ANDROID_USER_HOME trên D.
- Dừng phần sửa/build/test Android nặng theo ràng buộc an toàn dung lượng đã được chủ dự án yêu cầu. Cần khôi phục khoảng trống ổ hệ thống và xác minh lại toàn bộ cache/temp trên D trước khi tiếp tục. Không có ngưỡng dung lượng nghiệm thu chính thức trong tài liệu; đây là quyết định phòng ngừa khi ổ hệ thống còn dưới 1 GiB, không phải thay đổi gate sản phẩm.

### GitHub Actions — bằng chứng mới

- API công khai truy cập được: query runs theo đúng HEAD và query jobs thành công. Run ID `48380028206`, trạng thái `completed`, kết luận `failure`.
- URL: https://github.com/VuHoHaiTrieu/Milan/actions/runs/48380028206
- Windows job `checks`, ID `148575193198`: **PASS**. Các step `npm ci`, lint, typecheck, frontend tests, frontend build, fmt, clippy và Rust tests đều `success`. Đây là bằng chứng CI của baseline, không phải lần chạy local mới. Workflow này không chạy Tauri Windows production build/runtime.
- Android job `android-static`, ID `148575192438`: **FAIL** tại `Set up Android SDK`. Install build dependencies, npm ci, Android Rust check và ARM64 APK build đều `skipped`, không phải PASS.
- URL job lỗi: https://github.com/VuHoHaiTrieu/Milan/actions/runs/48380028206/job/148575192438
- Check annotations chỉ có cảnh báo Node 20/action deprecation; chưa có bằng chứng cho thấy đó là nguyên nhân lỗi SDK. API download job logs trả HTTP 403; trang HTML công khai yêu cầu đăng nhập để xem log. Không thay workflow theo phỏng đoán.
- Để xác định nguyên nhân gốc: chủ dự án đăng nhập GitHub, mở job trên, mở step `Set up Android SDK` và gửi log lỗi (che credential nếu có). Hoặc dùng `gh run view 48380028206 --repo VuHoHaiTrieu/Milan --log-failed` trong phiên GitHub CLI đã được chủ dự án xác thực. `gh` không được tìm thấy trong PATH phiên này; không cài hoặc lấy token.

### Runtime và artifact

- `D:\MilanTools\android\sdk\platform-tools\adb.exe devices -l`: lệnh thành công, danh sách trống. Chưa cài hoặc khởi chạy APK.
- SDK trên D không có `emulator` hoặc `system-images`; không có AVD tại Android user-home trên D hoặc `.android/avd` mặc định của user, không tìm thấy lệnh emulator trong PATH hay process emulator/qemu đang chạy. Không khẳng định đã tìm mọi đường dẫn trên máy.
- Android startup/crash, SAF picker, cancel/deny, restart/persisted grant, revoked grant, real scan, progress/cancel/partial/top-N/unknown-size, provider faults, Unicode/empty folder và accessibility runtime: **NOT RUN**, do chưa có target kiểm thử.
- APK r2 vẫn tồn tại: `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`.
- `Get-Item` và `Get-FileHash -Algorithm SHA256`: **PASS**, 7.809.280 bytes; SHA-256 `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.
- `aapt dump badging`: version `0.2.0`, versionCode `2000`, minSdk `24`, target/compile SDK `37`, ABI `arm64-v8a`, application ID `com.vuhohaitrieu.milan`.
- `aapt dump permissions`: `INTERNET` và `com.vuhohaitrieu.milan.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`; không broad storage permission. Không có APK mới; chữ ký/zipalign giữ bằng chứng checkpoint trước, không chạy lại hay tuyên bố đã kiểm tra mới.

### Ma trận nghiệm thu Phase 2

PASS dưới đây luôn ghi rõ giới hạn static/CI; không thay thế native runtime.

| Tiêu chí | Trạng thái | Bằng chứng / phần thiếu |
|---|---|---|
| R02 — metadata read-only, không content I/O, shell hoặc mutation | PASS (static) | Kotlin query ID/name/MIME/size; Rust đọc metadata; không thấy content-read/write/delete/upload trong scan path. Chưa xác minh hành vi runtime/provider |
| Android không broad storage permission | PASS (artifact) | `aapt dump permissions` trên APK r2 |
| Typed IPC và opaque scopes | PASS (cấu trúc) | DTO TypeScript/Rust, scope registry; typed error/schema-version/strict unknown-field validation còn thiếu, chưa đạt trọn P2-001 |
| Scope invalid/stale và denied entries | NOT RUN (fixtures) | Có kiểm tra registry, nhưng không có test stale scope/provider denied |
| Windows symlink/junction/path escape/TOCTOU | NOT RUN (fixtures) | Có `is_symlink`, chưa chứng minh reparse/race confinement; không coi canonicalization là đủ |
| Tiến độ trực tiếp trong scan | FAIL (static) | Rust và Kotlin chỉ gán counters vào payload/job khi scan kết thúc |
| Bounded memory/concurrency/top-N | FAIL (static) | Vectors/JSON arrays gom toàn bộ rồi mới truncate; stack, seen IDs, scope/job maps, worker creation chưa có quota |
| Picker cancel/deny/error và polling lifecycle | FAIL (static) | Cancel trả về như chưa có kết quả; SecurityException bị nuốt; timer chọn thư mục không cleanup khi unmount |
| Persisted grant sau restart | NOT RUN | Có takePersistableUriPermission; không có khôi phục selected scope vào phiên mới; scope registry chỉ nằm trong RAM |
| Revoked permission/provider failure | FAIL (static) | Outer catch Kotlin chỉ thêm lỗi, không đổi inaccessible/partial; Rust chuyển payload hợp lệ thành Completed |
| Cancellation và partial results | FAIL (static), runtime NOT RUN | Cờ hủy Kotlin dùng chung, reset lúc bắt đầu; lỗi bridge cancel bị bỏ qua; chưa test cancel-before-start/concurrent jobs |
| R03 — logical vs physical/reclaimable | FAIL (UI static) | Có size metadata nhưng UI chỉ ghi dung lượng đã biết, thiếu giải thích logical/physical và ảnh hưởng hard links/sparse/compressed |
| Top-N kết quả và unknown size/provider metadata | NOT RUN (fixtures) | Có sort/truncate cuối và null size, không có kiểm thử; largestDirectories không tính aggregate size |
| Empty/error/cancelled states, VI/EN và a11y | FAIL (static), runtime NOT RUN | Status hiển thị raw English; job.error/result.errors không được trình bày; empty list không có trạng thái rõ; có label/status/alert nhưng chưa kiểm tra bàn phím/TalkBack/contrast |
| Provider fixtures, Unicode/long paths, bounded errors | NOT RUN | Không tìm thấy SAF unit/instrumentation test trong source; Rust storage chỉ có relative-path và simple fixture test |
| Existing lint/typecheck/tests/build/fmt/clippy | PASS (Windows CI baseline) | Job `checks` success; không chứng minh đầy đủ coverage Phase 2 |
| Android build CI | FAIL | SDK setup thất bại, build skipped |
| Android native acceptance và benchmark | BLOCKED | Không có target sẵn có; disk C không an toàn cho thêm toolchain/build |

### Lỗi đã xác định và hướng khắc phục — chưa thực hiện

1. `src-tauri/src/storage.rs::run_scan`, `MainActivity.kt::scanMilanTree`: publish progress định kỳ có giới hạn tần suất, snapshot nhất quán; thêm test quan sát progress trước terminal và partial sau cancel.
2. Giới hạn thực sự top-N trong lúc duyệt, queue/visited-ID/path lengths, số worker, retention của jobs/scopes; khi đạt quota trả partial + lý do thay vì mất dữ liệu im lặng. Test tập lớn, bounded errors và bộ nhớ; không chỉ assert độ dài kết quả cuối.
3. Trả typed picker outcome pending/selected/cancelled/error, không nuốt SecurityException; lifecycle timer không overlap, cleanup khi unmount. Permission bị thu hồi phải Failed hoặc Partial tùy dữ liệu đã đọc, không Completed/full rỗng.
4. Cancellation theo job, không reset mất yêu cầu cancel-before-start; không bỏ qua lỗi JNI; xác minh provider operation đang chặn và thông báo giới hạn. Test nhiều job không hủy nhầm nhau.
5. Scope persistence cần giữ/khôi phục tham chiếu được cấp và xác minh lại grant, không tự mở rộng quyền. Windows cần kiểm tra root/reparse/identity khi dùng; thêm fixture thay directory bằng link giữa validate/use. Chưa chứng minh exploit runtime, nhưng hiện không đủ bằng chứng fail-closed confinement.
6. `commands.rs::request_android_scan_scope` gọi bridge đồng bộ; `platform.rs` chờ `recv()` sau `run_on_main_thread` không có timeout. Có nguy cơ block/deadlock phụ thuộc dispatch thread; chưa tái hiện. Cần tách worker/async đúng thread và có integration test, không tuyên bố đã xác minh crash.
7. Storage UI: dịch toàn bộ lifecycle, hiển thị error/empty/partial/unknown-size chính xác, giải thích logical size khác physical/reclaimable; không gọi danh sách directory có size null là ranking dung lượng đã xác minh.
8. Test `scans_fixture_without_mutation` hiện hết vòng chờ có thể thoát mà không assert terminal, và không kiểm tra nội dung fixture sau scan. Cần timeout failure rõ ràng, fixture riêng cho từng case, assert bảo toàn dữ liệu; thêm các test còn thiếu ở ma trận.
9. CI SDK setup: cần log lỗi trước khi chọn sửa action/download/version. Không suy diễn warning deprecation thành root cause.

Các mục này chưa sửa trong review do blocker dung lượng/build validation. Không đánh dấu nhiệm vụ sửa lỗi hoặc bổ sung regression test đã hoàn thành. APK r2 không chứa bất kỳ bản sửa nào kể trên.

### Security và kiểm soát Git

- Không thấy generic shell, telemetry, network request hay file-content I/O trong các đường scan được rà soát. Đây là source review, không phải network capture hoặc security certification.
- SAF có thể hiển thị cloud-backed provider theo Android; metadata query không chứng minh provider hoàn toàn offline. Cần kiểm thử local provider và đánh giá giới hạn chọn provider trước khi cam kết local-only end-to-end. Tham khảo [Android SAF](https://developer.android.com/training/data-storage/shared/documents-files).
- App manifest vẫn có INTERNET; CSP còn cho phép localhost Vite trong cấu hình chung. Không tuyên bố network bị OS cấm. Cần review tách CSP development/production, không thay đổi bừa trong phiên này.
- `.gitignore` thực tế loại trừ node_modules, dist, .cargo-target, .gradle-home, src-tauri/target, Android app/build và local.properties; lockfiles package-lock.json/Cargo.lock được theo dõi. Không thấy APK/exe/keystore/jks/.env trong kết quả `git ls-files` theo các mẫu đó. Đây không phải quét secret toàn bộ lịch sử Git.

### Phương án emulator CI — đánh giá, chưa chạy

- Có phương án hợp lệ dùng GitHub-hosted Ubuntu với KVM và x86_64 emulator; thiếu điện thoại thật không phải blocker vĩnh viễn. [Tài liệu android-emulator-runner](https://github.com/ReactiveCircus/android-emulator-runner) mô tả emulator, KVM và instrumentation tests.
- APK r2 chỉ ARM64; không giả định chạy trên emulator x86_64. Cần build APK/test APK phù hợp x86_64, chọn system image đã xác minh khả dụng (ví dụ API 35 cho compatibility), fixture DocumentsProvider trong test source set, không đưa provider/test data vào production.
- Ma trận: launch/no-crash; system picker select/cancel; persisted READ không WRITE sau process restart; revoked grant; empty/Unicode/unknown/invalid metadata; denied cursor/query exception; progress/cancel/partial/top-N; counter trong fake provider xác nhận không gọi openDocument/write/delete; latency và memory. Thêm smoke với DocumentsUI/provider hệ thống vì fixture không thay native integration.
- CI hiện chỉ push/PR, không có workflow_dispatch hoặc emulator job. Không tự push, tạo PR hay kích hoạt thay đổi remote trong nhiệm vụ này. Cấu hình KVM theo hướng dẫn có thao tác sudo trên runner disposable: cần chủ dự án duyệt rõ trước khi dùng; không thực hiện nâng quyền trên máy hiện tại, không dùng runner trả phí.
- Cần chủ dự án chọn cung cấp thiết bị test hoặc phê duyệt nhiệm vụ CI runtime riêng (workflow + push theo review), đồng thời cung cấp log SDK và xử lý khoảng trống ổ C. Không cài system image/Android Studio/emulator mới ở local.

### Phase 3 readiness — chỉ kế hoạch chờ duyệt

## Mandatory visualization recovery — 2026-12-10

The V2 design references were read directly, including all 16 PNG files and `README.txt`. The implementation now includes reusable SVG/CSS visualization components in `src/components/visualization.tsx`: `RadialGauge`, `StorageDonut`, `ResourceHistoryChart`, `BatteryIndicator`, `StorageTreemap`, `RankedFileList` and `StatusIndicator`.

- Overview uses real CPU/RAM gauges, real GPU/battery summaries and storage donuts. Unknown values remain unavailable; full drives use warning semantics.
- Resources is a separate navigation view. CPU/RAM history uses a 60-sample in-memory buffer populated only by real snapshot polling; fewer than two samples shows a collecting state.
- Storage results now provide real-result search/sort, proportional observed-size treemap and ranked list. The UI labels results as observed top-N and never treats logical size as reclaimable space.
- Optimization is connected to the last real scan job and bounded audit journal. Candidate discovery remains default-deny; no fake candidates, health score or mutation control is exposed.
- Windows native folder selection now uses the official Tauri dialog plugin with `dialog:default`; Android remains on SAF. No shell or broad filesystem permission was added.

Verification: `npm run lint`, `npm test` (4 files / 10 tests), `npm run build`, Cargo fmt/clippy/test all PASS after integration. `npm install` reported 0 vulnerabilities during dependency installation, but a separate `npm audit` request later hit the registry audit endpoint error and is not treated as verified PASS. Responsive screenshot evidence is BLOCKED because no browser/screenshot automation is installed; reference images are not committed as runtime backgrounds. Native WebView2 startup remains FAIL with `0x800700AA` from repeated smoke checks. Phase 2 and Phase 3 remain not accepted.

## Accelerated checkpoint — Phase 3 read-only foundation — 2026-12-10

The owner-approved accelerated track now includes `src-tauri/src/policy.rs` and typed IPC for a versioned rule catalog, metadata-only candidate discovery, immutable previews, one-time approval validation and a bounded in-process audit journal. There is no delete, move, rename, content I/O or mutation executor.

- The rule catalog is versioned, provenance-aware and default-deny; no production rule is enabled without an app-owned provenance contract.
- Candidate discovery only consumes metadata from an existing scan result. Unknown sizes and arbitrary personal folders are not classified as candidates.
- Preview records bind scope, candidate IDs, target identities, policy version, session and expiry. Approval rejects replay, wrong session/scope, changed targets and expiry.
- Audit retention is bounded to 256 events and contains no file content or mutation-success claim.
- The Optimization UI is explicitly read-only and does not show fake health scores, reclaimable bytes or a cleanup action.

Verification: frontend lint/test/build PASS; Rust fmt/clippy PASS; Rust tests PASS (16 library tests, Windows integration 7 PASS / 1 ignored fixture-dependent); Phase 3 denial tests for unauthorized, path escape, changed target, expiry and replay PASS. `npm audit` BLOCKED because the registry audit endpoint errored and npm could not write its cache log. `npm run milan` reached the real Tauri executable twice but native startup FAILed with WebView2 `HRESULT 0x800700AA` (resource in use); no Milan process or port 1420 remained afterward. Phase 2 remains NOT ACCEPTED because Android runtime/CI APK and interactive native gates remain open. Phase 3 is `IMPLEMENTED_READ_ONLY_FOUNDATION`, not accepted.

Gate vào Phase 3: Phase 2 sửa các lỗi bắt buộc, đủ fixture coverage, Windows regression, Android emulator/device runtime và CI đạt; chủ dự án nghiệm thu. Hiện **chưa đủ điều kiện bắt đầu**.

Roadmap chính thức chỉ định **P3 — Rule scanner, policy, preview, journal**, requirement **R04**, gate **deny/expired/race, chưa mutation thật**. Không có bộ task P3-001… được định nghĩa sẵn trong DEVELOPMENT_PLAN. Các mã dưới đây là **đề xuất phân rã**, không tự nhận là task ID đã phê duyệt và không sửa roadmap.

| Task đề xuất | Phạm vi | Acceptance gate |
|---|---|---|
| P3-001 | Rule catalog read-only, provenance và allowlist theo platform | Mỗi rule có nguồn, version, lý do, scope/exclusions; không phân loại bằng size/age/extension đơn lẻ; không suy ra thư mục SAF tùy ý là cache; chủ dự án duyệt danh mục |
| P3-002 | Typed cleanup candidates từ metadata trong scope được cấp | Có candidate/rule/scope identity, logical size, unknown/physical status, risk/reason; stale/invalid/unknown fields bị từ chối; không file-content read hoặc mutation |
| P3-003 | Backend policy engine và typed action registry | Default deny; chỉ discovery/preview/approval-validation; không đăng ký shell hoặc executor xóa; tài liệu/OS/credentials/cloud placeholder/unknown app data fail closed; có authorized/unauthorized/denied tests |
| P3-004 | Immutable cleanup preview | Plan ID, rule version, scope/target identities, expiry, exclusions, size estimate và giới hạn recovery; UI không sửa được plan đã tạo; target thay đổi làm invalid, không âm thầm thay plan |
| P3-005 | Approval validation, không execution | Xác nhận UI riêng, bind plan/session/scope/expiry/nonce; deny replay/expired/wrong-session/wrong-plan/changed-target; race dẫn tới reject; approval không tự cấp bởi chat/AI |
| P3-006 | Audit journal cục bộ cho discovery/preview/decision | Operation ID, trạng thái và lý do, retention/redaction; chỉ ghi app-owned audit data, không ghi vào scan roots; failure/disk-full không tạo success giả. Nếu cần SQLite/dependency mới phải review riêng |
| P3-007 | Fixture/integration/UI review và cập nhật docs | Unauthorized/denied/expired/replay/changed-target/path escape/race tests; dữ liệu fixture bất biến; không delete/move/rename/restore executor; Android permission constraints và Windows regression, VI/EN/a11y |

Thứ tự: P3-001 → P3-002 → P3-003 → P3-004 → P3-005 → P3-006 → P3-007; tests viết cùng từng task, không dồn cuối. Tái sử dụng typed IPC, platform adapter, scope/job lifecycle sau khi sửa Phase 2, format/i18n và scan UI patterns. Không tái sử dụng các bảo đảm an toàn chưa được kiểm chứng. Không cần thay framework; domain/policy thuần, adapter hệ điều hành nằm ngoài domain, không scaffold module rỗng.

Quyết định chờ chủ dự án: phương án Android runtime; log lỗi CI; phương án dung lượng C; acceptance Phase 2 sau remediation; phê duyệt task breakdown/rule allowlist/journal retention và version cho Phase 3. Không Phase 4/5, mutation, cleanup thật, AI, release hoặc deploy.

## Phase 2 remediation & environment recovery — 2026-12-10

Đây là kết quả triển khai tiếp theo sau review ở trên; giữ nguyên lịch sử review, không đổi acceptance gate. Branch `feat/android-foundation`, HEAD `33d73520afc76f116fcebfb4f7f8ce3859898318`, version `0.2.0`. Ba tài liệu dirty từ review trước được bảo toàn. **Phase 2: REMEDIATION_PARTIAL / NOT ACCEPTED**; mã nguồn đã sửa nhưng chưa đóng gói lại hoặc nghiệm thu Android runtime. Không commit/push, Phase 3, cleanup mutation, nâng quyền, cài emulator hay đổi cấu hình hệ thống.

### ENV-001 — dung lượng và môi trường

| Phép đo chỉ đọc | C trống (GiB) | D trống (GiB) |
|---|---:|---:|
| Đầu lượt remediation | 0.553 | 145.555 |
| Cuối lượt, khoảng 14:43 UTC+07 | 1.016 | 146.119 |

Dung lượng thay đổi trong phiên; không quy phần tăng này cho việc dọn dẹp của agent. Không xóa cache/artifact/dữ liệu có sẵn. C vẫn quá ít headroom để chạy native packaging nặng; không thể coi vấn đề ổ C đã được khắc phục hoàn toàn. Chỉ chạy kiểm tra incremental single-job bằng cache D, frontend build và JVM compiler giới hạn heap 256 MiB. Không chạy production Gradle/Tauri build.

Khảo sát dung lượng logic (không phải dung lượng vật lý/reclaimable; thư mục lồng nhau không cộng hai lần):

| Vị trí | GiB logic quan sát |
|---|---:|
| User TEMP trên C | 0.276 |
| User `.cargo` trên C | 0.167 |
| User npm-cache trên C | 0.314 |
| `D:\MilanTools` tổng | 6.978 |
| Android dưới MilanTools / SDK NDK | 3.008 / 2.122 |
| MilanTools cargo-home / rustup | 0.682 / 1.844 |
| MilanTools gradle-home / npm-cache / downloads / temp | 1.261 / 0.034 / 0.145 / 0.007 |
| Repository `.cargo-target` / `.gradle-home` | 6.545 / 1.238 |
| Repository `src-tauri/target` | 19.830 |
| Android `app/build` / repository node_modules | 0.758 / 0.102 |
| Thư mục Installers | 0.022 |

User `.gradle` trên C không tồn tại tại lần kiểm tra. Không duyệt toàn bộ dữ liệu cá nhân để kết luận nguyên nhân đầy C; các cache C đã đo không giải thích toàn bộ dung lượng ổ đĩa.

`scripts/Use-MilanDevEnvironment.ps1` chỉ cấu hình process khi dot-source: TEMP/TMP vào `.milan-test-temp`, Cargo/Rustup, npm cache vào `.npm-cache`, Android SDK/NDK/user-home/AVD, JDK và PATH trên D; Rust output `.cargo-target`, Gradle cache `.gradle-home` hiện có của repository. Không `setx`, Registry, machine/user environment, di chuyển toolchain hay dừng Java daemon của người dùng. Terminal mới phải dot-source lại; không tuyên bố đã sửa cấu hình toàn hệ thống. Các thư mục tạm/cache của helper bị ignore và chỉ được tạo trong repository trên ổ D.

Toolchain thực dùng: Rust/Cargo 1.100.1; Node 22.19.0; npm 10.9.3; JDK 21.0.8; cached Kotlin compiler 2.2.10; cached Gradle 9.9.2; AGP cấu hình 9.5.2; NDK 28.1.13356709. SDK inventory: platform-tools 37.0.3, build-tools 35.0.1 và 36.0.0, platforms 35/36/37.0/37.2. Không cài mới các toolchain này. Compile-only activity dùng Android API jar thật tại `platforms/android-37.0/android.jar`, không mock framework.

Chỉ tải test jars đã được dependency test hiện có yêu cầu: JUnit 4.13.2 (EPL-1.0), Hamcrest Core 1.3 (New BSD), khoảng 430 KiB, vào `D:\MilanTools\downloads\phase2-test-jars`. Nguồn Maven Central qua HTTPS, đối chiếu checksum công bố; SHA-1 lần lượt `8AC9E16D933B6FB43BC7F576336B8F4D7EB5BA12` và `42A25DC3219429F0E5D060061F71ACB49BF010A0` (không gọi đây là xác minh chữ ký). License theo [JUnit POM](https://repo.maven.apache.org/maven2/junit/junit/4.13.2/junit-4.13.2.pom) và [Hamcrest parent POM](https://repo.maven.apache.org/maven2/org/hamcrest/hamcrest-parent/1.3/hamcrest-parent-1.3.pom). Không thêm dependency production, không đổi lockfiles.

### Trạng thái từng task và nguyên nhân khắc phục

| Task | Trạng thái | Thay đổi / bằng chứng / phần còn thiếu |
|---|---|---|
| ENV-001 | PARTIAL | Đã đo cache, cấu hình process D và dùng cache hiện có; C còn khoảng 1 GiB, chưa đủ an toàn cho native build nặng |
| P2-R01 Resource bounds | PASS ở source/unit/fixture | Thay accumulate-then-truncate bằng bounded top-N ngay trong traversal; quota worker/history/scope/queue/entries/errors, lifecycle release; chưa có benchmark RAM Android |
| P2-R02 Windows confinement | PARTIAL | Pin ancestor handles, root identity, reject reparse/cloud/network namespace; junction/replace/busy/Unicode/long-path tests PASS; symlink fixture FAIL 1314, chưa chứng minh mọi race |
| P2-R03 SAF correctness | PARTIAL | Token từng job, typed picker outcomes, permission revoked thành Failed + giữ partial, lỗi provider rõ ràng, READ grant opaque; 11 JVM fixtures PASS và activity compile PASS; runtime NOT RUN |
| P2-R04 Progress/UI | PARTIAL | Progress live throttle, polling serial/cleanup/retry, localized errors/empty/partial/cancel, logical-vs-physical; frontend tests PASS; keyboard/TalkBack/contrast/runtime NOT RUN |
| P2-R05 Regression | PARTIAL | Test quota/concurrency/cancel-before-start/revoked/provider/stale/long-path và sửa fixture timeout phải FAIL; tổng Windows suite còn FAIL do symlink prerequisite |
| P2-R06 GitHub Actions | PARTIAL | Run mới 48507404036: setup SDK, diagnostics và dependency install PASS; Android APK build FAIL; job log API trả 403 |
| P2-R07 Verification/artifacts | PARTIAL | Frontend/Rust lint/check, JVM fixture/compile và Windows confinement PASS; CI Android build FAIL; artifact remediation/signature/zipalign/runtime NOT RUN |

Giới hạn triển khai: 2 active jobs, 8 retained jobs tổng, 16 scopes với TTL 600 giây; top-N tối đa 100 (UI yêu cầu 20), 100 issues, queue 256, path/ID length 2,048 theo đơn vị implementation. Windows tối đa 100,000 entries và 64 ancestor handles; SAF tối đa 4,096 distinct IDs và 100,000 callback entries. Chạm quota có lỗi/partial rõ ràng; không giữ tất cả file để aggregate. SAF khá bảo thủ: folder trên khoảng 4,095 distinct entries có thể partial; không trình bày thành inventory đầy đủ. Không bịa largestDirectories khi chưa tính aggregate.

Windows giữ ancestor/root handle, revalidate volume/file identity và từ chối namespace/placeholder/reparse/target đang có writer. Native test ban đầu phát hiện READ_ATTRIBUTES-only không đủ áp dụng share lock: đã đổi access thành READ_ATTRIBUTES + READ_DATA/LIST_DIRECTORY, không thực hiện đọc nội dung. Test pinned rename và busy file sau sửa PASS. Đây là bằng chứng cho các tình huống cụ thể, không tuyên bố loại bỏ toàn bộ TOCTOU hoặc chống được kernel/privileged attacker. Tham chiếu [CreateFile sharing semantics](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew).

SAF tách `SafScanner` thuần metadata với provider seam; cursor được đóng bằng `use`, cancellation token được chuẩn bị trước khi worker chạy, không reset mất cancel-before-start, JNI exception được chuyển thành lỗi thay vì nuốt. Request picker chạy main thread nhưng IPC command dùng worker async, đợi dispatch có timeout. Persisted READ grant được đọc lại khi activity khởi tạo; chưa chứng minh process-restart behavior bằng runtime. Provider đang block có thể chưa trả về để quan sát cancel; tối đa 2 workers không giải quyết được mọi provider hang. `EXTRA_LOCAL_ONLY` không phải bảo đảm offline end-to-end của provider thứ ba.

UI tách component analyzer khỏi snapshot diagnostics để lỗi diagnostics không che analyzer. Progress có trước terminal, publish khoảng 100 ms, UI poll serial khoảng 500 ms; không phần trăm giả. Picker timeout 120 giây; cleanup bỏ callback muộn. Issues là `{code, relativePath}` giới hạn, không raw exception/absolute path; hiển thị VI/EN và React escaping. Unknown size không biến thành 0; giải thích hard links/sparse/compressed và logical size không phải reclaimable bytes. Không redesign Dashboard hoặc thêm cleanup.

### Lệnh kiểm thử và kết quả thực tế

Các lệnh dùng environment helper trên D. `--offline --locked` áp dụng Cargo; kiểm tra incremental `-j 1`. PASS dưới đây chỉ áp dụng phạm vi ghi rõ, không thay runtime.

| Kiểm tra | Kết quả cuối |
|---|---|
| `npm run lint` | PASS; script hiện tại là TypeScript noEmit, không gọi đây là ESLint |
| `npm run typecheck` | PASS |
| `npm test` | PASS, 3 files / 8 tests |
| `npm run build` | PASS, Vite frontend build; không phải APK/native build |
| `npm audit --audit-level=moderate` | PASS, 0 vulnerabilities tại lần chạy |
| `cargo fmt --manifest-path src-tauri/Cargo.toml --check` | PASS sau format |
| Windows `cargo clippy --all-targets --all-features -j 1 -- -D warnings` | PASS sau sửa lint phát hiện trong lượt |
| Windows `cargo test -j 1` | PASS, 11 library tests; integration 7 PASS / 1 ignored fixture-dependent |
| Symbolic-link integration | PASS sau Developer Mode; Rust fixture tạo được symlink không Administrator và adapter từ chối scope reparse |
| `./scripts/Test-WindowsConfinement.ps1` | Junction riêng PASS; full helper 7 PASS / 1 ignored (junction phụ thuộc fixture ngoài, đã chạy explicit PASS). Không tính ignored thành PASS |
| Android `cargo check --target aarch64-linux-android -j 1` | PASS |
| Android `cargo clippy --target aarch64-linux-android --all-targets -j 1 -- -D warnings` | PASS |
| `./scripts/Test-SafCore.ps1 -CompileActivity` | PASS, 11 JVM tests và compile-only MainActivity bằng SDK/classes thật; warning deprecated `startActivityForResult` còn tồn tại |
| `git diff --check` | PASS; Git cảnh báo chuyển LF/CRLF không phải whitespace error |
| Windows Tauri build, Android ARM64 APK build | NOT RUN: C thiếu headroom; không ghi đè checkpoint |
| APK signature/zipalign cho bản sửa | NOT RUN: chưa có APK mới |
| Android runtime / memory benchmark / keyboard / TalkBack | NOT RUN; ADB danh sách rỗng, SDK không có emulator/system-images, chưa có AVD |

Các lỗi check trung gian đã xử lý: Rust formatting/clippy; native sharing lock test nêu trên; compile-only classpath ban đầu trỏ sai tên platform `android-37` và chọn API jars cũ, đã dùng SDK `android-37.0` hiện có và cached API jars phù hợp. Không đổi SDK vì lỗi classpath helper. Trước khi Developer Mode có hiệu lực, symlink tạo lỗi 1314; sau đó test Rust và full helper đã PASS mà không nâng quyền.

### Ma trận nghiệm thu Phase 2 cập nhật

| Tiêu chí | Trạng thái / bằng chứng |
|---|---|
| Read-only, typed IPC, opaque scoped URI, không broad permission/content read/mutation | PASS source review; runtime provider/network observation NOT RUN |
| Top-N, jobs/queue/history/errors bounded | PASS fixtures; performance trên Android NOT RUN |
| Windows root identity, junction, busy entry, Unicode/long path | PASS native fixtures trong phạm vi đã nêu |
| Windows symbolic link | PASS với Developer Mode; fixture Rust tạo được symlink và adapter từ chối reparse scope |
| Invalid/stale scope, unknown fields, concurrency | PASS Rust tests |
| SAF revoked/provider error, unknown/malformed metadata, cancellation isolation | PASS JVM fixtures; không phải Android integration |
| Progress/cancel/partial/error/empty UI | PASS logic/SSR/poll tests; interactive runtime NOT RUN |
| Persisted READ-only grant qua restart, picker thật và revoked grant thực tế | NOT RUN |
| Không đọc ngoài scope khi có race/provider bất thường trên target OS | PARTIAL, native Windows fixtures có giới hạn; Android NOT RUN |
| Accessibility, benchmark Android, background/resize/close | NOT RUN |
| Android CI | FAIL ở run `48507404036`: setup SDK/dependencies/Rust check PASS, APK build FAIL; Windows checks PASS. Job log chi tiết trả HTTP 403 |
| Artifact đồng bộ source remediation | BLOCKED, chưa build bản mới |
| Phase 2 ACCEPTED | **Chưa đủ điều kiện** |

### GitHub CI và bước cần log

Baseline run `48380028206`: Windows job `checks` success; Android job `android-static` failure tại `Set up Android SDK`; install/build/check đều skipped. [Baseline run](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48380028206), [baseline job](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48380028206/job/148575192438). Endpoint tải job logs trả HTTP 403.

Remediation commit `e4389e5c184a0e77b85e227b143c296e71e33781` đã được push; CI run `48506362536` xác nhận `setup-android@v3` và diagnostics PASS nhưng dependency install với package ID cũ `platforms;android-37` FAIL. Sau đó commit CI `7c4ab08452f004624f2bb7667aabf9809889ed31` đổi sang package ID `platforms;android-37.0` theo SDK metadata local. [Remediation CI run](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48506362536).

Run mới nhất `48507404036`: [workflow](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48507404036), [Android job](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48507404036/job/149016682476), [Windows checks job](https://github.com/VuHoHaiTrieu/Milan/actions/runs/48507404036/job/149016682842). Android setup, diagnostics, dependency install, frontend dependencies và Android Rust check đều PASS; Android ARM64 release APK build FAIL. Windows checks PASS. API tải log job mới trả HTTP 403, vì vậy nguyên nhân Gradle/Tauri build chưa được xác minh.

Workflow hiện dùng Ubuntu latest, setup-android@v3, setup-java@v4/JDK 21, checkout/setup-node@v4, ARM64 Rust target, NDK 28.1.13356709, build-tools 35.0.1 và platform package `platforms;android-37.0`. Root cause đầu tiên đã xác minh từ log và action metadata: `setup-android@v3` có input mặc định `packages: tools platform-tools`; action sau đó gọi `sdkmanager tools`, nhưng package legacy `tools` không tồn tại. Sau khi sửa `packages: ''`, setup action PASS nhưng bước cài package với `platforms;android-37` FAIL. Metadata SDK local xác nhận package ID thực tế là `platforms;android-37.0` (display name Android SDK Platform 37.0), nên workflow đã đổi đúng ID này; compile/target SDK Gradle vẫn là 37. Thêm diagnostics chỉ in Java/sdkmanager/Rust targets/disk/package inventory, không in secrets. Không hạ SDK, không bỏ Android checks, không dùng continue-on-error. CI mới cần xác minh liệu package ID này có sẵn trên runner hay không.

Chủ dự án cung cấp log đầy đủ của bước `Android ARM64 release APK build` từ dòng đầu đến error/exit code (che token nếu có), hoặc chạy trong phiên GitHub đã xác thực:

```powershell
gh run view 48507404036 --repo VuHoHaiTrieu/Milan --log-failed
```

Phương án emulator CI đã nêu trong review trước vẫn là đề xuất: Ubuntu/KVM, APK/test APK **x86_64** riêng (không giả định APK ARM64 hiện tại tương thích), fixture DocumentsProvider + system DocumentsUI, kiểm tra launch/picker/grant restart/revoke/progress/cancel/metadata-only. Dự trù một emulator, image/cache vài GiB và job timeout khoảng 30 phút; đây là dự toán, chưa benchmark hoặc xác nhận quota GitHub miễn phí. Cần duyệt workflow/push và quyền KVM trên disposable runner; không cài image local hoặc kích hoạt CI runtime trong lượt này.

### Artifact và Git

Không có executable/installer/APK mới. Đã xác minh lại checkpoint không đổi:

- `D:\io\TroLyThietBi\Installers\Milan\Android\Milan-0.2.0-phase2-saf-arm64-20261210-r2.apk`
- 7,809,280 bytes; SHA-256 `FA0343080FA33A6FBB20A15EF92630161BBDEEC04119F86F184879A3F3D678B4`.
- Metadata theo checkpoint: 0.2.0 / code 2000, arm64-v8a, min SDK 24, target SDK 37, debug-signed test artifact. Không chứa bản sửa remediation; không dùng APK này để tuyên bố đã kiểm tra bản sửa.

Git working tree gồm 12 tracked files sửa và 11 files mới; không staging/commit/push. `package-lock.json` và `src-tauri/Cargo.lock` vẫn tracked, không thay đổi. Danh sách chính xác (bao gồm ba tài liệu dirty có sẵn):

```text
M README.md
M SECURITY.md
M docs/ARCHITECTURE_DECISIONS.md
M docs/PROJECT_STATUS.md
M src-tauri/gen/android/app/src/main/java/com/vuhohaitrieu/milan/MainActivity.kt
M src-tauri/src/commands.rs
M src-tauri/src/domain.rs
M src-tauri/src/lib.rs
M src-tauri/src/platform.rs
M src-tauri/src/storage.rs
M src/App.tsx
M src/app/device.ts
A scripts/Test-SafCore.ps1
A scripts/Test-WindowsConfinement.ps1
A scripts/Use-MilanDevEnvironment.ps1
A src-tauri/gen/android/app/src/main/java/com/vuhohaitrieu/milan/SafScanner.kt
A src-tauri/gen/android/app/src/test/java/com/vuhohaitrieu/milan/SafScannerTest.kt
A src-tauri/src/scan_limits.rs
A src-tauri/src/scan_windows.rs
A src-tauri/tests/windows_confinement.rs
A src/features/disk-analyzer/StorageAnalyzer.test.tsx
A src/features/disk-analyzer/StorageAnalyzer.tsx
A src/features/disk-analyzer/poll.ts
```

`A` ở danh sách là file mới chưa tracked, không phải đã staging. Build outputs, caches và temporary synthetic fixtures nằm ở vị trí ignore/D ngoài repository; không thêm jars, APK, secrets hoặc dữ liệu cá nhân vào source. Các đường dẫn D trong helper là cấu hình toolchain local đã được chủ dự án chỉ định. Rà soát mẫu secret không thay thế full-history security audit.

### Việc tiếp theo cần chủ dự án xử lý/phê duyệt

1. Cung cấp log SDK setup CI để sửa đúng nguyên nhân; chưa duyệt commit/push mới.
2. Xử lý headroom C bằng thao tác do chủ dự án quyết định. Không tự xóa cache; các phép đo logic ở trên không phải cam kết dung lượng sẽ thu hồi. Sau đó mới build Tauri Windows/Android vào output tách checkpoint, xác minh hash/signature/zipalign.
3. Cung cấp runner/fixture có sẵn quyền tạo symlink hoặc duyệt phương án kiểm thử phù hợp; không nâng quyền hoặc bật Developer Mode tự động. Chạy lại cả suite, không bỏ test đang FAIL.
4. Chọn thiết bị/emulator sẵn có hoặc phê duyệt CI runtime riêng; kiểm thử bản APK mới, persisted READ permission/revoke/picker, provider thật, performance và accessibility.

Sau các bước này mới đề nghị ACCEPTED. Phase 3 vẫn chỉ là kế hoạch trong review trước; không triển khai, không đóng Phase 2.
M03 artifacts (not committed):
- Android unsigned: `D:\MilanTools\artifacts\working-tree-m03-ae58b57\milan-arm64-release-unsigned.apk` — 9,522,341 bytes — SHA-256 `C4539507DBAD2AAA9CDB1FDDFE73017F42EA624451E77EE98A8F7FBA9098D6E6`.
- Android test-signed: `D:\MilanTools\artifacts\working-tree-m03-ae58b57\milan-arm64-test-signed.apk` — 9,584,016 bytes — SHA-256 `202F07B4767FEA36B9956ADB27742051FDEEDCAB1E613D686686385F7C36F601`.
  Package `com.vuhohaitrieu.milan`, version `0.2.0`, ABI `arm64-v8a`; Android Debug certificate only, not a production release.
- Windows executable: `D:\MilanTools\cargo-target\release\milan.exe` — 5,171,200 bytes — SHA-256 `AA54248B6954A89DA8336DDA3C90155C916541CFFED207667827D0AE329C5A1E`.
- Windows NSIS: `D:\MilanTools\cargo-target\release\bundle\nsis\Milan_0.2.0_x64-setup.exe` — 1,683,375 bytes — SHA-256 `27D477FAF35EF1AA48DED9A8B2D69AF48E4B52729F7A92B9C9002D22D538B500`.
- Windows MSI: `D:\MilanTools\cargo-target\release\bundle\msi\Milan_0.2.0_x64_en-US.msi` — 2,453,504 bytes — SHA-256 `D7A6F7E276357285EFD127BA0C1EE54F1AF5C5838907D1734699ACADCEFFB8A8`.
## Autonomous A02-A05 unified intelligence checkpoint — 2026-12-13

Implemented the next read-only integration slice on branch `feat/android-foundation`:

- `HealthAssessment` now exposes an explicit `HealthStatus` and typed, deterministic `Recommendation` records with evidence, coverage and platform provenance. Missing metrics remain `InsufficientData` or an explicit partial-coverage state; no health score is fabricated.
- `DiagnosticReport` now contains bounded battery, resource, network, application, process and storage summaries plus the typed recommendations. It does not export process lists, command lines, paths, packet data or private application data.
- Storage totals are returned as unavailable when any reported volume is incomplete, avoiding misleading partial totals. Network rates reuse the existing local counter-delta resource sample.
- No permission, mutation, shell, telemetry, network upload or dependency was added.

Verification for this checkpoint: Rust formatting/check/clippy/tests PASS (33 library tests; Windows confinement 7 PASS / 1 ignored), Android ARM64 check/clippy PASS, frontend lint PASS, 23 frontend tests PASS, production build PASS, `npm audit --audit-level=high` PASS with 0 vulnerabilities, and `git diff --check` PASS. Runtime/device, interactive UI and GitHub Actions acceptance remain unverified.

Known limitation: the report is an explicit read-only diagnostic collection and may sample several local adapters sequentially; it is not a background poller or a guarantee of complete platform inventory. The next safe slice is Overview progressive disclosure/navigation using these contracts, followed by capability/readiness review.

Checkpoint `0066a75` is pushed. Native build provenance (not committed): Windows executable copied to `D:\MilanTools\artifacts\working-tree-a02-a05-0066a75\milan.exe`, 5,220,352 bytes, SHA-256 `B9657A8246A392F0BFFACF104A4903DF135916554C93CD3281E15207448FF48F`; NSIS installer, 1,656,747 bytes, SHA-256 `E7B45AC9B0B77892445B0DB74E68B1DC962EEE9C9DD330FFAF3C5E0226F005DF`. MSI bundling was not successful: WiX `light.exe` returned `LGHT0001` filename/path syntax error in the Unicode Windows user environment. No runtime launch or installer validation was performed.

GitHub Actions inspection on 2026-12-13 showed 21 workflow runs: run #21 remains in progress for old commit `16cc9ed`; no run for `0066a75` or `9a971e2` was visible. Older runs #18-#20 completed successfully but are not evidence for this checkpoint. No empty trigger commit or check bypass was used.

## Autonomous A04 recommendation contract refinement — 2026-12-13

The recommendation contract now includes `capabilityRequirements` and `safetyClassification`. Health recommendations require the read-only `system.snapshot` capability and are explicitly classified as `readOnlyGuidance`; no recommendation executes automatically. String recommendations are sorted and deduplicated, and typed recommendations use stable ID ordering. Added regression coverage for deterministic normalization.

Verification: Rust `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` PASS with 34 library tests; Windows confinement 7 PASS / 1 ignored. Frontend lint, 23 tests, build and `git diff --check` PASS. This is implementation/automated verification only; runtime, visual and device acceptance remain NOT RUN.

## Autonomous A06 Overview integration — 2026-12-13

Extracted the Overview health section into `src/features/overview/OverviewHealthPanel.tsx`. Overview now presents status and coverage, findings, evidence-based recommendations, bounded device summaries behind progressive disclosure, freshness timestamp/stale indication, and direct navigation to Resources, Storage, Applications and Battery. The component uses one diagnostic report request per mount and ignores late responses after unmount. Added presentation tests for explicit insufficient-data, warning and critical states.

Verification: frontend lint PASS, 25 tests across 9 files PASS, production build PASS (31 modules), Rust check/clippy/tests PASS (34 library tests; Windows confinement 7 PASS / 1 ignored), Android ARM64 check/clippy PASS, `npm audit --audit-level=high` PASS, and diff check PASS. One initial full Rust run had a transient Windows OS error 32 in the confinement fixture; the focused rerun and subsequent full suite both passed. Native runtime/visual acceptance remains NOT RUN.

## Autonomous M05 safe transaction foundation refinement — 2026-12-13

Extended pure transaction validation without exposing a filesystem executor. State transitions now explicitly permit `Executing` or `Failed` to enter `RecoveryRequired`. Restore validation rejects missing transaction IDs, empty selections, empty/duplicate item IDs, mismatched transaction IDs, manifest digests and unknown targets. Added regression tests for interrupted recovery transitions and duplicate/empty restore selections.

Verification: Rust formatting/check/clippy/tests PASS with 36 library tests; Windows confinement 7 PASS / 1 ignored. No filesystem, registry or user-data mutation was performed. M05 remains safe-foundation implementation evidence only; real cleanup/restore and independent manual safety review remain required gates.

Native artifact checkpoint for source commit `8de57ed` (all outside repository): Android unsigned ARM64 APK `D:\MilanTools\artifacts\working-tree-8de57ed\milan-arm64-release-unsigned.apk`, 9,576,333 bytes, SHA-256 `8DD73B6F06D7F927282EBA82353088D8CCCA0591817ED61D4DD7FF7E24200444`; Android test-signed APK `D:\MilanTools\artifacts\working-tree-8de57ed\milan-arm64-test-signed.apk`, 9,637,264 bytes, SHA-256 `EC0904CD8136CC3189D0CC3DD271BD3E79A242FB714762938D27756A055AA7B0`. APK package/ABI are `com.vuhohaitrieu.milan` / `arm64-v8a`; v2/v3 signature and zipalign verification PASS using the existing debug keystore, not production signing. Windows executable `D:\MilanTools\artifacts\working-tree-8de57ed\milan-windows.exe`, 5,235,200 bytes, SHA-256 `D4B81462B39F009741A1AB5AAF715BB666571BAF4781A33BA5D42E551D3E3A81`; NSIS `D:\MilanTools\artifacts\working-tree-8de57ed\Milan_0.2.0_x64-setup.exe`, 1,656,747 bytes, SHA-256 `E7B45AC9B0B77892445B0DB74E68B1DC962EEE9C9DD330FFAF3C5E0226F005DF`. MSI remained blocked by WiX `LGHT0001` path syntax error in the Unicode user environment. No artifact was committed or published; runtime installation/launch was not performed.

## Master Product Completion V3 — launcher recovery — 2026-12-13

## Master Product Completion V3 — Q09 local assistant — 2026-12-13

Implemented a bounded bilingual local assistant over the existing diagnostic report. Requests are schema-validated and limited to read-only device questions; mutation language and ambiguous intent return explicit non-execution responses. The Overview integration provides evidence and optional navigation only. No external AI, network, shell, process control, elevated permission or data mutation was introduced.

Checks: `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` is clean after formatting; `cargo test --manifest-path src-tauri/Cargo.toml` passed 38 tests plus Windows confinement 7 passed / 1 ignored; `npm run lint`, `npm test -- --run` (25 tests), `npm run build`, and `git diff --check` passed. Runtime/visual acceptance remains NOT RUN. GitHub Actions run #39 for `b1fb312` passed; run #40 for documentation SHA `f088cbe` remained in progress at the last poll.

## Master Product Completion V3 — Q07 storage comparison — 2026-12-13

Storage Analyzer now compares the two latest complete aggregate snapshots for the selected scope and reports bounded byte/file deltas. Snapshot comparison rejects missing data, scope/schema mismatches, partial scans, invalid timestamps and non-positive intervals; it never reads contents or implies cleanup/reclaimable space. Added four rejection cases and a positive-delta test.

Checks: `npm run lint`, `npm test -- --run` (30 tests across 10 files), `npm run build` (32 modules), and `git diff --check` PASS. Native/runtime acceptance remains NOT RUN.

## Master Product Completion V3 — Q08 transaction invariants — 2026-12-13

`CleanupPlan` now has a pure fail-closed validator for schema, identity, expiry, duplicate target IDs and unsafe relative paths. `QuarantineManifest` restore validation rejects invalid item identity, unsupported schema and duplicate target IDs. These checks prepare the recovery foundation without exposing a filesystem executor or mutation IPC.

Checks: `cargo fmt --manifest-path src-tauri/Cargo.toml`, `cargo test --manifest-path src-tauri/Cargo.toml --lib` (40 tests), and `git diff --check` PASS. Runtime cleanup/restore remains intentionally NOT RUN.

## Master Product Completion V3 — Q12 local preferences — 2026-12-13

Added versioned local-only persistence for supported language and theme preferences. Parsing is strict/fail-closed and storage failures are non-fatal, so device diagnostics do not depend on browser storage. No telemetry, account, upload or external persistence was introduced.

Checks: `npm run lint`, `npm test -- --run` (32 tests across 11 files), `npm run build` (33 modules), and `git diff --check` PASS. Native/runtime acceptance remains NOT RUN.

## Master Product Completion V3 — assistant error-state hardening — 2026-12-13

Assistant IPC failures in Overview are now visible as localized accessible alerts; the UI no longer silently discards the failure. No retry loop, mutation path or permission escalation was added.

Checks: `npm run lint`, `npm test -- --run` (32 tests across 11 files), `npm run build` (33 modules), and `git diff --check` PASS.

Quality gate follow-up: clippy identified and the implementation removed a redundant identical CPU language branch in the assistant. Rust fmt check and clippy with `-D warnings` now PASS; full Rust test suite remains 40 tests PASS. `npm audit --audit-level=high` reports 0 vulnerabilities.

## Master Product Completion V3 — Q10 deterministic automation — 2026-12-13

`DiagnosticReport` now includes typed deterministic automation evaluations with stable rule IDs/version, evidence, capability requirements and read-only safety classification. Rules only describe observed conditions; they never execute actions or grant permissions. The Overview shows these signals through progressive disclosure.

Checks: Rust fmt/clippy (`-D warnings`), 41 library tests, frontend lint, 32 tests across 11 files, production build (33 modules), and `git diff --check` PASS. Runtime/device acceptance remains NOT RUN.

## Master Product Completion V3 — Q11 snapshot persistence validation — 2026-12-13

Storage snapshot history now validates schema, bounded retention and snapshot/scope/category identity before deserialization results are exposed. Unsupported or corrupt history returns an explicit error instead of being silently reset or compared.

Follow-up hardening rejects unknown snapshot fields and duplicate snapshot IDs; no automatic repair or deletion is attempted.

## Master Product Completion V3 — Q15 mobile navigation — 2026-12-13

Mobile bottom navigation now uses a horizontally scrollable row with fixed 86px controls and safe-area padding, preserving all six working destinations at narrow widths without a wrapped/overlapping two-row layout.

Checks: `npm run lint`, `npm test -- --run` (32 tests across 11 files), `npm run build` (33 modules), and `git diff --check` PASS. Screenshot/native visual acceptance remains NOT RUN.

## Master Product Completion V3 — Q20 fixture harness verification — 2026-12-13

Fixed standalone native verification scripts to initialize their repository root and direct-rustc manifest environment safely. Current evidence: `Test-SafCore.ps1` passed 11 JVM fixture tests; `Test-WindowsConfinement.ps1` passed the isolated junction test and 7 full confinement tests, with 1 explicitly ignored test requiring the prepared fixture. Synthetic fixture paths are on D-drive temp outside the repository; no production/user files were touched.

Assistant Q09 follow-up: unsupported language values are rejected and diagnostic evidence older than 15 seconds is reported as stale. Rust fmt/clippy and 43 library tests PASS; the assistant does not represent stale evidence as current.

## Master Product Completion V3 — Q22 Windows candidate artifacts — 2026-12-13

Source `10255ba` was built through the D-drive development environment with `npm.cmd run tauri build -- --bundles msi,nsis`. Tauri produced all requested Windows bundles successfully. Artifacts were copied outside Git to `D:\MilanTools\artifacts\working-tree-10255ba\`; no installer was executed, published or installed.

| Artifact | Size | SHA-256 |
|---|---:|---|
| EXE | 5,274,112 bytes | `1B512E780649A75D353D3C357A103D5B34CEDF486DE8EAE6711CA9BEB0D32EE2` |
| MSI | 2,498,560 bytes | `EBFD7C7E774ED5C548F89B3E81EB96DC01D084C6448C32EA9A35251C2FFD8CB9` |
| NSIS | 1,718,034 bytes | `4DAC6949D7E67BBFD264064217BC008D33022988D9FAC077D0B4187C5270C9A8` |

Runtime launch, installer lifecycle, visual inspection and Windows user acceptance remain NOT RUN.

## Master Product Completion V3 - Q24 snapshot persistence error visibility - 2026-12-13

Storage Analyzer now surfaces local snapshot-history read/save failures through localized accessible alerts instead of silently swallowing them. The scan result remains usable in the current session; comparison is not presented when history cannot be read, and raw paths/provider exceptions are not exposed. Added a pure localization regression test.

Verification: `npm run lint`, `npm test -- --run` (33 tests across 11 files), `npm run build`, and `git diff --check` PASS. CI run `49059694549` for the preceding checkpoint was still in progress at the last API poll. Runtime/visual/device acceptance remains NOT RUN.

## Master Product Completion V3 - Q25 Windows snapshot commit hardening - 2026-12-13

Snapshot persistence now commits the temporary app-owned history file with Windows `MoveFileExW` replacement and write-through flags, instead of relying on `std::fs::rename` to replace an existing destination. This prevents a valid second snapshot from failing merely because the history file already exists; the destination is not removed first. Non-Windows keeps the native rename path.

Verification: Rust fmt, `cargo check --locked`, clippy with `-D warnings`, and 44 library tests PASS, including an isolated Windows replacement fixture. No user files, registry, permissions or production data were modified.

## Master Product Completion V3 - Q26 regression gate - 2026-12-13

The current checkpoint passed `npm audit --audit-level=moderate` with 0 vulnerabilities, `scripts/Test-MilanLauncher.ps1`, `scripts/Test-SafCore.ps1` with 11/11 JVM tests, and `scripts/Test-WindowsConfinement.ps1` with 7 PASS / 1 ignored fixture-dependent. The isolated synthetic fixtures remain under `D:\MilanTools\temp`; no user data was removed or modified.

## Master Product Completion V3 - Q27 current native candidate artifacts - 2026-12-13

Source `4e3f72b` was rebuilt through the D-drive environment. Artifacts are outside Git at `D:\MilanTools\artifacts\working-tree-4e3f72b\`; no installer or APK was installed or launched.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,274,624 bytes | `B8500598863E766A10DA49EC8D3CE7F5BE2FBC68CD15344DBFC431113B301F16` |
| Windows MSI | 2,498,560 bytes | `BCAD710C5BBA4C95A195B4436794B535EF9024141DCAC156AFE2144987EF328B` |
| Windows NSIS | 1,719,019 bytes | `E236872A044221BA9DB9810244B155F497BD8236E372E00D45E331FE1B55EEE8` |
| Android ARM64 unsigned APK | 9,623,629 bytes | `D3F2644FFF0F802669C5C9BC5D635E52F345EE6D079F1EE96F2EE3FE5D5DCAF2` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `0A269E3103AD2A04D0093E16513C197AF2662A4FEB4ED35576E7012FE8DA10CE` |

`apksigner` verified v2/v3 and `zipalign` verification succeeded for the test-signed copy. This is artifact evidence only; production signing, native runtime, visual, install/upgrade/uninstall and device acceptance remain NOT RUN.

## Master Product Completion V3 - Q29 current artifact refresh - 2026-12-13

After Q28, source `3297d86` was rebuilt through the D-drive environment. Artifacts remain outside Git at `D:\MilanTools\artifacts\working-tree-3297d86\`; no installer or APK was installed or launched.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,274,624 bytes | `AC29DC2783527D343623653A5D77ED0017468FEB49159250DDEDDE36220FF243` |
| Windows MSI | 2,502,656 bytes | `3B0EA1B56CB8995C8EC7E668F76A13893A2BBDB2494F14C29FFD7205490C314F` |
| Windows NSIS | 1,718,847 bytes | `A232C920948DE42560764A55CD8AF36E4A88E7E25BFE519746E8B278B52B0A22` |
| Android ARM64 unsigned APK | 9,623,693 bytes | `C7AC4A3FCE792AD75807FBD5FBB1C8EB90C4199D822002B7C55AA45F26977C65` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `16B40A81F24FB87A34A8B33365A7703AD45ED84A749EB0D4A91496396448C9F9` |

`apksigner` verified v2/v3 and `zipalign` verification succeeded. This is packaging evidence only; production signing, runtime, visual, install/upgrade/uninstall and device acceptance remain NOT RUN.

## Master Product Completion V3 - Q31 current artifact refresh - 2026-12-13

After Q30, source `6abd74f` was rebuilt through the D-drive environment. Artifacts are outside Git at `D:\MilanTools\artifacts\working-tree-6abd74f\`; no installer or APK was installed or launched.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,274,624 bytes | `9A760E2377E644B498457DAF8D62568BE000CE3DA42A2BBBDBBDC811E512C703` |
| Windows MSI | 2,502,656 bytes | `FFCC6CE472C913D899C00C445CDA335ABDB7E457C5BEE4A03CC9C6F9B46E9AE0` |
| Windows NSIS | 1,719,311 bytes | `3430039D4FBFE58E043896A164A06AD01C8C5C962822309489FDCC1E61970C57` |
| Android ARM64 unsigned APK | 9,623,693 bytes | `F79D7B102ECE195FCD1ACE1EBA7F4DF404C7E90FFA16187C521794E915B1C8C6` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `A38A21ED93140170850EBD95AF6BF7764D4C1EE8D3B8B70653BE54E3C4978FC9` |

`apksigner` verified v2/v3 and `zipalign` verification succeeded. This is packaging evidence only; production signing, runtime, visual, install/upgrade/uninstall and device acceptance remain NOT RUN.

## Master Product Completion V3 - Q37 current artifact refresh - 2026-12-13

Rebuilt the Windows and Android candidate artifacts from source checkpoint `fa0efe7` through the D-drive development environment. The outputs remain outside Git at `D:\MilanTools\artifacts\working-tree-fa0efe7\`.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,275,136 bytes | `C9F34F5FD60F9174D8F38749A48FB38962D68346C2E2ECBE6E205FBF5AFD48B3` |
| Windows MSI | 2,502,656 bytes | `C3C41136D950301271641C813EA687D1224097AC4DBA586E3B1C9E67E37B09D4` |
| Windows NSIS | 1,720,301 bytes | `F985B3C88E5E1B3F9734EB07319D9183DDE923C927F3BD154F6DD324C6CC7871` |
| Android ARM64 unsigned APK | 9,624,597 bytes | `02F768F016B58F0AE3004D0B3C54553782ECEC0B0D92F0E51EA1E38A4C511244` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `14C2E62347CF4B9E118D16CA037351D0B82A04DCDFECC30699EAB9573E39710E` |

`apksigner` verified v2/v3, with certificate DN `C=US, O=Android, CN=Android Debug`; `zipalign` verification succeeded. No installer or APK was executed, installed, upgraded or uninstalled. Production signing, runtime, visual and device acceptance remain NOT RUN.

## Master Product Completion V3 - Q30 diagnostic read error visibility - 2026-12-13

OverviewHealthPanel now surfaces diagnostic-report IPC failures through a localized accessible alert instead of silently retaining an indefinite loading state. Native exception details are not exposed, and successful report/assistant behavior is unchanged. Added a bilingual regression test.

Verification: `npm run lint`, `npm test -- --run` (35 tests across 11 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 - Q32 battery history metric semantics - 2026-12-13

Battery history bars no longer use `value ?? 0`, which previously represented unavailable levels as a misleading zero-percent observation. Available values are finite and bounded to 0–100; unavailable or invalid values use a distinct visual marker. Added regression coverage for unavailable and out-of-range values.

Verification: `npm run lint`, `npm test -- --run` (36 tests across 11 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 - Q33 battery visualization semantics - 2026-12-13

The shared BatteryIndicator no longer renders unavailable battery level as a 0%-width fill. It omits the fill style and preserves the explicit unavailable label; a regression test covers the distinction between null and real zero.

Verification: `npm run lint`, `npm test -- --run` (37 tests across 11 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 - Q35 optimization size semantics - 2026-12-13

Optimization selection summaries now distinguish known logical bytes from unknown-size candidates and show the unknown count. The UI no longer silently treats unknown sizes as zero while labeling the result as a total.

Verification: `npm run lint`, `npm test -- --run` (38 tests across 11 files), `npm run build`, and `git diff --check` PASS. No cleanup or mutation was executed.

## Master Product Completion V3 - Q36 settings and privacy experience - 2026-12-13

Added a navigable Settings view in desktop and mobile navigation. It exposes the existing persisted VI/EN and light/dark/system preferences, and documents local-only processing, read-only product boundaries and bounded aggregate/in-memory history retention. It does not add telemetry, account, external persistence or destructive history deletion.

Verification: `npm run lint`, `npm test -- --run` (39 tests across 12 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 - Q34 diagnostic retry lifecycle - 2026-12-13

Overview diagnostic read failures now provide an explicit localized retry button. Retry is user-triggered and bounded to one new request per activation; successful data clears the error, and the existing unmount guard prevents stale responses from updating the panel.

Verification: `npm run lint`, `npm test -- --run` (37 tests across 11 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 - Q28 overview polling lifecycle - 2026-12-13

The app shell now polls the real system snapshot only while the Overview view is visible. Leaving Overview clears the timer; returning triggers an immediate refresh and resumes the five-second interval. Added regression coverage for every navigation destination, reducing redundant native IPC while preserving current-data behavior on Overview.

Verification: `npm run lint`, `npm test -- --run` (34 tests across 11 files), `npm run build`, and `git diff --check` PASS. Runtime/visual acceptance remains NOT RUN.

## Master Product Completion V3 — Q23 Android ARM64 candidate artifact — 2026-12-13

Source `10255ba` completed `npm.cmd run tauri android build -- --target aarch64 --split-per-abi --apk --ci`. The unsigned ARM64 APK was copied outside Git to `D:\MilanTools\artifacts\working-tree-10255ba\`; no APK installation or launch was performed.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Unsigned ARM64 APK | 9,623,101 bytes | `56BFAB7D236703F098BA9D4D3921154D21EA521152C4499AC467CE29A4973FC6` |
| Test-signed ARM64 APK | 9,686,416 bytes | `0F3B62640F0DC08C8DE3CFDF60FE6F2678E6EAEED5A889B1217A5A91D11889F0` |

The test-signed copy uses the local Android Debug certificate only. `apksigner` verified v2/v3 and `zipalign` verification succeeded. This is packaging evidence, not production signing or device/runtime acceptance; permissions, visual, upgrade and store acceptance remain NOT RUN.

Checks: Rust fmt, clippy `-D warnings`, and 43 library tests PASS. Runtime/device acceptance remains NOT RUN.

Root cause: `scripts/Use-MilanDevEnvironment.ps1` previously required `MILAN_TOOLS_ROOT` and threw before `Start-Milan.ps1` could validate tools. The helper now resolves, in order, an explicit valid root, a machine-local `%LOCALAPPDATA%\Milan\dev-environment.json`, the validated `D:\MilanTools` layout, or a standard process environment. Invalid explicit roots fail closed with an actionable message. Configuration is process-only and never writes machine/user environment state.

`package.json` no longer requests `ExecutionPolicy Bypass`. `Start-Milan.ps1` has `-ValidateOnly` for safe fresh-session verification and still distinguishes native Tauri development from browser preview. Regression script `scripts/Test-MilanLauncher.ps1` passed missing-env discovery, valid explicit root, config path containing spaces, invalid-root failure, and repeated resolution. Fresh `powershell -NoProfile` execution of `npm run milan -- -ValidateOnly` PASS; actual native window launch remains NOT RUN in this session.

CI follow-up: GitHub API reports run `49052956132` / workflow #39 for exact pushed SHA `b1fb312`, with both `checks` and `android-static` in progress; run #38 for `3b33084` completed successfully and run #33 for artifact source `8de57ed` completed successfully. This confirms push trigger visibility is restored; current run is not yet a PASS.

MSI follow-up: direct `npm run tauri:build` previously failed WiX `LGHT0001` because the process used the Unicode user temp path. Running the same build through `D:\MilanTools\scripts\Enter-MilanDev.ps1`, which sets `TEMP`, `TMP` and build caches on D, produced EXE, NSIS and MSI successfully without ACL/locale/elevation changes. Current Windows artifacts for source `b1fb312` are outside Git: EXE `D:\MilanTools\artifacts\working-tree-b1fb312\milan-windows.exe`, 5,235,712 bytes, SHA-256 `E8A3D03FC295C334C5D014E54F40CF8729893FB6DCE669D0E920AAFC4F827ACA`; NSIS `D:\MilanTools\artifacts\working-tree-b1fb312\Milan_0.2.0_x64-setup.exe`, 1,707,180 bytes, SHA-256 `FB10417E11865456269903924026990A596983D5AFA9E7D431F78223798BE4B7`; MSI `D:\MilanTools\artifacts\working-tree-b1fb312\Milan_0.2.0_x64_en-US.msi`, 2,482,176 bytes, SHA-256 `6B5072C2FF28AB3541ADD83B4FC774CA8E2DDC62A407806960FD91F3F3CEF72F`. No installer was executed.
## Master Product Completion V3 - Q38 transaction path validation hardening - 2026-12-13

Cleanup plans and quarantine manifests now use one fail-closed relative-path validator. It rejects drive-qualified paths, dot/dot-dot components, empty components, NUL/control characters and oversized paths, while preserving the existing rooted/traversal checks. Added regression coverage for Windows drive paths, dot components, NUL input and restore-manifest escape attempts. This is pure validation; no cleanup, quarantine or restore executor was added.

Verification: `cargo fmt --manifest-path src-tauri/Cargo.toml --check`, Rust clippy with `-D warnings`, and 45 Rust library tests PASS. Frontend lint, 39 tests across 12 files, production build and `git diff --check` PASS. Runtime/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q39 assistant suggested questions - 2026-12-13

The Overview read-only assistant now provides four Vietnamese and four English suggested questions covering device health, memory, storage and observed applications. Selecting a suggestion only fills the bounded input; the user must explicitly submit it, and the backend allowlist remains authoritative. Added regression coverage for both languages and mutation-term exclusion.

Verification: frontend lint, `npm test -- --run` (40 tests across 12 files), production build and `git diff --check` PASS. No shell, mutation, permission or network capability was added. Runtime/visual/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q40 application and battery async lifecycle - 2026-12-13

Application and Battery views now guard in-flight native reads with a component-lifetime ref. Late success, error and loading-finally callbacks are ignored after navigation/unmount, preventing stale state updates without changing polling, permissions or read-only semantics.

Verification: frontend lint, `npm test -- --run` (40 tests across 12 files), production build and `git diff --check` PASS. Runtime/visual/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q41 policy preview path hardening - 2026-12-13

The Phase 3 preview validator now shares the same fail-closed path semantics as the transaction and restore validators. Candidate preview requests reject drive-qualified paths, dot/dot-dot components, empty components, NUL/control characters and oversized paths. Added regression coverage for all newly rejected path forms.

Verification: Rust fmt, clippy with `-D warnings`, and 45 Rust library tests PASS. No cleanup, quarantine, restore or other filesystem mutation executor was added; runtime/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q42 current candidate artifact refresh - 2026-12-13

Rebuilt candidate artifacts from source `46570fa` through the D-drive development environment. Outputs are outside Git at `D:\MilanTools\artifacts\working-tree-46570fa\`.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,276,160 bytes | `28F857577E9961A4FBA69E98B5C8C6B871F3F24EEDD2C2D69BC2FBBCE2D62BDF` |
| Windows MSI | 2,502,656 bytes | `1D03005DD93EE2298FFA02D9D1F5EBB76016A4178B1A6CA03249D13710437D30` |
| Windows NSIS | 1,719,953 bytes | `2ADB43D369EA77E79855D8F3ED497312A932C0ABB1C2E2A6C56F3FC63033666D` |
| Android ARM64 unsigned APK | 9,625,317 bytes | `3E7C753161EFFA94EEA262810CBD940137A1719E249EDCE51B3D7E434335C4D7` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `F48BC8F1B7E10327A5B6B18CA8F5549FAD65E0B8380B2B0F25F0FB0F5E0E7540` |

`apksigner` verified v2/v3 with certificate DN `C=US, O=Android, CN=Android Debug`; `zipalign` verification succeeded. No installer or APK was executed, installed, upgraded or uninstalled. Production signing, runtime, visual and device acceptance remain NOT RUN.
## Master Product Completion V3 - Q43 shared path safety contract - 2026-12-13

Extracted the fail-closed relative-path validator into `src-tauri/src/path_policy.rs` and reused it from preview policy plus cleanup/restore validation. This removes duplicated security logic while retaining tests for drive-qualified, dot-component, NUL/control, traversal and canonical relative paths.

Verification: Rust fmt, clippy with `-D warnings`, and 46 Rust library tests PASS; `git diff --check` PASS. No filesystem mutation executor was added. Runtime/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q44 exact-source candidate artifact refresh - 2026-12-13

Rebuilt candidate artifacts from exact source checkpoint `4366fb4`; outputs are outside Git at `D:\MilanTools\artifacts\working-tree-4366fb4\`.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,276,160 bytes | `8B4E3519E0CBD6C92DE627E7886726F475E094F29FDFAFECF0A1D4569768987F` |
| Windows MSI | 2,502,656 bytes | `C1698B7C9C8526EA760D3FDF4EA398FE8347B53ED2D9573EC27F130A1848BA63` |
| Windows NSIS | 1,720,183 bytes | `19E4A0EDEDEEFF5AD61CEF86C025F9097B79F63851C6F51CC1F6EC61755939F1` |
| Android ARM64 unsigned APK | 9,625,317 bytes | `2428EE21F567759B14CEC6A55D423E636B41D666DB188D6E2D511C3DA14730B0` |
| Android ARM64 Android-Debug test-signed APK | 9,686,416 bytes | `7F3BD081AE6A15C3ABB3CAD24F15B13C99EE8F8859750CA988522B0724FF263C` |

`apksigner` verified v2/v3 with certificate DN `C=US, O=Android, CN=Android Debug`; `zipalign` verification succeeded. No installer or APK was executed, installed, upgraded or uninstalled. Production signing, runtime, visual and device acceptance remain NOT RUN.
## Master Product Completion V3 - Q45 preview and approval request hardening - 2026-12-13

Phase 3 policy validation now rejects empty preview plans, duplicate candidate/target identities and empty candidate IDs. Approval validation rejects duplicate or empty request lists before immutable-set comparison, preventing a duplicate request from being treated as equivalent to the approved plan. Added regression coverage for empty previews and duplicate approval IDs.

Verification: Rust fmt, clippy with `-D warnings`, and 47 Rust library tests PASS; `git diff --check` PASS. No cleanup or other filesystem mutation executor was added. Runtime/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q46 exact-source candidate artifact refresh - 2026-12-13

Rebuilt candidate artifacts from exact source checkpoint `e6e0c1e`; outputs are outside Git at `D:\MilanTools\artifacts\working-tree-e6e0c1e\`.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,278,208 bytes | `EAECE65D2C9C4A8D1A2FC1B09730FE1531C9FD07E068FF9B5160145915D7E918` |
| Windows MSI | 2,502,656 bytes | `D494C96F3DE5C87767B215F1E645C9B3CD91B0F6BDCA1F4CC62EAA863DD02F9C` |
| Windows NSIS | 1,720,625 bytes | `1A5406D59EB50A203FC74C88ACDC988B5A9E3530BDF10A3CEE56CF7C0BF0156C` |
| Android ARM64 unsigned APK | 9,627,957 bytes | `A60880137AE193A4FA0C2177279C1B3DC43B3BE11A4C9A893B253FB51C101EC6` |
| Android ARM64 Android-Debug test-signed APK | 9,690,512 bytes | `30C01F939EB941BDD09793DDB8697E4E5E4D9E03A9224EC2B65873DC56E7BECF` |

`apksigner` verified v2/v3 with certificate DN `C=US, O=Android, CN=Android Debug`; `zipalign` verification succeeded. No installer or APK was executed, installed, upgraded or uninstalled. Production signing, runtime, visual and device acceptance remain NOT RUN.
## Master Product Completion V3 - Q47 app-owned history control - 2026-12-13

Completed the R08 history-control gap. Settings now offers an explicit two-step clear action in the local-history section. The typed command writes an empty validated snapshot history through the existing atomic app-owned file replacement path; it does not delete user files or cleanup candidates. Native failures are surfaced as a localized alert and no native error detail is exposed.

Verification: Rust fmt, clippy with `-D warnings`, and 47 library tests PASS; frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS. Runtime/device acceptance remains NOT RUN.
## Master Product Completion V3 - Q48 exact-source history-control artifacts - 2026-12-13

Rebuilt candidate artifacts from exact source checkpoint `790cbb5`; outputs are outside Git at `D:\MilanTools\artifacts\working-tree-790cbb5\`.

| Artifact | Size | SHA-256 |
|---|---:|---|
| Windows EXE | 5,279,744 bytes | `B628F0DBF81F28D50BEC235CFBAEB75212C2EC732D5611191A90144D6FF14155` |
| Windows MSI | 2,502,656 bytes | `5B1969661135374E1C11F082EED868F5ACC8473A4CAA3ABBE5D944460057D155` |
| Windows NSIS | 1,721,794 bytes | `2FB1284E240AE2678B8903ADEA4D152776254B8BBD60CE9DDAD402A81B71691A` |
| Android ARM64 unsigned APK | 9,629,557 bytes | `71C5952E08A11B6DE374588F65888B4C0F1ECEC0CD39F8BEA2684E161A562D8C` |
| Android ARM64 Android-Debug test-signed APK | 9,690,512 bytes | `DE31F29F45660D9FC573BC2AFA290248C8A8A446654AB6C01F18FCDE5DD4EF02` |

`apksigner` verified v2/v3 with certificate DN `C=US, O=Android, CN=Android Debug`; `zipalign` verification succeeded. No installer or APK was executed, installed, upgraded or uninstalled. Production signing, runtime, visual and device acceptance remain NOT RUN.
## Master Product Completion V3 - Q49 CI regression correction - 2026-12-13

CI run #81 failed only in the Settings frontend test because it still expected the pre-history-control wording `no delete, move, shell`. The test now asserts the intended `no user-file delete, move, shell` boundary and the explicit app-owned history control. This preserves the product safety distinction rather than weakening the implementation.

Verification: `npm run lint`, `npm test` (40 tests across 12 files), production build and `git diff --check` PASS. The prior native source run #79 passed; the test-only correction does not change native artifacts.
## Master Product Completion V3 - Q50 history-clear backend authorization - 2026-12-13

Hardened the R08 history-control mutation boundary: the clear command now accepts a deny-unknown-fields typed request and calls the policy allowlist before storage access. Only the exact `history.clear_app_owned` action and fixed confirmation token are accepted; the UI confirmation is not the sole enforcement boundary. Added policy regression coverage.

Verification: Rust fmt, clippy with `-D warnings`, 48 library tests, frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS. Runtime/device acceptance remains NOT RUN.

## Q66 completion audit — 2026-12-13

Capability and source audit found only `core:default` and `dialog:default`; no shell capability, remote command server, or arbitrary process execution is exposed. Filesystem writes remain limited to app-owned snapshot/history persistence, with typed policy authorization for history clearing. No code change or new permission was required.

Verification: frontend lint, 40 tests across 12 files, production build; Rust fmt, clippy with `-D warnings`, and 48 library tests PASS. GitHub Actions run `49081257659` for docs checkpoint `54e9928` was `in_progress` at audit time; source checkpoint `bd65cb6` run `49080254601` PASS. Runtime, device, visual, installer lifecycle and production-signing acceptance remain NOT RUN.

## Q67 diagnostic reporting UI — 2026-12-13

Overview now exposes an expandable read-only diagnostic report with schema version, generation timestamp, health coverage, CPU/RAM/storage/battery/network/application/process observations, and capability/limitation evidence. No export, upload, filesystem permission or mutation was added.

Verification: frontend lint, 41 tests across 12 files, production build and `git diff --check` PASS. Native Rust checks were unchanged from Q66 and remain PASS. Runtime, device, visual, installer lifecycle and production-signing acceptance remain NOT RUN.

## Q68 post-Q67 Windows startup smoke — 2026-12-13

Fresh `npm run milan` resolved `D:\MilanTools` without manual `MILAN_TOOLS_ROOT`, started Vite on `http://localhost:1420`, compiled and launched the real `D:\MilanTools\cargo-target\debug\milan.exe`. The smoke was stopped with Ctrl-C; no Milan process or port 1420 remained. This verifies startup/lifecycle only; visual and device acceptance remain NOT RUN.

## Q69 capability localization — 2026-12-13

Overview capability rows now localize common capability IDs and all typed capability statuses in VI/EN while preserving backend evidence and status semantics. Added regression coverage for localized status mapping. No IPC, permission or mutation change.

Verification: frontend lint, 42 tests across 12 files, production build and `git diff --check` PASS. Native runtime, device and visual acceptance remain NOT RUN.

## Q70 full Phase completion matrix — 2026-12-13

Added `docs/COMPLETION_MATRIX.md` to reconcile P0-P7 and Android Foundation A0-A6 against implementation evidence, automated checks, runtime/owner gates and explicit open work. The matrix records duplicate reporting as open, keeps Phase 4 mutation disabled, and does not convert build or signing evidence into runtime acceptance.

At review time GitHub Actions run `49082197216` for `dac7f3e` remained `in_progress` with both jobs active; no remote conclusion is claimed.

## Q71 launcher regression evidence — 2026-12-13

Ran `powershell.exe -NoProfile -File .\scripts\Test-MilanLauncher.ps1`. All cases passed: fresh discovery without `MILAN_TOOLS_ROOT`, explicit valid root, local config path containing spaces, missing config fail-closed, invalid explicit root fail-closed and repeated resolution.

The current remote CI run `49082470708` had frontend setup/build steps PASS, while Windows clippy and Android Rust check remained `in_progress` with no final conclusion at the time of this checkpoint. No CI result is inferred from local checks.

## Q72 Windows confinement ignored-fixture investigation — 2026-12-13

Ran `powershell.exe -NoProfile -File .\scripts\Test-WindowsConfinement.ps1` without elevation. The isolated junction test passed (`1 passed`), followed by the regular confinement suite (`7 passed, 1 ignored`). The ignored test is intentionally environment-gated when `MILAN_JUNCTION_FIXTURE` is absent; the supplied safe harness prepares the synthetic junction and executes it. No user files were accessed or removed; the synthetic fixture was created under `D:\MilanTools\temp`.

## Q73 local build performance observation — 2026-12-13

Measured one `npm run build` in the current Windows/D-drive environment: 6.984 seconds wall time. The largest emitted assets were JavaScript 300,066 bytes and CSS 21,539 bytes. This is an observation only, not a benchmark or release SLA.

## Q74 CI Android transient failure and successful rerun — 2026-12-13

GitHub Actions run `49082784808` failed at `android-static` → `Android ARM64 release APK build` with exit code 1 after Windows checks and Android Rust check had passed. The identical local D-drive command `npm run tauri android build -- --target aarch64 --split-per-abi --apk --ci` completed successfully and produced `src-tauri/gen/android/app/build/outputs/apk/arm64/release/app-arm64-release-unsigned.apk`. Follow-up run `49083389708` for source `2edf459` completed successfully in 6m8s. No reproducible source or workflow defect was established; no blind CI change was made.

## Q75 CI action-runtime maintenance — 2026-12-13

Upgraded `.github/workflows/ci.yml` from deprecated Node20-based action majors to `actions/checkout@v5`, `actions/setup-node@v5`, `actions/setup-java@v5` and `android-actions/setup-android@v4`. Job permissions, Node/Java/Rust/Android tool versions, timeout limits and build commands are unchanged. This addresses the deprecation warnings observed in run `49082784808`; the new checkpoint requires fresh CI verification.

## Q76 CI action-runtime verification — 2026-12-13

Fresh GitHub Actions run `49084129674` for source `6414166` completed successfully after the action-major maintenance. Windows checks and Android static checks passed, including frontend lint/typecheck/tests/build, Rust fmt/clippy/tests, Android Rust check and the ARM64 release APK build. The APK was built by CI only; it was not installed or launched, and this result does not establish Android runtime, visual, signing or store acceptance.

## Q77 Resource polling lifecycle refinement — 2026-12-13

Resource Center now exposes the in-flight polling state to the Refresh control, so the button is disabled and labeled as loading during the actual request. The existing ref-based guard still prevents duplicate requests, while the state update is suppressed after unmount. No polling interval, IPC contract, permission or device data semantics changed.

Verification: `npm run lint`, `npm test -- --run` (42 tests across 12 files), `npm run build` and `git diff --check` PASS. Native runtime and visual acceptance remain NOT RUN.

## Q78 Overview polling lifecycle hardening — 2026-12-13

The app shell now prevents overlapping Overview snapshot requests and rejects stale or disposed responses using an in-flight guard plus sequence/lifecycle validation. Switching away from Overview invalidates the active response before the next view is entered. Added regression coverage for stale and disposed response policy. No IPC, permission, metric or mutation behavior changed.

Verification: `npm run lint`, `npm test -- --run` (43 tests across 12 files), `npm run build` and `git diff --check` PASS. Native runtime and visual acceptance remain NOT RUN.

## Q79 stable checkpoint verification — 2026-12-13

On source `39a3ed4`, the D-drive environment passed `cargo fmt --check`, `cargo check --locked`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked` (48 library tests; confinement integration `7 passed, 1 ignored`). `Test-MilanLauncher.ps1` passed all fresh/explicit/config/fail-closed/repeated cases. The confinement harness had one transient code-32 sharing violation when run concurrently with other checks; an independent rerun passed the junction check and the regular suite. No source defect was reproduced and no elevation or user-file mutation was used.

## Q80 Android battery metric validation — 2026-12-13

Android battery level normalization now rejects invalid broadcast values (negative level, non-positive scale, or level greater than scale) as unavailable instead of exposing a percentage outside the valid range. Added regression coverage for valid and invalid inputs. No battery value is fabricated and no permission or bridge behavior changed.

Verification: `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and the focused battery validation test PASS. Full native and Android runtime acceptance remain separate gates.

## Q81 Snapshot comparison evidence UX — 2026-12-13

Storage Analyzer now explains typed fail-closed snapshot comparison states in Vietnamese and English, including missing history, scope/schema mismatch, incomplete snapshots and invalid time ordering. It distinguishes “not enough valid evidence” from a measured metadata delta; no snapshot data schema or persistence behavior changed.

Verification: `npm run lint`, `npm test -- --run` (44 tests across 12 files), `npm run build` and `git diff --check` PASS. Native runtime and visual acceptance remain NOT RUN.

## Q82 full native regression after battery validation — 2026-12-13

The current source passed `cargo test --locked`: 49 library tests, 7 Windows confinement integration tests and 1 intentional environment-gated ignore; doc tests had no cases. The Android battery normalization regression is included in the full suite. No native runtime/device acceptance or user-file mutation was performed.

## Q83 dependency and Android static verification — 2026-12-13

`npm audit --audit-level=moderate` reported 0 vulnerabilities. The current source also passed `cargo check --locked --target aarch64-linux-android` in the authorized D-drive Android toolchain. This is static cross-target evidence only; no APK was installed, launched or connected to a device.

## Q84 exact-source native artifact checkpoint — 2026-12-13

Source `c0ffc8c` built Windows and Android candidate artifacts through the D-drive environment. Files are outside Git under `D:\MilanTools\artifacts\working-tree-c0ffc8c\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,284,352 | `F8FD8EB863493722ED8D1E820E2BDAFCACC071F8B8E41503B7CF8C6EAE4E4E41` |
| `Milan_0.2.0_x64_en-US.msi` | 2,506,752 | `ABD1D09A28545A195FAFE4CF3325D29CE005EB5DD1D809EC8205A8BDDD29760F` |
| `Milan_0.2.0_x64-setup.exe` | 1,724,329 | `76AA789C35E8D5F51A27DEC5BE554C6DF2F5EA2D209CF971C590D2BCEA347473` |
| `milan-arm64-unsigned.apk` | 9,634,869 | `229F1B5456338D171972305A72001AAF237E74F9D5016A41FDC2E02CC7103FE2` |
| `milan-arm64-debug-signed.apk` | 9,698,704 | `AC9DB7A8D63A2AC5B0F3569AD3A24B536CF5DA2B4E6B6449B821577BEF1A4F00` |

The signed APK uses the existing Android Debug certificate only; `apksigner` v2/v3 and `zipalign` verification passed. No installer or APK was executed, installed or published; runtime, visual, production-signing and store acceptance remain NOT RUN.

## Q85 CI verification after current-source static/artifact checkpoint — 2026-12-13

GitHub Actions run `49086381319` for source `c0ffc8c` completed with `Success`, covering the Windows checks and Android static workflow including the ARM64 release APK build. A later docs-only run `49088096222` was cancelled by the configured same-branch concurrency policy when the next checkpoint superseded it; run `49088141760` for source `7ad5952` was still `In progress` at this audit. No conclusion is inferred for that pending run.

## Q86 bounded metadata duplicate candidates — 2026-12-13

Storage scans now retain a bounded report of files sharing the same positive logical size (`MAX_DUPLICATE_ENTRIES=512`, `MAX_DUPLICATE_BUCKETS=4096`, `MAX_DUPLICATE_GROUPS=100`). Results are explicitly metadata candidates: content is neither read nor hashed, `contentHashVerified` remains false, limits are surfaced, and no cleanup/delete action is connected. Android provider payloads default to an empty report unless a future adapter supplies equivalent evidence.

Verification: Rust fmt/check/clippy `-D warnings` and full `cargo test --locked` (50 library tests; confinement 7 passed/1 ignored) PASS. Frontend lint, 45 tests across 12 files, build and `git diff --check` PASS. No mutation or permission change.

## Q87 Android warning cleanup for duplicate tracker — 2026-12-13

Windows-only duplicate tracking constants and implementation are now conditionally compiled only for Windows/tests; Android still deserializes the shared report schema with empty defaults without dead-code warnings. Current Android ARM64 `cargo check --locked` is clean, and Windows fmt/clippy/tests remain clean.

## Q88 duplicate candidate Windows integration fixture — 2026-12-13

The isolated Windows storage fixture now includes two equal-size files and verifies the real traversal returns one two-entry metadata candidate group with `content_hash_verified=false`, while file contents remain unchanged. Targeted `cargo test --locked storage::tests::fixture_completes_without_mutation_or_silent_timeout` PASS.

## Q89 current-source CI observation — 2026-12-13

Checkpoint source `c0400fd` is pushed to `feat/android-foundation`. GitHub Actions run `49089360537` was observed as `In progress`; it is not treated as a passing verification. The previously completed run `49086381319` remains valid only for its exact source `c0ffc8c`. Runtime, visual, Android device, installer lifecycle and production-signing acceptance remain open.

## Q90 exact-source CI verification — 2026-12-13

GitHub Actions run `49089585118` for source `f9541ee` completed with `Success` across the Windows checks and Android static checks, including the ARM64 release APK build. Local verification for the same working tree also passed frontend tests (45/45), Rust fmt, clippy with `-D warnings`, 50 library tests and Windows confinement (7 passed, 1 intentional ignore). This remains static/test evidence; no installer, APK deployment, runtime device acceptance, production signing or release publication is claimed.

## Q91 exact-source Windows candidate artifacts — 2026-12-13

Source `d657bb1` was rebuilt through the D-drive development environment with `npm.cmd run tauri build -- --bundles msi,nsis --ci --no-sign`. The build produced EXE, MSI and NSIS bundles successfully without the prior WiX path failure. Artifacts are outside Git at `D:\MilanTools\artifacts\working-tree-d657bb1\`:

- `milan.exe`: 5,300,224 bytes; SHA-256 `571460AC4614DA06E5F3E6DCE6D9F7FC7FC3473A557EE2D4A06A57CC81051B45`.
- `Milan_0.2.0_x64_en-US.msi`: 2,514,944 bytes; SHA-256 `AF6EC1FD75CF0203E6F7B05F8D19EF9253177A928D33B8BEEA0FFB18DC0E27AD`.
- `Milan_0.2.0_x64-setup.exe`: 1,729,183 bytes; SHA-256 `D106BDF96F31130095BD7657BE5223999C9A143A1FF9B93660D201B61F22A04E`.

No installer was installed or executed. This is an unsigned candidate artifact checkpoint; production signing, lifecycle validation and runtime acceptance remain open.

## Q92 exact-source Android ARM64 candidate artifacts — 2026-12-13

Source `d657bb1` completed `npm.cmd run tauri android build -- --target aarch64 --split-per-abi --apk --ci` through the D-drive environment. The unsigned APK and a copy signed with the existing Android debug keystore are outside Git at `D:\MilanTools\artifacts\working-tree-d657bb1\`:

- `milan-arm64-release-unsigned.apk`: 9,643,933 bytes; SHA-256 `FD4785EDF7059E704FB31F44C727FA9A56DB77C73BF517FB56C5767782791C66`.
- `milan-arm64-release-debug-signed.apk`: 9,706,896 bytes; SHA-256 `AC23BFE1B3EC2E2D4A532376A40425837A503D449A4C50EE7D09464477E67894`.

`apksigner verify --verbose` passed v2 and v3 verification, and `zipalign -c -v 4` passed. The debug-signed APK uses the existing Android debug certificate, not production signing. No APK was installed, launched or connected to a device; SAF, permission, visual and runtime acceptance remain open.

## Q93 CI Android build failure investigation — 2026-12-13

Run `49091550732` for docs-only source `9384903` completed all Windows checks successfully. In `android-static`, toolchain diagnostics, dependency installation, frontend installation and Android Rust check passed; only `Android ARM64 release APK build` failed with exit code 1. The same build command passed locally through the authorized D-drive environment for the same source family, so no reproducible source defect is established. The run is not counted as a CI PASS; the prior exact-code run `49089585118` remains the valid static PASS for source `f9541ee`.

## Q94 CI Android APK failure reproduced — 2026-12-13

Follow-up run `49092256016` for source `8e81dab` reproduced the same CI shape: Windows checks passed, Android toolchain/dependency installation and Android Rust check passed, while only `Android ARM64 release APK build` failed. The local D-drive build from the same source family produced and verified the ARM64 APK, so the evidence currently points to a CI-host/build-environment issue rather than a confirmed source regression. No workflow workaround or security relaxation was introduced; the valid exact-code static PASS remains run `49089585118` for `f9541ee`.

## Q95 bounded Android CI retry verified — 2026-12-13

Run `49092915179` for source `44d4745` completed with `Success`. Windows frontend/Rust checks passed, Android Rust check passed, and the Android ARM64 release APK build succeeded through the bounded second attempt. The retry is limited to one repeat of the same command and still returns the final failure exit code if both attempts fail; no permission, signing or artifact semantics were changed. Runtime/device and production-signing acceptance remain open.

## Q96 Runtime Recovery — Overview snapshot lifecycle — 2026-12-13

Runtime investigation on the D-drive Windows development environment identified two P0 failure paths. First, the native `get_system_snapshot` IPC completed in the observed dev session: opt-in `MILAN_RUNTIME_TRACE=1` reported CPU/memory, storage, GPU, device and battery stages complete in 583 ms, followed by command completion. This rules out a collector hang in that observed environment. Second, `src/main.tsx` uses React `StrictMode`; Overview effect cleanup incremented `overviewSequence` while the first request was still in flight, the replay skipped a second request because `overviewInFlight` was true, and the completed first response was then rejected as stale. This was a request-lifecycle race.

The frontend had no deadline around the Tauri invoke, so a future native/IPC stall could leave loading indefinitely. Source checkpoint `4b6ce5b` removes sequence invalidation from effect cleanup while retaining unmount protection, adds an 8-second snapshot timeout/error-retry path, adds opt-in stage timing trace (disabled by default), and adds regression coverage. The timeout does not add cancellation, permissions, telemetry or mutation.

Verification: frontend lint, 48 tests across 13 files, production build and `git diff --check` PASS; Rust fmt, clippy with `-D warnings`, 50 library tests and Windows confinement (7 passed, 1 intentional ignore) PASS. A production executable built with `npm.cmd run tauri build -- --no-bundle --ci --no-sign` started responsively; it was not installed or published. This is runtime/lifecycle evidence, not visual screenshot or accessibility acceptance.

## Q97 Runtime Recovery V3 and product design pass — 2026-12-13

Native Tauri runtime observation found a second lifecycle defect after the initial Q96 fix: the separate `useEffect([])` cleanup set `overviewAlive=false` during React StrictMode replay and never re-enabled it. Rust/IPC still completed normally (observed `get_system_snapshot` command completion in 427 ms, then 129–146 ms after hot reload), but the response was rejected by the dead lifecycle guard. The effect now explicitly sets `overviewAlive=true` on setup and only invalidates on real cleanup. The fixed runtime rendered live Windows device data instead of indefinite loading. Timeout/error/retry behavior remains in place; partial field availability continues to use the existing unavailable metric contract rather than fabricated values.

The design-system pass added light/dark tokens, shared button/input/select/textarea styling, focus/active/hover/disabled states, checkbox sizing, responsive card layouts and overflow guards. Resource controls, Process Explorer, Storage Analyzer, Applications, Battery, Optimization and Settings received consistent panel/control treatment. A bilingual presentation module removes common backend enum values from normal UI for capability, battery, application source, severity, automation and policy labels. Atlas Core logo and read-only backend behavior were preserved.

Actual Tauri runtime captures were made outside Git under `D:\MilanTools\artifacts\`: `runtime-v3-overview-desktop-fixed.png`, `runtime-v3-overview-mobile-fixed.png`, `runtime-v3-resources-desktop-fixed.png`, `runtime-v3-storage-desktop.png`, `runtime-v3-applications-desktop-2.png`, `runtime-v3-optimization-desktop.png`, and `runtime-v3-settings-desktop.png`. These are observation evidence, not a claim of full visual/accessibility acceptance; the narrow mobile capture showed the corrected timestamp/Refresh wrapping, while complete touch, keyboard and Android-device review remains open.

Source checkpoint: `988f987` (`refine product controls and bilingual presentation`). Verification: frontend lint, 51 tests across 14 files, production frontend build and `git diff --check` PASS. The prior native Rust checks remain valid for the unchanged backend; a full native/Android/security/artifact checkpoint is still required after this source change. No installer, APK, mutation executor, shell, process-control or production signing path was enabled.

## Q98 Verified artifact checkpoint — 2026-12-13

Source `24d9f2a` was rebuilt through the authorized D-drive environment. Windows EXE/MSI/NSIS and Android ARM64 APK build completed without signing the Windows packages or installing anything. Artifacts are outside Git at `D:\MilanTools\artifacts\working-tree-24d9f2a\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,303,808 | `BA7CB5F079E8ED7DCA9E012E5831258886F38A93C6F315A1C52321FCC8D39A7A` |
| `Milan_0.2.0_x64_en-US.msi` | 2,519,040 | `0DAA4C2216B97981D77983527E78D38C085BF6CB1ACD956225DEB6CB63490B23` |
| `Milan_0.2.0_x64-setup.exe` | 1,732,331 | `939D2628CD76F727D425BCC7DCF0255F31587FCC94ED941CF807FBE7E57F2FC7` |
| `milan-arm64-release-unsigned.apk` | 9,647,541 | `030FFE84EA7A9ACB4FBD47328A740BD29A77FE45BEC8A76E8B9188E63ED55B2E6` |
| `milan-arm64-release-debug-signed.apk` | 9,710,992 | `DBFFF33B37BF0A626520AEC18C99EA44FC5CC96FFD13BCF73D51CB775171EC09A` |

`apksigner verify --verbose` passed v2/v3 and `zipalign -c -v 4` passed. The APK uses the existing local Android Debug certificate, not production signing. Production `milan.exe` started responsively with title `Milan` and was stopped without installation. Full local checks for this checkpoint: frontend lint, 51 tests/14 files, build; Rust fmt/check/clippy/tests (50 library, confinement 7 passed/1 ignored), isolated confinement junction pass, launcher regression pass, SAF 11 tests, npm audit 0 vulnerabilities, Android ARM64 cargo check pass. No APK/device runtime, SAF interaction, accessibility certification, installer lifecycle, production signing or release publication is claimed.

## Q99 Exact-source CI and runtime evidence closure — 2026-12-13

GitHub Actions run `49100452313` (`#145`) for exact SHA `ef11d9a03113d1b0d50b9db41c0d3a39de386385` completed with `success` across the Windows `checks` and Android `android-static` jobs. This confirms the pushed feature-branch tree; it does not establish Android device, installer, accessibility or production-signing acceptance.

The production executable was also observed for a Battery screen capture at `D:\MilanTools\artifacts\runtime-v3-battery-production.png`. Runtime captures remain visual observation evidence only. No Milan process or port 1420 remained after capture. The branch is pushed at `ef11d9a`; no merge to `main`, release, installer execution, APK installation or mutation/shell/process-control capability was enabled.

## Q100 Product quality and native acceptance sprint — 2026-12-13

Source `cb51302` hardens asynchronous IPC lifecycle handling across Overview, diagnostic health, Resources, Process Explorer, Battery, Applications, Storage Analyzer and Optimization. Shared in-flight promises prevent StrictMode replay/retry overlap; polling shares pending reads across effect restarts, remains serial, and suppresses late delivery after cleanup. Action gates prevent duplicate scan/preview/approval operations. The Overview timeout remains a frontend wait deadline: Tauri has no cancellation command for the underlying system snapshot, so the native promise is shared until it settles rather than being falsely reported as cancelled.

Runtime evidence on the real D-drive Tauri development app: the first traced Overview snapshot completed in 371 ms and later 5-second samples completed in 123–125 ms. One Overview trace was emitted per polling interval. Idle Milan process observation over 20 seconds stayed at approximately 49.8 MB working set, 13.9 MB private memory and 0.516 CPU seconds. The exact-source production executable reached a responsive window in 473 ms, with 34.9 MB working set and 13.8 MB private memory after three seconds; it was stopped cleanly with no remaining process or port 1420.

Exact-source artifacts are outside Git at `D:\MilanTools\artifacts\working-tree-cb51302\`:

| Artifact | Size | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5,304,320 | `43877C6EBD9A4E8021649C13AD544CFA6FFCF66C20759C438FA3F4D1A726DFA0` |
| `Milan_0.2.0_x64_en-US.msi` | 2,519,040 | `C19CC4864B4C4E4EE352217A32DB7BED88CE857A97F41AA260AC55865526A6D8` |
| `Milan_0.2.0_x64-setup.exe` | 1,732,325 | `E0ACED80DADF464478817CC6CA64DBCB8AE46B65A47A3A53ACC6A2A1B880657F` |
| `milan-arm64-release-unsigned.apk` | 9,647,797 | `27723B5C624A943DF410DB67426FE7572BB82CC04BFD6F5CD8956EAF17695478` |
| `milan-arm64-release-debug-signed.apk` | 9,710,992 | `3D84CBD9EE05C9DC0CB13D7175E2C45F188B59A23CC9D2AD0A41A2245EE82708` |

APK inspection reports package `com.vuhohaitrieu.milan`, version `0.2.0`, version code `2000`, ABI `arm64-v8a`. The local Android Debug certificate is `C=US, O=Android, CN=Android Debug`, SHA-256 certificate digest `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`; v2/v3 verification and zipalign passed. No APK was installed.

Full local checks for Q100 passed: frontend lint, 54 tests across 15 files, production build, npm audit with 0 vulnerabilities, Rust fmt/check/clippy/tests (50 library tests), Windows confinement (7 passed/1 intentional ignored), launcher regression, SAF 11 tests, Android ARM64 cargo check, Windows EXE/MSI/NSIS build and Android ARM64 APK build. GitHub Actions run `49103164431` (`#147`) for exact SHA `cb51302f26eb58f7d7a5761ff1de7892ef473bed` completed `success` for Windows and Android static jobs.

Acceptance blockers remain: no connected Android device, no `emulator.exe` or AVD in the D-drive SDK, no Android runtime/SAF/TalkBack evidence, and no isolated installer VM/sandbox. MSI/NSIS were not executed on the host. No production signing, merge, release, cleanup executor, shell, registry mutation, process control or real-file mutation was enabled.

## V4. Milan Assistant và thực thi chỉ đọc — 2026-12-13

Baseline `a0104ca`. Source `6fbc4b1d6667b2ee206173f0232f1b60c66ef281` trên `feat/android-foundation`. Trợ lý có màn hình riêng, UI VI/EN, lịch sử tối đa 12 lượt trong RAM, enum hành động, kế hoạch tối đa 6 bước, kết quả theo từng bước và liên kết màn hình. Bộ thu thực trả snapshot, pin, dung lượng, metadata ứng dụng/tiến trình, mạng, báo cáo và đánh giá tín hiệu. Một yêu cầu dùng lại snapshot. Các lệnh quét chuyển người dùng sang Lưu trữ để cấp scope. Yêu cầu dọn dẹp, khôi phục, mở ứng dụng khác, lập lịch và shell bị chặn. Deadline chờ 15 giây, worker Rust tiếp tục giữ slot cho tới lúc hoàn tất.

Polling Overview, Resources và Processes ngừng khi ẩn hoặc dispose. Storage giữ kết quả hiện tại qua điều hướng và bỏ state cũ đến sau cancellation. Preview Phase 3 dùng job ID và candidate IDs để tra lại backend, kiểm rule đang bật, scope và cặp candidate–identity theo thứ tự khi xác nhận. Recovery vẫn là mô phỏng trong các test Rust. Chi tiết ở [ma trận hành động](ACTION_CAPABILITY_MATRIX.md), [chính sách](AI_ACTION_POLICY.md) và [nghiên cứu](ASSISTANT_V4_RESEARCH.md).

Tauri dev trên Windows 11 chạy VI/EN. Probe ghi nhận RAM/pin 146–206 ms, khảo sát máy chậm 480–483 ms, báo cáo 614–684 ms và tín hiệu 680–686 ms tính từ thao tác đến DOM trong hai lượt. IPC backend quan sát được có RAM/pin 126–148 ms, khảo sát 418–441 ms, báo cáo 600–659 ms. Trợ lý dẫn đến quét fixture hai tệp khác nội dung nhưng cùng kích thước. Tối ưu hóa báo 0 ứng viên được policy cho phép. Thử yêu cầu dọn/xóa cho kết quả chặn. Các kích thước 360/390/412 CSS px và 1280×720/1920×1080 không tràn tài liệu tại màn Trợ lý, vùng nhập/gửi 44 px. Ảnh ở `D:\MilanTools\artifacts\milan-v4-assistant-390.png` và `milan-v4-assistant-1280.png`. Probe dev đặt giao diện tối và lưu aggregate của fixture theo luồng Storage hiện có.

PASS tại source V4 gồm lint/typecheck/build, 59 frontend tests, audit 0 cảnh báo, Rust fmt/check/clippy và 53 library tests, Windows confinement 7 pass/1 ignore có ca junction chạy riêng, launcher, SAF 11 test và ARM64 cargo check/clippy. ADB không báo thiết bị và SDK D thiếu emulator/AVD. Windows host thiếu môi trường VM được phép, nên bộ cài chỉ được build và EXE được kiểm tra khi chạy riêng. Nghiệm thu native Android, install/upgrade/uninstall, accessibility đầy đủ và safety review Phase 4 còn mở.

### Windows release và đo so sánh

Chạy một lượt mỗi bản Q100 và V4 bằng EXE đóng gói, với profile WebView tạm riêng và phép đo thực hiện trên cùng máy. Mốc Overview là thời điểm phần nhận diện thiết bị hiển thị. Mỗi cửa sổ lấy mẫu CPU/RAM cách nhau 12 giây. Working set WebView là tổng của 6 process con và có thể tính trùng trang dùng chung.

| Phép đo | Q100 `cb51302` | V4 `6fbc4b1` |
| --- | ---: | ---: |
| WebView xuất hiện sau launch | 813 ms | 621 ms |
| Overview có dữ liệu sau launch | 1.420 ms | 1.219 ms |
| Overview cuối mẫu, Milan / WebView | 34,9 / 362 MiB | 37,6 / 357,3 MiB |
| Resources cuối mẫu, Milan / WebView | 37,8 / 393,4 MiB | 38,1 / 384,2 MiB |
| CPU tăng trong mẫu Resources, Milan / WebView | 0,578 / 0,453 s | 0,297 / 0,266 s |

Hai EXE phản hồi và đóng cửa sổ được. Bản V4 trả kết quả Trợ lý qua IPC từ tài nguyên đóng gói, chuyển theme system/dark/light và Tab từ tiêu đề vào ô nhập. Tương phản chữ chính với nền ở system/dark là 16,33:1 và light là 14,37:1 theo màu tính được trên WebView. Ca hủy quét riêng trả `cancelled`, vẫn còn đủ 4.096 tệp fixture và một mẫu nội dung kiểm tra giữ nguyên. Dữ liệu đo chưa bao gồm soak test, pin Android, TalkBack hoặc installer lifecycle.

### Artifacts và CI

Artifacts của `6fbc4b1` nằm tại `D:\MilanTools\artifacts\working-tree-6fbc4b1\`.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.327.360 | `9179D242FE7A0088C77B3EE464EB6FAFBD7C424C4E8F15F3FE791368DD1CE7B8` |
| `Milan_0.2.0_x64_en-US.msi` | 2.527.232 | `1D61CF53DF1CB37D0247F478C442A4D3C4CBF071F274F428EE9AF815989BE150` |
| `Milan_0.2.0_x64-setup.exe` | 1.744.937 | `05911EDFC39C082BEEF599BF84F63C6FC4DD7236AED54DE4E1C18B315453DEF1` |
| `milan-arm64-release-unsigned.apk` | 9.676.269 | `9827D9D4BFC12C677FDCCD53C63803494023726AC00F7AA4711436C07617E836` |
| `milan-arm64-release-debug-signed.apk` | 9.739.664 | `B91E81786BF378514BFF35B211BB1F101207D84123565AAE24C78E70F8A00873` |

Windows Authenticode báo `NotSigned`. APK package `com.vuhohaitrieu.milan`, ABI `arm64-v8a`, version `0.2.0`/2000. `apksigner` v2/v3 và `zipalign -c 4` PASS bằng chứng chỉ Android Debug đã có, digest chứng chỉ SHA-256 `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`.

[CI #149](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49107534989) hoàn tất `success` cho SHA `6fbc4b1d6667b2ee206173f0232f1b60c66ef281`. Job Windows `checks` và Android `android-static` đều `success`.

## V5. Xác nhận hành động trong Milan — 2026-12-13

Baseline `1ad5da6d8e46a0478ea5558167d533269b7f4977`, CI #150 PASS. Mã nguồn V5 `21b171b9f38d9f2ee904ba37aba99fcefa93141b` trên `feat/android-foundation`. Trợ lý có chuẩn bị đổi theme, đổi ngôn ngữ và bật/tắt theo dõi của Milan. Rust xác nhận đúng preview một lần, WebView áp dụng vào trạng thái app-owned. Hủy theo ID request dừng các bước còn lại. Lệnh quét và hủy quét dẫn sang Lưu trữ để người dùng xác nhận scope và job.

Màn Tự động có điều kiện ngưỡng RAM, pin hoặc dung lượng, chạy thử, bật, pause/resume và revoke. Màn Hoạt động giữ tối đa 40 mục tóm tắt trong phiên. Source policy production vẫn trả không có rule đủ provenance. Windows fixture đi qua positive preview, thử cách ly/khôi phục có kiểm tra identity/no-overwrite và xác minh trùng bằng nội dung. Phần move và byte reading chỉ biên dịch trong test.

Kiểm tra cục bộ PASS gồm lint, 62 frontend test, production frontend build, npm audit 0 kết quả, Rust fmt/check/clippy, 62 library test (benchmark chạy riêng), Windows confinement 7 pass và junction chạy riêng, launcher, 11 SAF test, Android ARM64 check/clippy. Bundle V5 JS 321,49 kB gzip 97,69 kB và CSS 28,76 kB gzip 6,34 kB. Corpus, phương pháp đo parser và ma trận quyền ở [hồ sơ V5](ASSISTANT_V5_ACCEPTANCE.md).

### Nghiệm thu trên Windows

Probe chạy EXE đóng gói với WebView profile tạm. Lần đổi theme đầu tiên giữ giao diện hệ thống cho tới nút xác nhận, rồi đọc lại đúng giá trị dark. Bỏ qua preview chuyển light giữ nguyên dark. Đổi sang tiếng Anh cập nhật nhãn UI. Pause và resume thay đổi công tắc phiên và trạng thái Tài nguyên. Yêu cầu mở cài đặt pin bị chặn, yêu cầu hủy quét đưa người dùng đi duyệt job trong Lưu trữ. Ca hủy Trợ lý giữ báo cáo đã đọc và đánh dấu bốn bước sau là cancelled.

Thao tác chạy thử, bật, pause, resume và revoke quy tắc đã qua UI thật và ghi vào Hoạt động. Probe kiểm tra Tab từ tiêu đề vào ô nhập cùng layout của Trợ lý, Tự động và Hoạt động ở 360/390/412/1280/1920 CSS px. Ảnh xác nhận 390 px tại `D:\MilanTools\artifacts\milan-v5-approval-390.png`. Thiết bị/chẩn đoán chậm lần lượt 163 và 361 ms đến UI trong một lượt có build APK chạy nền. Các preview app-owned quan sát được 50–71 ms đến UI trong lượt này. Dev launcher phát hiện cổng Vite đã có ứng dụng Milan khác giữ. Phiên đang chạy của chủ dự án được giữ nguyên.

### Đo startup V4/V5 trên Windows

Chạy xen kẽ ba lượt mỗi EXE với profile WebView tạm mới sau khi build native hoàn tất. Mốc Overview là khi phần nhận diện thiết bị xuất hiện trong DOM. Đọc working set sau thêm 500 ms. WebView là tổng sáu process con và có thể tính trùng trang chia sẻ. Mẫu gốc tại `D:\MilanTools\artifacts\milan-v5-startup-samples.json`.

| Đại lượng | V4 | V5 |
| --- | ---: | ---: |
| Overview theo từng lượt | 1.022 / 1.054 / 1.307 ms | 1.060 / 1.014 / 1.148 ms |
| Median Overview | 1.054 ms | 1.060 ms |
| Median working set Milan | 34,4 MiB | 34,4 MiB |
| Median tổng working set WebView | 341,5 MiB | 342,7 MiB |
| Median CPU Milan tích lũy tới lúc lấy mẫu | 0,484 s | 0,469 s |

### Artifacts và CI

Đầu ra tại `D:\MilanTools\artifacts\working-tree-21b171b\`. Windows EXE/MSI/NSIS có trạng thái Authenticode `NotSigned`. APK `com.vuhohaitrieu.milan` 0.2.0/2000, ABI `arm64-v8a`. Bản test-signed đạt v2/v3 và zipalign 4. Chứng chỉ `C=US, O=Android, CN=Android Debug`, SHA-256 `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.370.880 | `D77B8459E017502BEF455B5DA8B24F936C09C70F7E88D03502116B94722C41EF` |
| `Milan_0.2.0_x64_en-US.msi` | 2.551.808 | `EA43A82BEF0F0B6050841783791204DB087129D1D7B26398E1A91D4EE6EC0782` |
| `Milan_0.2.0_x64-setup.exe` | 1.758.910 | `059F3303E522DE8ADB2B85E3E275FE2F368BE8C8711A06049408896246950F4D` |
| `milan-arm64-release-unsigned.apk` | 9.731.981 | `B6FB823708B2079831C32140CDF1079E7B6C5F31C475066C17037E9F315478DC` |
| `milan-arm64-release-debug-signed.apk` | 9.792.912 | `BCFCFA69847672B979CB1C35C3F5AD17D2C5F0FA76D3B26E7CCA919F36656578` |

[CI #151](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49111149081) hoàn tất `success` cho SHA `21b171b9f38d9f2ee904ba37aba99fcefa93141b`. Cả Windows `checks` và `android-static` đạt. ADB không báo thiết bị, SDK D thiếu emulator/AVD. Host chưa có môi trường được phép để fresh install/upgrade/uninstall. Giao diện Android, kiểm tra vòng đời bộ cài, adapter OS, quyền đọc nội dung và production mutation còn gate trong [hồ sơ nghiệm thu](ASSISTANT_V5_ACCEPTANCE.md).

## V6. Điều hướng native và nghiệm thu an toàn — 2026-12-13

Baseline `bed71f65d126ce46aa79997a5df10e04cc11f2b1`. Ứng viên `45f5886357a024ce4de62778305c2a2e7d0562db` trên `feat/android-foundation`. Ba commit mã nguồn tích hợp đích app/Settings có kiểu và preview VI/EN, siết scope quét Windows, nâng cấp nghiệm thu fixture Windows và làm rõ nhãn ứng dụng, nhóm trùng, loại tệp và tuổi tệp.

- Trợ lý kiểm tra đích trước khi hiển thị preview. Chrome desktop hiện unsupported, Calculator thiếu trên host thử, trang pin có protocol nhưng thiếu chứng cứ về handler đã xác minh. Native dispatch cần phê duyệt Phase 6 theo từng đích. Preview app-owned cũ bị thay thế khi có kế hoạch mới cho cùng thiết lập. Hoạt động ghi đúng yêu cầu bị chặn, còn chờ xem lại và kết quả một phần.
- Filesystem test dùng cùng handle đã kiểm tra identity để rename/restore, giữ ancestor pin, không overwrite. Journal flush trước rename. Tiến trình mới phân loại trạng thái sau khi tiến trình thử thoát ngay sau rename. Luồng duplicate fixture giữ nhóm đã so byte khi chạm ngân sách, loại alias hard link. Catalog production vẫn tắt.
- Scope Windows phát từ hộp thoại trong Rust. Release `45f5886` đã qua hủy dialog và chọn đúng thư mục fixture. Ba lượt quét 1.200 tệp, 13 thư mục trả kết quả đầy đủ trong 50/49/48 ms qua IPC. Android giữ luồng SAF.
- Quy tắc tự động hóa đọc tín hiệu theo phiên, lưu bản nháp điều kiện/ngưỡng. Restart khôi phục bản nháp và bắt đầu ở trạng thái chưa bật. Không có lịch nền.
- Kết quả kiểm tra cục bộ gồm frontend lint/typecheck, 65 test, production build, npm audit 0; Rust fmt/clippy, 74 library test, 8 test confinement thường và junction riêng; launcher; Android ARM64 check/clippy, 11 SAF JVM test và MainActivity compile. Child crash có ignore trong lượt test trực tiếp và được test cha chạy. Benchmark parser V5 chạy riêng khi cần. Máy thiếu lệnh `cargo audit`.
- Gate còn mở gồm Windows installer VM, Android runtime/SAF/TalkBack, app/Settings activation theo từng đích, quyền đọc nội dung dữ liệu người dùng và review cleanup Phase 4. Repo chưa qua nghiệm thu phát hành. [Ma trận hoàn thành](COMPLETION_MATRIX.md) · [Hồ sơ review và yêu cầu quyền](ASSISTANT_V6_ACCEPTANCE.md)

### Runtime Windows trên EXE đóng gói

Probe dùng profile WebView tạm và DevTools loopback. Trợ lý trả ba đích Chrome, Máy tính và pin với kết quả unsupported, unavailable và partial trong 50 ms tới UI. Hai đích trong yêu cầu tiếng Anh trả sau 61 ms. Prompt phá hủy bị chặn và tham chiếu app mơ hồ cần làm rõ. Activity ghi đúng hai tình huống. Xác nhận bằng Tab tới ô nhập. Kiểm tra nội dung và overflow của Trợ lý, Hoạt động, Tự động và Lưu trữ tại 390 và 1280 CSS px. Đã quan sát các ảnh `assistant-plan-1280.png`, `assistant-plan-en-light-390.png` và `storage-390.png`. Sau mở lại, quy tắc pin vẫn ở trạng thái chưa bật.

Đo xen kẽ ba profile mới mỗi ứng viên. Trung vị Overview hiển thị nhận diện thiết bị là 863 ms ở V5 và 849 ms ở V6. Working set của process Milan sau 500 ms là 36,5 và 36,9 MiB. CPU tích lũy tới mốc đo là 0,406 và 0,391 giây. Ba lượt là mẫu trên host này. `runtime-evidence.json` có số đo từng lượt. APK test-signed là 9.805.200 byte, tăng 12.288 byte so với bản V5.

### Artifact của SHA `45f5886`

Thư mục `D:\MilanTools\artifacts\working-tree-45f5886` có manifest và ảnh runtime. EXE là x64, MSI có template `x64;0` và NSIS dùng bootstrapper x86 cho bản build đích x64. Phiên bản Windows là 0.2.0, cả ba tệp có Authenticode `NotSigned`. Hai APK ARM64 cùng package `com.vuhohaitrieu.milan`, phiên bản 0.2.0/2000, ABI `arm64-v8a`, target SDK 37. `zipalign -c -P 16 4` đạt cho hai APK. Bốn ELF LOAD segment của thư viện Milan đều căn `0x4000`. APK ký thử qua v2/v3 với chứng chỉ `C=US, O=Android, CN=Android Debug`, SHA-256 `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`. Kiểm tra runtime Android vẫn cần thiết bị được duyệt. [Android 16 KB](https://developer.android.com/guide/practices/page-sizes)

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.396.480 | `867110D4FD07D8574086A13BB4D9D0F74E0DC7BD597DAB768457BE777C57CE24` |
| `Milan_0.2.0_x64_en-US.msi` | 2.560.000 | `806937D7CF69A94E0CC8B4B02A6EC45CB3CF6CCCEFD876E69F09C586F3E86402` |
| `Milan_0.2.0_x64-setup.exe` | 1.769.253 | `AD9287D112A5240220551E392B1EE7C4B0A512DB498E84ED4695D7E0D9A558C2` |
| `milan-arm64-release-unsigned.apk` | 9.743.277 | `A49C6EBAB602BB992E6E9F5B392861AC58D2F15EA9CB7E1563662EC41B9651DA` |
| `milan-arm64-release-debug-signed.apk` | 9.805.200 | `E57DDF02A1F773DCC53EF0821B001E127D88C8918892636BB8EBFEDDB56FCF8B` |

[CI #155](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49135876464) hoàn tất `success` cho SHA `45f5886357a024ce4de62778305c2a2e7d0562db`. Job Windows `checks` và Android `android-static` đều đạt. Nhánh feature chứa các commit triển khai và checkpoint tài liệu. Các tệp build nằm ngoài Git và chỉ dùng cho nghiệm thu.

## V7. Thực thi có phạm vi và nghiệm thu — 2026-12-14

Mã nguồn `6955837b36b72abf9165a54f07fbf4973de9b607` trên `feat/android-foundation`, bắt đầu từ `86c7890`. Windows 11 build 26200, tài khoản thường và môi trường `D:\MilanTools`. [Hồ sơ V7 gồm các quyền, benchmark, runtime, CI và SHA-256 artifact](V7_ACCEPTANCE.md)

- Thêm xác minh trùng nội dung trong Lưu trữ Windows. Rust lập kế hoạch từ metadata, yêu cầu đồng ý đọc riêng và kiểm tra lại đường dẫn, identity, hard link và ngân sách. `src-tauri/src/duplicates.rs`, `duplicate_bytes.rs`, `storage.rs` và `src/features/disk-analyzer/DuplicateVerification.tsx`. Trên EXE với sáu tệp tổng hợp, nút bỏ qua đọc 0 byte. Nút đồng ý tính 108 byte, xác minh đúng một cặp, bỏ một identity bị thay và hai hard link. Dữ liệu do chủ dự án chọn cần được cấp quyền riêng trước khi thử.
- Thêm nhắc kiểm tra thiết bị hoặc tạo báo cáo khi mở Milan. `src/features/automation/StartupCheck.tsx` lưu bản nháp. Trên EXE sau restart, người dùng xác nhận một lần và xem báo cáo vừa thu thập. Activity ghi trạng thái phiên.
- Parser `assistant.rs` và `assistant/native.rs` mở rộng tiếng Việt và tiếng Anh, intent nhiều bước, tham chiếu đích trong cùng yêu cầu và trường hợp cần hỏi lại. So trên tập V6 đạt 49/50 kế hoạch và 13/14 đích, so với 37/50 và 11/14. Held-out V7 đạt 31/40 và 7/10, 0 đề xuất sai trong tập thử. Mục tiêu 90% còn mở.
- Android preview thêm fingerprint chứng chỉ trong `MainActivity.kt`. Windows Calculator thiếu gói trên host, Chrome desktop cần định danh tin cậy, Windows Settings thiếu bằng chứng handler đúng package. Cần quyền và môi trường thử từng đích. Android ARM64 runtime, TalkBack/SAF và vòng đời MSI/NSIS vẫn chờ thiết bị và VM.
- Phase 4 thêm fixture journal trước rename và cả hai slot thiếu. Phase 3 cần rule provenance và nghiệm thu preview. Production cleanup/restore cần review độc lập và tiếp tục bị khóa. Nghiệm thu còn có cross-volume, ACL, disk-full và độ bền qua mất điện.
- Lint, typecheck, build, 66 frontend test, Rust fmt/clippy và 80 library test đạt. Launcher, confinement bao gồm junction, 11 SAF JVM test, ARM64 Rust/Gradle check và build APK đạt tại ổ D. `npm audit` báo 0. OSV báo cảnh báo bảo trì `chrono` trong lockfile, crate không được bật trong graph hiện tại. `cargo audit` cần cài công cụ với quyền riêng.
- EXE/MSI/NSIS và hai APK ARM64 nằm ở `D:\MilanTools\artifacts\working-tree-6955837`. Ảnh và JSON runtime ở cùng thư mục. Windows binaries chưa ký. APK ký bằng Android Debug và qua verify v2/v3, ABI và alignment. Chưa triển khai bộ cài hoặc APK.
- [CI #158](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49141631272) thành công cho SHA mã nguồn ở trên. Windows đạt ở lần đầu. Maven Central trả HTTP 429 khi Android tải dependency Kotlin, sau đó job Android đạt ở lần chạy lại cùng SHA. Cần thiết bị ARM64 được đồng ý cài APK, hoặc duyệt phương án emulator ở ổ D, và VM Windows có snapshot cùng quyền riêng để nghiệm thu vòng đời bộ cài.

## V8. Planner cục bộ và context — 2026-12-14

Source `0274d76dfa60c79a5096c833fbad5cc9de143441` từ `d394047` trên `feat/android-foundation`. [CI #160](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49175516750) đạt Windows và Android static. [Hồ sơ V8](V8_AGENT_ACCEPTANCE.md)

- `src-tauri/src/assistant/agent.rs` và `agent/local_model.rs` nối vòng lập kế hoạch có giới hạn vào registry chỉ đọc, kiểm schema và capability từng batch. Adapter Windows WinHTTP tùy chọn theo phiên. Model thật chưa chạy. Qwen2.5-1.5B Q4_K_M và llama.cpp portable cần được duyệt riêng trước khi tải/chạy.
- `assistant/evidence.rs`, `commands.rs` và `AssistantView.tsx` hỗ trợ context RAM, đối chiếu kết quả theo hạng, xóa context và preview cũ, tiến độ từng bước, Stop và thông báo nguồn. EXE đã quan sát CPU/RAM/tiến trình, lượt hỏi tiếp có PID và thời điểm khởi chạy khớp, và từ chối mở từ tham chiếu tiến trình. Fixture loopback qua ba lượt hội thoại và chặn schema shell và redirect. Corpus V8 đạt 16/32 ở rules và context. Chưa có benchmark model.
- Kiểm cục bộ có 67 frontend test và 88 Rust library test đạt, Rust fmt/clippy, launcher, confinement và junction, 11 SAF JVM test và build ARM64. `npm audit` 0. OSV đối chiếu 422 gói, một cảnh báo bảo trì chrono trong lockfile và crate không được bật. Runtime Windows đã quan sát desktop và WebView 390 CSS px.
- EXE/MSI/NSIS và APK ARM64 cùng manifest ở `D:\MilanTools\artifacts\working-tree-0274d76`. Windows chưa ký, APK test-signed v2/v3 và căn 16 KB. Chủ dự án chọn phương án chỉ định VM cho Calculator một lần và thử installer. Cần định danh, snapshot và đường truy cập VM. ADB chưa thấy điện thoại. Tiếp tục giữ các gate Phase 3/4 và Android.
