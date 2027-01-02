# Milan completion matrix

## Backlog bàn giao thực tế · 2027-01-02

Bảng này là backlog nghiệm thu hiện hành. Các bảng theo mốc bên dưới lưu kết quả lịch sử. Tập 150 ca và mục tiêu 57/60 giữ nguyên.

| Ưu tiên | Công việc | Thành phần | Nguyên nhân hoặc giới hạn quan sát | Điều kiện hoàn thành và bằng chứng | Trạng thái |
| --- | --- | --- | --- | --- | --- |
| P0 | Khởi chạy Windows đóng gói | Hosted transport, WebView2, Tauri | #62 xác minh EXE Medium/non-admin và cửa sổ. #64 TCP thông, HTTP chưa trả. #66 tái hiện `RPC_E_DISCONNECTED` ở controller WebView2 độc lập. | Có biên nhận token, PID listener, trang Tauri và IPC qua oracle cũ trên desktop phù hợp. [Windows #66](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53308003379) | Đã chạy EXE, BLOCKED ở WebView |
| P0 | DOC-04 trên desktop được cấp quyền | DriveGuard, adapter Notepad | C dưới dự trữ, ba VSIX khóa. Notepad hosted khác hồ sơ đã duyệt. | Ca nguyên gốc qua người dùng xác nhận foreground, hậu kiểm cửa sổ và byte TXT đúng. [Điều kiện host](AUTONOMOUS_AGENT_BLOCKERS.md) | BLOCKED |
| P0 | D–E · Dùng ứng dụng mới, menu/tab/dialog | UIA, registry, định danh đích | Có quan sát và một số primitive trong fixture. Quyền sản phẩm gắn với adapter đã biết. | Chạy trên ứng dụng chưa có workflow, thay trạng thái và hậu kiểm trong đúng scope. [Kiểm toán](GENERAL_COMPUTER_INTELLIGENCE.md) | Chưa đạt |
| P0 | Quyền theo nhiệm vụ | Consent, token tác vụ, Stop/revoke | Pilot ghi thử đang ở fixture và chờ gate Tauri tương tác. | Kiểm token hết hạn, mất focus, scope đổi, hoạt động đồng thời, Stop và hậu kiểm độc lập trước khi bật. [Chính sách](AI_ACTION_POLICY.md) | Fixture |
| P1 | A · Tìm nội dung nhiều tài liệu, xuất Word | Picker, truy xuất đoạn, `report_file` | Hiện chỉ đọc tối đa ba nguồn UTF-8 đã chọn. Tìm cả workspace theo nội dung chưa có. | Từ mục tiêu mới tìm đúng tài liệu trong scope, dẫn chứng đoạn và mở lại DOCX. [Runtime lịch sử](RUNTIME_ACCEPTANCE.md) | Một phần |
| P1 | B · Đối soát Excel | Calamine, bảng khóa, picker lưu | Có lớp ghép khóa toàn phần cho 2–3 XLSX một sheet và một cột so sánh. Hai hồi quy workbook trên runner qua. Ca Tauri #62 bị chặn ở WebView trước tác vụ. | Kiểm đủ khóa, phân biệt sai và thiếu, hậu kiểm workbook mới và giữ byte nguồn. [Mã đối soát](../src-tauri/src/workbook_reconciliation.rs) · [CI #304](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53305778144) | Backend qua fixture, chờ Tauri |
| P1 | C · Nghiên cứu nguồn độc lập | Public research, bằng chứng | Đã kiểm ba record từ hai danh mục. Metadata ấn phẩm và trích đoạn bách khoa có phạm vi chứng minh riêng. | Chạy từ giao diện Tauri và kiểm trích dẫn với nguồn đủ độc lập cho câu hỏi. [Đối chứng](AUTONOMOUS_AGENT_BENCHMARK.md) | Backend live qua fixture |
| P1 | F · Chuyển dữ liệu qua trình duyệt và app | DOM, UIA, adapters | Các lượt Edge và Win32 dùng dữ liệu tổng hợp và scope fixture. | Chạy tác vụ xuyên ứng dụng thật, mỗi lần chuyển có hậu kiểm và kiểm đích ngoài quyền. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) | Fixture |
| P1 | G · Tìm phương án thay thế | Planner, menu typed | Fixture đổi sang đích dự phòng đã cấp sau khi cửa sổ đầu đóng. | Quan sát lại, tìm phương pháp khác hợp lệ và đo lại bằng chứng trên app thật. [Đối chứng](AUTONOMOUS_AGENT_BENCHMARK.md) | Fixture |
| P1 | H · Đọc thiết bị, tác động và đo lại | Collectors, task policy | Có số liệu thật và thẻ quyền. Luồng khép kín với hiệu ứng hệ thống chưa nghiệm thu. | Đo trước và sau một hiệu ứng ít rủi ro đã được cấp quyền, dừng nếu hậu kiểm không chắc chắn. [Phạm vi](AI_ACTION_POLICY.md) | Một phần |
| P1 | I · Checkpoint và kỹ năng dùng lại | Kho trạng thái tác vụ | Có resume cho RFC và phát lại phép đọc đã chọn. Chưa có kỹ năng đa ứng dụng có phiên bản. | Kiểm resume với quan sát mới, quyền mới khi cần và dữ liệu chèn bị giữ như văn bản. [Kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) | Một phần |
| P1 | J · Mục tiêu chưa có workflow riêng | Bộ hiểu mục tiêu, planner, adapter | Mẫu đa bước mới trong fixture còn thiếu tính tổng quát. | Chạy biến thể chưa dùng để chỉnh model trên ứng dụng thật, cùng oracle và scope. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) | Chưa đạt |
| P1 | Android runtime | AOSP guest, WebView, Activity | API 34 và API 35 đều có ANR hệ thống trước cài. #29 dừng ở Home. | APK đúng SHA, guest ổn định, quan sát Overview và Activity diagnostic. Thiết bị vật lý vẫn theo quyền riêng. [Android #29](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53306046076) | BLOCKED bởi guest |
| P0 | Benchmark và chốt phát hành | Bộ chấm và runtime receipts | Native 1 BLOCKED, 149 NOT_RUN. Tập 60 acceptance chưa chạy. | 57/60 acceptance cùng các cổng an toàn, gói có nguồn và mã SHA-256. [Catalog và oracle](AUTONOMOUS_AGENT_BENCHMARK.md) | Chưa đạt |

## G0–G9 · Tra cứu theo điều kiện hoàn thành · 2027-01-02

G0 cô lập `CREATE_NO_WINDOW` trong lỗi khởi động tiến trình console giới hạn quyền trên runner. Host vẫn dưới ngưỡng DriveGuard. G1 thêm SmolLM3 thử bằng llama.cpp và chạy cùng bộ chấm. G3 xác minh ba bản ghi từ hai danh mục qua API thật và lưu Markdown trong fixture ở cả ba cấu hình. G4/G5 và G6 vẫn chờ ca tự chủ thực sự trên desktop được cấp quyền. G8 giữ nguyên một BLOCKED và 149 NOT_RUN, gồm toàn bộ 60 ca acceptance. G9 `NOT ACHIEVED`. [Đo model](AUTONOMOUS_AGENT_BENCHMARK.md) · [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md) · [Runtime](RUNTIME_ACCEPTANCE.md)

G7 qua vòng đời MSI/NSIS và kiểm APK hai ABI trên `d0468ea`. Runtime Windows #58 chứng minh token của worker, còn thiếu kết quả harness Tauri. Lượt AOSP #27 dừng trước cài do ANR nền tảng trên Home. Android vật lý đang hoãn. [Hồ sơ G7](RUNTIME_ACCEPTANCE.md)

## G0–G9 · Tách diễn giải khỏi lập kế hoạch · 2027-01-02

G1 đo ba phương án trên cùng ba ca fixture, hai ca Win32 giữ nguyên. Nhánh tách diễn giải có một nháp đúng và bốn lượt từ chối đúng khi nguồn ngoài phạm vi trong 12 lượt. G3 áp dụng mục tiêu typed trên desktop và giới hạn khả thi theo ngân sách ở tra cứu. G4/G5 thiếu tác động Tauri tương tác và công việc xuyên ứng dụng thực. G6 giữ pilot quyền theo nhiệm vụ ở fixture, chờ kiểm tương tác và thu hồi. G0 vẫn chặn host Windows ở DriveGuard. Benchmark native giữ một BLOCKED và 149 NOT_RUN. Tất cả 60 acceptance là NOT_RUN. Mục tiêu cuối `NOT ACHIEVED`. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Native](D:/MilanTools/artifacts/critical-recovery/2a9a86c-native-acceptance/score.json)

G7 có bộ cài Windows thử và APK ký thử đã xác minh. Hai guest Android mở ứng dụng, đồng thời ghi ANR của System UI trước khi cài Milan. Cả hai thiếu bằng chứng đầy đủ cho Overview và Android vật lý vẫn hoãn. [Runtime](RUNTIME_ACCEPTANCE.md)

## G0–G9 · Khôi phục trí tuệ tự chủ · 2027-01-02

G1 có bốn model chạy thật dưới cùng oracle Windows. Cả bốn đạt 0/3 trên nhóm mục tiêu nhiều bước mới. G3 dùng chung planner trạng thái hữu hạn để ràng buộc bằng chứng desktop và phân tích tài liệu được chọn. G4/G5 vẫn thiếu Tauri desktop có tác động và biên nhận xuyên ứng dụng. G6 tiếp tục giữ pilot trong fixture. G0 chặn host vì dự trữ C. G8 ghi 0 ca chạy trong tập 150, gồm 1 BLOCKED và 149 NOT_RUN. Tập 60 acceptance có 60 NOT_RUN, mục tiêu 57/60 còn thiếu. G9 giữ `NOT ACHIEVED`. [Model](AUTONOMOUS_AGENT_BENCHMARK.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/b46e255-native-acceptance/score.json)

G7 có gói Windows và APK cùng SHA. MSI và NSIS qua vòng đời trên máy thử, APK qua kiểm tĩnh, emulator Intel mở được màn hình Tổng quan dưới hộp thoại ANR. Windows desktop thường, Android runtime đầy đủ và Android vật lý còn thiếu. [Bằng chứng G7](RUNTIME_ACCEPTANCE.md)

## G0–G9 · Tìm tệp có phạm vi và kiểm model

G0 xác minh DriveGuard tại host, ổ C vẫn dưới ngưỡng. G1/G3 có thử A/B prompt desktop và luồng Auto lọc tệp theo metadata trên hai nền tảng. G4/G5 còn phụ thuộc thử đầu cuối xuyên ứng dụng. G6 giữ pilot trong fixture Windows. G7 có bộ cài fixture và APK Android static. G8 không có ca acceptance thực thi. G9 giữ mục tiêu tổng thể `NOT ACHIEVED`. [Kiểm toán](GENERAL_COMPUTER_INTELLIGENCE.md) · [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md)


## G0–G9 · Lập kế hoạch lai và pilot trong fixture

G1/G3 tích hợp lập kế hoạch từ ràng buộc hai cửa sổ đã chọn, rồi dùng registry soạn nháp hiện hành. G6 có pilot chỉ biên dịch trong test Windows, chờ gate consent và thu hồi Tauri trên desktop thường. G2/G4 vẫn thiếu runtime tài khoản thường. `DOC-04` BLOCKED ở DriveGuard trên source `d461ca4`, 149 NOT_RUN và 60/60 acceptance NOT_RUN. [Kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) · [Blocker](AUTONOMOUS_AGENT_BLOCKERS.md) · [Điểm native](D:/MilanTools/artifacts/critical-recovery/d461ca4-native-acceptance/score.json)

## G0–G9 · Checkpoint 2026-12-31

`44aa47c` tách registry ghép tối đa hai nhãn UIA và chọn đích. Hai fixture quyết định mới đạt 2/2 với tham chiếu và 0/2 với mỗi Qwen. `DOC-04` BLOCKED ở preflight, 149 ca NOT_RUN, gồm 60 ca nghiệm thu. CI #286 và Windows #45 qua trên cùng SHA. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-44aa47c.json)

`403b94e` thêm thẻ Auto chuyển một dòng quan sát sang tài liệu Notepad mới và lưu bản đã xác minh qua picker TXT. `DOC-04` hiện `BLOCKED` ở preflight. Tập native còn 149 mục `NOT_RUN`, gồm toàn bộ 60 ca nghiệm thu. [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Điểm native](D:/MilanTools/artifacts/critical-recovery/403b94e-native-acceptance/score.json)

| Gate | Bằng chứng hiện có | Nghiệm thu còn mở |
| --- | --- | --- |
| G0 | Guard D qua kiểm thử trên Windows, chặn tác vụ nặng khi C thấp và dừng hai tiến trình con thử. | C chưa đạt dự trữ 5 GiB. Chưa xác định được mọi nguồn ghi và chưa có trace quy trách nhiệm theo tiến trình. |
| G1 | Hai Qwen chạy thật trên CPU Windows và được so với bộ chọn xác định ở hai ca fixture có đọc, ghi và phục hồi. [Benchmark model](AUTONOMOUS_AGENT_BENCHMARK.md) | Cần so sánh trên nhiệm vụ sản phẩm mới và nghiệm thu nhận dạng điều khiển từ hình ảnh. |
| G2 | Có kiểm định danh Notepad, fixture UIA và hậu kiểm Win32. Probe #30 cô lập việc loại Administrators SID khỏi token được cấp trên runner dẫn đến `0xC0000142`. | Thiếu biên nhận Scratchpad do chủ dự án trực tiếp xác nhận trên EXE mới. Cần desktop với tài khoản thường và dung lượng đạt guard. |
| G3 | Menu dựa trên nhãn UIA quan sát được. Sản phẩm nối nhãn đã đọc lại vào thẻ duyệt Scratchpad. Bản nháp tài liệu qua quyền lưu một lần và hậu kiểm. | Mở rộng tác vụ đầu cuối theo từng lớp quyền và xác nhận luồng Scratchpad trong EXE trên desktop tài khoản thường. |
| G4 | Fixture đa tiến trình có đọc UIA, đích mất, cấp quyền riêng cho phương án dự phòng và hậu kiểm Win32 cùng tệp. | Desktop tương tác thật, editor bên thứ ba, trình duyệt và tác vụ nhiều ứng dụng sản phẩm. |
| G5 | Tra cứu, chẩn đoán, xuất tài liệu và bảng tính có evidence riêng. | Hoàn tất công việc xuyên ứng dụng bằng cả quan sát và hành động. |
| G6 | Có ca thử Stop, từ chối, hết hạn, chống dùng lại quyền và lọc phạm vi. | Review độc lập và nghiệm thu hiệu ứng native theo từng quyền. |
| G7 | Emulator #21 cài APK ARM64 ở `20ee3ac` và quan sát được một phần Tổng quan trước lỗi ANR hệ thống. Windows #42 qua vòng đời MSI/NSIS fixture ở `403b94e`. | Runtime Tauri của EXE mới trên Windows host, báo cáo chẩn đoán Android trên guest ổn định và thiết bị vật lý. |
| G8 | Bộ rộng trước đó đạt 6/10. `DOC-04` bị chặn khi xác minh môi trường. 149/150 ca còn `NOT_RUN`, gồm 60/60 ca nghiệm thu. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) | T1–T15 đầu cuối, chạy 150 ca và đạt ít nhất 57/60 ở tập nghiệm thu độc lập. |
| G9 | CI #283 qua Windows và Android static ở `403b94e`. Windows #42 qua vòng đời MSI/NSIS. EXE, MSI, NSIS và APK ARM64 ký thử đã kiểm SHA-256 trên D. [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md) | Nghiệm thu sản phẩm cuối cùng. |

[Kết quả và biên nhận theo SHA](PROJECT_STATUS.md)

| Computer Intelligence A–T | Mức nghiệm thu hiện tại |
| --- | --- |
| A · Win32 | Tauri tạo thẻ mở File Explorer gắn snapshot. App Paths đối chiếu bản cài Win32 và có thể bổ sung phiên bản/chữ ký. Kiểm riêng trên Windows đọc chữ ký và phiên bản của Notepad thật. Pilot trên VM vẫn cần đúng hồ sơ đã cấp và nghiệm thu thao tác. Còn mở và sử dụng Win32 tổng quát. |
| B · Packaged app | Chủ dự án xác nhận mở Windows Settings ở `3afcacd`. Chưa kiểm sử dụng chức năng bên trong hoặc mở mọi gói. |
| C · Ứng dụng chưa có workflow | `24d901d` quan sát các nhóm control theo mục tiêu và cửa sổ do người dùng chọn. Thử từ Auto qua hai tiến trình WinForms tổng hợp với nhãn thay đổi theo lượt. Còn nghiệm thu tương tác và hoàn tất công việc trong ứng dụng thật. |
| D · UIA | Fixture chạy control lồng nhau, kiểm trùng selector, trường bảo mật, PID và Stop. `c6265e6` xác định ô nhập, ô chỉ đọc và nút Invoke theo role Win32, loại control thanh tiêu đề. Tìm trùng hoặc tìm chưa đủ giữ trạng thái dừng. |
| E · OCR và ảnh | Tauri Windows từng đọc PNG tiếng Anh và khoanh đúng dòng ở 390 và 1.366 px. UIA một phần đã có đường chuyển sang chọn PNG trong cùng Trợ lý. Fixture Tauri mới chưa chạy. Còn nghiệm thu tự nhận dạng cửa sổ sống và định vị control để thao tác. |
| F · Văn bản | EXE `a652d1b` mở Scratchpad trong tiến trình riêng, ghi và Invoke rồi đọc độc lập vùng nhập và kết quả qua Win32. Từ chối hoặc dùng lại preview đã từ chối không tạo cửa sổ. Còn trình soạn thảo ngoài Milan và tác vụ sửa tài liệu thật. |
| G · Control | Có button trong luồng Scratchpad, hộp thoại ghi tệp và checkbox trong fixture khác tiến trình. Fixture Win32 cũng tìm lựa chọn theo tên trong đúng list, kiểm SelectionItemPattern và đọc lại chỉ số từ Win32. Còn menu và select trong ứng dụng bên thứ ba. |
| H · Input | Kiểm điều hướng bàn phím trong Tauri và nhập liệu browser fixture. Fixture Win32 gửi một ký tự vào đúng Edit của tiến trình riêng rồi đọc lại qua UIA và Win32, không đổi foreground. Còn thiết bị nhập, cuộn và chuyển cửa sổ trong tác vụ tổng quát. |
| I · Browser | `c99b960` chạy nghiên cứu qua API Wikipedia và Crossref trong sản phẩm, xác minh ba bản ghi và xuất Markdown. Rust dùng Edge profile cách ly để nhập, gửi form, xác minh URL và đọc lại hai trang trong fixture. Phép thử mạng từ chối chuyển hướng tới URL ngoài danh sách trước khi server nhận request. Điều khiển trình duyệt thật từ sản phẩm còn mở. |
| J · Tài liệu | EXE `495f4e6` đọc đúng trang 2/2 của PDF tiếng Anh qua picker, từ chối trang ngoài tệp và trích dẫn đúng trang. Cùng EXE đọc CSV có trích dẫn dòng, đối chiếu hai RFC theo xác nhận và kiểm DOCX đã lưu qua picker. Trước đó đã có nghiệm thu Markdown và khôi phục sau restart. Còn đọc toàn tài liệu PDF và mở trong trình soạn thảo ngoài Milan. |
| K · Bảng tính | EXE `495f4e6` xuất XLSX từ Trợ lý qua picker. Trình kiểm độc lập đọc 372 dòng, đối chiếu 346 giá trị với kiểm kê thực, thứ tự giảm dần và tổng SUM. Còn Excel UI. |
| L · Tệp | Tauri chọn phạm vi fixture, phân loại 3 tệp và mở lại bản tóm tắt. Worktree `f9c165b` ghép tìm có bộ lọc với phân nhóm, xác minh và phục hồi hai tệp thật trong fixture. File Agent điều phối trong sản phẩm còn mở. |
| M · Hệ thống | Mở Settings đã nghiệm thu. Chưa có bằng chứng thay đổi cài đặt host và hậu kiểm trong lượt này. |
| N · Đa ứng dụng | `24d901d` có một nhiệm vụ Auto đi qua hai cửa sổ thử trong hai process, gom bằng chứng UIA và tạo Markdown qua hộp thoại lưu. Tệp được đọc lại. Còn nghiệm thu nhiệm vụ qua các ứng dụng sản phẩm bên thứ ba và input trong các ứng dụng đã cấp quyền. |
| O · Thay thế ứng dụng | EXE `a652d1b` kiểm đích dự phòng do người dùng nêu khi Calculator vắng trên host, hiện thẻ File Explorer cần xác nhận. Khi File Explorer là đích ưu tiên khả dụng, chỉ hiện thẻ đích ưu tiên. Cả hai thẻ đã được bỏ qua trong phép thử. Còn tự tìm ứng dụng thay thế và xác minh tác vụ trong ứng dụng đã mở. |
| P · Quan sát lại | Scratchpad tìm mới control kết quả sau Invoke. `24d901d` phát hiện trạng thái nút đổi trong app thử và hậu kiểm nhãn mới. `2efaa32` gỡ cửa sổ thử đã đóng khỏi scope, Qwen 1.5B chọn lại bước đọc và Rust hậu kiểm hai nhãn ở cửa sổ còn lại trong kết quả một phần. `b0fa1b0` xử lý mất đích ngay trước lần đọc đầu tiên. `f8b7d9d` dành thời gian hậu kiểm khi planner hết giờ và regression qua CI. Còn nghiệm thu runtime mới và trên ứng dụng thật. |
| Q · Phục hồi | Fixture Qwen đọc lại nguồn lưu trữ bị quá hạn. Tauri tiếp tục việc RFC sau restart. Giữ kiểm retry riêng cho hiệu ứng native. |
| R · Teach/Replay | EXE `495f4e6` lưu hai bước CPU/RAM đã có bằng chứng rồi lấy mẫu mới qua Tauri sau restart, kiểm loại ngoài danh mục và xóa quy trình. Còn ghi nhận và chạy lại thao tác trong ứng dụng ngoài Milan. |
| S · Lịch | EXE `495f4e6` bật lịch RAM một phút, đọc sau khi khởi động lại Tauri và giữ hiệu lực thu hồi qua lần mở tiếp theo. Đã quan sát ở 390 và 1.366 px. Scope chỉ đọc khi cửa sổ hiển thị. Còn lịch nền khi đóng app và công việc nhiều bước. |
| T · Stop và quyền | Fixture UIA kiểm Stop. Tauri kiểm từ chối và dùng lại grant, OCR giữ văn bản chèn ở dạng trích dẫn, Stop và làm mới dữ liệu trong picker XLSX chặn ghi tệp. `c99b960` dừng một lượt nghiên cứu và ghi phase `interrupted`. `0a69494` giữ grant khi nhận xác nhận từ nền và chỉ dùng trong thời hạn gốc. Lượt host dùng cử chỉ thật hết hạn ở composer chờ gửi. |

Tập 10 câu từng giữ riêng đạt 2/10 khi tắt hoặc bật Qwen 1.5B trên `97e544f`. Chạy lại trên debug `a8746e7` khi tắt model đạt 5/10. Tập mới hẹp gồm bốn mục tiêu chẩn đoán và bốn giới hạn đạt 8/8 trên cùng debug, so với 6/8 ở `88e94b3`. `18d8e22` đã nghiệm thu thứ tự đọc rồi xin quyền qua Tauri, còn kết quả ngoài ứng dụng cần lần cấp quyền riêng. [Hồ sơ phép thử](RUNTIME_ACCEPTANCE.md)

Computer Agent `3afcacd` nhận File Explorer trong Auto, đối chiếu executable với desktop shell và tạo thẻ quyền một lần trong Tauri. Hậu kiểm yêu cầu cửa sổ file đúng foreground và đúng image. Lượt kích hoạt Explorer trên host, điều hướng thư mục, ứng dụng Win32 tổng quát, trình duyệt và chuỗi đa ứng dụng còn mở. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Computer Agent sửa đường đi Auto cho lệnh mở Windows Settings bằng VI/EN. Preview hạn 120 giây, xác nhận một lần, kiểm đích trước dispatch và phân biệt yêu cầu đã gửi với cửa sổ đã xác minh. Đã kiểm Tauri đến bước cấp hoặc từ chối quyền trên Windows 26200. Nghiệm thu hiệu ứng host, app Win32 tổng quát, trình duyệt và đa ứng dụng còn mở. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

V17–V19 có Windows runtime cho OCR PNG tiếng Anh và trích dẫn dòng, đối chiếu định danh đăng ký gói, và tiếp tục một việc RFC đã lưu qua restart. Tập retrieval V18 cải thiện hồi quy nhưng giảm 1 đáp án ở 64 ca holdout mới, giữ 54 câu đúng đoạn. Android còn gate thiết bị, điều khiển app ngoài Milan còn gate host/VM, và task engine đa ứng dụng, lịch, OCR VI, voice, training và cleanup production còn mở. [Ma trận theo trụ cột](MILAN_COGNITIVE_ENGINE.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

V16.1 nối Auto Storage từ dữ liệu thiết bị và ứng dụng tới picker Windows, quét thư mục, phân nhóm, danh sách tệp lớn và kết quả cleanup policy. Fixture chạy xuyên qua Tauri đã lưu 3 tệp / 7.168 byte logic dưới dạng số liệu tổng hợp và đọc lại kết quả sau restart. Quy tắc loại 3/3 mục đã xét. Phần xếp hạng trích đoạn ở đúng mẫu 64 bài SQuAD mới đạt 52/64 so với 48/64 của V16. Còn mở nghiệm thu APK trên Android thật, vòng đời installer, workflow bền vững, OCR, các hiệu ứng Windows cần chủ xác nhận và cleanup production. [Ma trận theo trụ cột](MILAN_COGNITIVE_ENGINE.md#v161--đánh-giá-lưu-trữ-có-phạm-vi) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

V16 đã có Windows runtime cho đối chiếu hai RFC, báo cáo Markdown read-back, chọn tệp local và mở lại bản ghim qua restart. Auto Storage dừng ở picker khi chưa có scope. AI Lab có đối chứng ngoài dự án. General Web Search còn ở fixture/thiếu credential. Windows host effects, Android vật lý, OCR, P4 cleanup và durable execution chưa đạt gate. [Ma trận theo trụ cột](MILAN_COGNITIVE_ENGINE.md) · [Nghiệm thu V16](RUNTIME_ACCEPTANCE.md)

| Nhóm nghiệm thu của chỉ thị V16–V20+ | Trạng thái phiên này |
| --- | --- |
| A/B/C | A giữ Chat VI/EN và archive V15.1; chưa chạy đối chứng model mới. B kiểm 12 ca calculator trong Tauri. C kiểm lại 9 ca workflow đọc V15 và giữ cách báo giới hạn của mẫu đo. |
| D/E/F | D có đọc dung lượng ứng dụng và bàn giao chọn scope cho tệp lớn; fixture quét metadata qua. E có báo cáo chẩn đoán và preview read-only theo P3 trước đây. F chưa nghiệm thu bộ thực thi cleanup production. |
| G/H/I/J | G đọc RFC thật; General Web Search đã có adapter, còn thiếu configured runtime. H lưu báo cáo Markdown kiểm read-back. I tra cứu TXT/Markdown. J mở báo cáo đã ghim qua hai tiến trình, chưa có memory dự án hoặc tác vụ tổng quát. |
| K/L/M/N/O | K/L hỗ trợ điều khiển trong scratchpad fixture; mở và thao tác bên ngoài chưa nghiệm thu. M cần xác nhận trực tiếp theo ADR. N đạt các lượt nhiều nguồn chỉ đọc. O chưa có OCR, ảnh hoặc visual grounding. |
| P/Q/R/S | P kiểm timer trong phiên với xác nhận và hậu kiểm bắt đầu/hủy; chưa có lịch bền vững. Q chưa có Teach/Replay. R giữ nguồn hợp lệ khi RFC thứ hai lỗi; chưa replan với nguồn web thay thế. S ngăn replay và ngăn quét thiếu scope, giữ cancel sẵn có. |
| T/U/V/W/X | T chỉ Android static/SAF. U chưa nghiệm thu Voice. V giữ resource guard và model pins hiện hành. W kiểm URL, scope, replay và kiểm file đầu ra trong fixture. X có corpus 126 ca và đối chứng SQuAD 48 ca; chưa training dry-run hoặc promotion. |

V15.1 bổ sung planner Auto chỉ đọc, một lượt khôi phục bằng chứng, dung lượng từng volume và calculator trong Chat. Xem bằng chứng Windows và các gate độc lập tại [Nghiệm thu V15.1](RUNTIME_ACCEPTANCE.md#v151--kế-hoạch-động-phục-hồi-và-chat-calculator--2026-12-18).

Checkpoint V15.0 nối phân tích nhiều nguồn, evidence/verification, tra cứu công khai theo provider và tiếp tục hội thoại. Tiến độ theo bằng chứng và gate của tám trụ cột nằm ở [Ma trận V15](MILAN_COGNITIVE_ENGINE.md#ma-trận-tám-trụ-cột).

V14.1 bổ sung validation máy tính trong Auto, thẻ xác nhận timer, một sở thích app-local và kiểm tra yêu cầu VI có dấu. [Ma trận tám trụ cột V14.1](V141_INTELLIGENCE_CHECKPOINT.md)

Checkpoint AI V14 có ma trận tám trụ cột theo bằng chứng thực tế ở [Roadmap AI First](MILAN_AI_MASTER_ROADMAP.md). Tự động, bản sao hội thoại và tra cứu bách khoa có triển khai; Windows runtime của đúng SHA được ghi riêng ở [Nghiệm thu](RUNTIME_ACCEPTANCE.md). Các mục production mutation, Android thực, training và mức hoàn tất tổng thể vẫn dùng gate riêng.

Ngày rà soát 2026-12-14. Các gate nghiệm thu thủ công được ghi riêng trong từng hàng.

| Phase / track | Implementation evidence | Automated evidence | Runtime / owner gate | Status |
|---|---|---|---|---|
| P0 app shell and launcher | Tauri/React/Rust shell; `npm run milan` resolves the D-drive environment in a fresh session | Frontend/Rust checks and launcher regression script pass | Windows visual/release lifecycle acceptance remains separate | Implementation complete; acceptance partial |
| P1 dashboard, settings, VI/EN, metrics | Real read-only device/resource/battery/network/application/process reports; unavailable states | Frontend and Rust tests pass; Windows startup smoke pass | Visual, accessibility and device review remain open | Implementation complete; acceptance partial |
| P2 read-only storage analyzer | Scope từ native picker Windows hoặc SAF. Quét metadata có progress, hủy và giới hạn. Snapshot cũ vẫn đọc được. | DTO picker từ chối path do UI gửi. Confinement, hủy và so sánh scope qua regression. | Nghiệm thu SAF trên thiết bị và review thủ công còn mở. | Triển khai xong phần chỉ đọc, nghiệm thu một phần. |
| P3 policy and preview | Catalog production mặc định từ chối. Preview và approval thử được với provenance fixture. | Test path escape, stale, duplicate, replay và positive path với rule chỉ có trong test. | Cần rule provenance production và nghiệm thu độc lập. | Nền chỉ đọc, gate mở. |
| P4 recoverable cleanup/restore | Rename và restore bằng handle nguồn đã kiểm tra trong fixture Windows. | No-overwrite, reparse, hard link, stale identity, journal lỗi, crash, journal trước rename và thiếu cả hai slot. | Gate P3, VM, review độc lập, cross-volume, ACL/disk-full/mất điện và phê duyệt Phase 4. | Chuẩn bị, thực thi production bị khóa. |
| P5 assistant and duplicate reporting | Trợ lý VI/EN typed có tham chiếu kết quả tiến trình theo phiên. Windows xác minh trùng theo byte với hộp thoại quyền đọc riêng, ngân sách và hủy. | EXE Windows đã chạy nhiều bước, hỏi tiếp theo hạng và xóa context; xác minh trùng có ca đồng ý và bỏ qua trên fixture. | Cần thư mục do chủ dự án chỉ định và adapter đọc nội dung Android có nghiệm thu. | Triển khai một phần. |
| P6 application/process management and Android feasibility | App/process metadata. Adapter Calculator/Chrome và Settings theo danh sách đích nền tảng. | Windows preview native, test từ chối dispatch, Android static build. | Phê duyệt từng đích, định danh nhà phát hành, kết quả activation, SAF/TalkBack. Process control còn gate riêng. | Triển khai một phần. |
| P7 local AI, automation and other OS | Draft tự động hóa và quyền chỉ trong phiên. Agent Rust có schema và phạm vi tool. Windows dùng Qwen2.5 tùy chọn và runtime CPU có giám sát trên D. | EXE đọc dữ liệu thực bằng công cụ do Qwen chọn, hủy, thoát idle và đối chiếu hội thoại theo PID/start time. V9 đạt 8/20 held-out so với V8 2/20 cùng corpus. | Độ chính xác và hỏi lại chưa qua gate mặc định. Android on-device, pin và lịch nền còn gate riêng. | Tích hợp Windows thử nghiệm đã xác minh, gate chất lượng mở. |
| Android Foundation A0-A6 | Tauri Android project, shared contracts, read-only adapters, mobile UI and candidate APK artifacts | Android static checks/build and APK signature/zipalign verification where recorded | Real device/emulator runtime acceptance is not run | Implementation partial; gate open |

## Cross-cutting evidence

- V10 source `ab51318` có hai model trên D, native EXE chạy bước phụ thuộc dựa trên số đo và kiểm tra lại ứng dụng, tiến trình theo thứ tự. Held-out cố định đạt 29/31 ca được hỗ trợ sau các lần sửa. Nghiệm thu ứng dụng native, vòng đời installer và Android thật còn cần môi trường đã được phê duyệt. [Hồ sơ V10](V10_ADAPTIVE_LOCAL_AI.md)

- V9.5 source `0503283` thiết kế lại 10 màn hình Atlas Core và sửa lỗi Windows do handle thư mục chặn thay thế lịch sử. EXE chạy model thật, xác nhận, retry lưu, xác minh trùng trên fixture, bàn phím và viewport hẹp. Android runtime và vòng đời installer chờ thiết bị/VM. [Hồ sơ V9.5](V95_ATLAS_CORE.md)

- V9 source `c375fa9` có CI #163 PASS, bộ EXE/MSI/NSIS và APK ARM64 test-signed trên D. EXE chạy model thật, công cụ thật và kiểm consent đọc byte trên fixture. Android device, installer lifecycle và Calculator activation chờ thiết bị hoặc VM được chỉ định. [Hồ sơ V9](V9_LOCAL_AI.md)

- V8 source `0274d76` có planner chỉ đọc và context ngắn hạn. CI #160 đạt Windows và build APK ARM64. [Hồ sơ V8](V8_AGENT_ACCEPTANCE.md)

- V7 source `6955837` có Windows duplicate verification theo scope và báo cáo có xác nhận phiên khi mở app. Hồ sơ ghi các phê duyệt riêng, evidence từ EXE, artifact và CI theo SHA. [Hồ sơ nghiệm thu V7](V7_ACCEPTANCE.md)

- V6 source `45f5886`: scope Windows do native picker cấp, preview OS typed, handle rename và journal fixture, nhóm trùng byte có giới hạn, draft automation, tập đánh giá 50 câu và bản địa hóa nhãn Lưu trữ. Xem [hồ sơ nghiệm thu V6](ASSISTANT_V6_ACCEPTANCE.md).

- V5 source `21b171b`: xác nhận theme/ngôn ngữ/polling, chạy thử và revoke quy tắc trong phiên, Hoạt động, preview có provenance test, rename/restore và duplicate verification trong fixture. Xem [ma trận hành động](ACTION_CAPABILITY_MATRIX.md) và [hồ sơ nghiệm thu V5](ASSISTANT_V5_ACCEPTANCE.md).

- V4 source `6fbc4b1` tích hợp Trợ lý với collector thật và siết nguồn gốc preview Phase 3. Windows release đã chạy được chẩn đoán và hủy quét fixture. Local Windows/Android artifacts đã xác minh. CI `49107534989` PASS trên Windows và Android static. Xem [ma trận hành động](ACTION_CAPABILITY_MATRIX.md) và [nghiên cứu cùng checklist native](ASSISTANT_V4_RESEARCH.md).

- Q100 source `cb51302` on `feat/android-foundation` includes the lifecycle and performance verification from that checkpoint.
- Q100 exact-source CI: GitHub Actions run `49103164431` (`#147`) for `cb51302f26eb58f7d7a5761ff1de7892ef473bed` completed successfully across Windows and Android static jobs. Local artifacts are recorded in `PROJECT_STATUS.md`; Android device and installer lifecycle gates remain open.
- Q99 exact-source CI: GitHub Actions run `49100452313` (`#145`) for `ef11d9a03113d1b0d50b9db41c0d3a39de386385` completed successfully across Windows and Android static jobs. This is static/CI evidence; Android device, installer, accessibility and production-signing gates remain open.
- Q97 current verification supersedes the older frontend count below: frontend lint, 51 tests across 14 files, production build and `git diff --check` pass. Actual Tauri captures show live Overview data and the desktop routes for Resources, Storage, Applications, Battery, Optimization and Settings; full visual/accessibility/device acceptance remains open.
- Q98 artifact checkpoint: source `24d9f2a` built Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-signed APKs under `D:\MilanTools\artifacts\working-tree-24d9f2a\`; hashes are recorded in `PROJECT_STATUS.md`. APK v2/v3 signature and zipalign checks pass; production EXE smoke launch is responsive. No installation, device launch, production signing or release publication.
- Q96 current verification supersedes the older count below: frontend lint, 48 tests across 13 files, production build and `git diff --check` pass; Rust fmt/clippy/tests and Windows confinement pass. Runtime trace completed the native snapshot in 583 ms; visual/accessibility acceptance remains open.
- Fresh Windows startup smoke after the latest UI checkpoint: Vite and the real Rust/Tauri executable started; Ctrl-C left no Milan process or port 1420.
- Local latest frontend verification: lint, 45 tests across 12 files, production build and `git diff --check` pass, including Q77–Q86 lifecycle, evidence UX and metadata-candidate refinements. Native Rust verification at Q79/Q80/Q82/Q83/Q86: fmt, check, clippy with `-D warnings`, full 50-library test suite and Windows confinement pass; `npm audit` reports 0 vulnerabilities. Android battery runtime remains unverified.
- GitHub Actions run `49092915179` for source `44d4745` completed successfully across Windows checks and Android static checks, including the bounded retry path for the ARM64 APK build. Earlier runs `49091550732` and `49092256016` had failed only at that APK step. Runtime, visual and device acceptance remain separate.
- CI evidence: run `49082784808` failed only at Android ARM64 APK build (exit code 1) after Windows checks and Android Rust check passed. The identical local D-drive command produced an unsigned ARM64 APK successfully. Follow-up run `49083389708` for source `2edf459` completed successfully in 6m8s, so no reproducible source or workflow defect is established.
- CI maintenance checkpoint `3cff092` upgrades the workflow actions to Node24-based `checkout@v5`, `setup-node@v5`, `setup-java@v5` and `setup-android@v4`, addressing the deprecation warnings without changing job permissions, tool versions or build commands.
- Launcher regression suite `scripts/Test-MilanLauncher.ps1` PASS: fresh discovery, explicit valid root, config path with spaces, missing config fail-closed, invalid root fail-closed and repeated resolution.
- Windows confinement fixture suite `scripts/Test-WindowsConfinement.ps1` PASS without elevation: isolated junction test `1 passed`; follow-up suite `7 passed, 1 ignored` because the junction test is intentionally environment-gated when its fixture variable is absent. The ignored test is therefore executable through the supplied safe harness, not an uninvestigated failure.
- Q91/Q92 exact-source artifacts for `d657bb1` are outside Git under `D:\MilanTools\artifacts\working-tree-d657bb1\`; Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-signed APKs build and verify as recorded in `PROJECT_STATUS.md`. Install, upgrade, uninstall, APK deployment, production signing and release publication are not performed.
- Local performance observation on 2026-12-13: `npm run build` completed in 6.984 seconds in the current Windows/D-drive environment; largest emitted JS asset was 300,066 bytes and CSS asset 21,539 bytes. This is a single local observation, not a benchmark or release SLA.

## Explicit open gates

1. Keep CI verification current after future source changes; investigate any failed job from its logs before expanding affected functionality.
2. Perform owner-controlled Windows visual/accessibility acceptance.
3. Perform authorized Android emulator/device runtime and SAF/permission acceptance.
4. Keep Phase 4 mutation disabled until Phase 3 acceptance and the independent safety review are complete.
5. Xin chủ dự án chọn thư mục thử và đồng ý đọc riêng để nghiệm thu Windows trên dữ liệu thực. Cần adapter SAF riêng trước khi xác minh nội dung Android.

## Checkpoint V11 · Universal Device Agent

- P1/P5 bổ sung phép đọc âm lượng và foreground của chính Milan qua IPC. Windows EXE đã chạy, Android audio bridge cần native acceptance.
- P7 bổ sung timer app-owned theo phiên với start, expiry và cancel có xác nhận. Cặp đọc theo điều kiện dùng dữ liệu thật của nguồn. Task nhiều hiệu ứng OS, lịch nền và quyền theo phiên đa ứng dụng còn gate.
- P6 native app dispatch, UI tree/cross-app control và Android Mobile Use vẫn cần nghiệm thu theo đích. P3/P4 giữ gate cleanup/restore. Android static và APK thiếu proof thiết bị.
- Windows có profile tùy chọn cho direct EXE và shortcut, cho WebView và snapshot. Cài, nâng cấp, gỡ và đánh giá accessibility toàn ứng dụng còn mở.

[Ma trận theo capability](UNIVERSAL_CAPABILITY_MATRIX.md) · [Bằng chứng theo SHA](PROJECT_STATUS.md)

## V11 continuation · Nghiệm thu thao tác nhiều bước

- Windows EXE mở cửa sổ ghi chú ở tiến trình riêng, nhập nội dung đã duyệt, đọc lại, gọi nút xác nhận và kiểm tra kết quả. Phép thử fixture qua thao tác từ giao diện, đọc lại Win32 độc lập, sai foreground, Stop, từ chối và replay.
- Control và ứng dụng bên thứ ba vẫn cần scope và VM đã chỉ định. Android ARM64 build và SAF JVM đã chạy. Nghiệm thu thiết bị Android còn mở. [Bằng chứng theo SHA](PROJECT_STATUS.md) · [Quyết định phạm vi host](V11_HOST_ACCEPTANCE_ADR.md)

## V11 Advanced · Năng lực và gate nghiệm thu

| Hạng mục | Triển khai | Gate còn mở |
|---|---|---|
| Điều khiển native theo task | Scratchpad có UI Automation và hậu kiểm. Notepad có profile System32 và yêu cầu editor trống. Thử âm lượng có hậu kiểm và khôi phục có điều kiện. | Chủ dự án xác nhận trực tiếp từng pilot trên host. Resolver app phổ quát, điều khiển cửa sổ và menu cần thử riêng. |
| Qwen chọn thao tác | Hai model CPU cũ dùng menu verb typed trên trạng thái UIA. Receipt ghi model, verb và hậu điều kiện. Rust giữ quyền và nội dung. | Cần nghiệm thu trên ứng dụng thật và mở corpus độc lập khi có thêm target. |
| Thời gian và tự động hóa | Timer theo phiên có start, cancel, elapsed và Stop task đang chạy. | Scheduler nền, reminder/alarm, tạm dừng và grant liên ứng dụng còn mở. |
| Android và Visual Use | AudioManager đọc mức tối thiểu theo API và trạng thái cố định. Kotlin SAF, JNI và APK có kiểm tra static. | Android runtime và installer lifecycle cần thiết bị hoặc VM. Capture, OCR và action theo tọa độ đang ở bước khả thi. |

[Kết quả theo SHA](PROJECT_STATUS.md) · [Ma trận năng lực](UNIVERSAL_CAPABILITY_MATRIX.md)

## V12 · Checkpoint Lưu trữ và form

| Hạng mục | Evidence triển khai và chạy thật | Gate |
|---|---|---|
| Tìm tệp | Tìm toàn scope theo metadata, bản Windows xác minh bằng picker và PDF ngoài mẫu top. | SAF JVM/build đạt. Cần thử provider và quyền trên Android thật. |
| Atlas Core | 10 view desktop/mobile, hai theme. Checkbox/select dùng style chung, form tìm có label và Tab. Trên màn hình hẹp bảng Ứng dụng ưu tiên tên và dung lượng, phần chi tiết giữ phiên bản. | TalkBack/Narrator và date picker theo locale cần kiểm thêm. |
| Application Center | Hiển thị số mục có dung lượng. Windows đánh dấu EstimatedSize. Trợ lý VI/EN xếp hạng ba ứng dụng từ cùng báo cáo. Android giữ trạng thái thiếu dữ liệu. | Đo dung lượng, resolver xác minh, activation và uninstall có gate riêng. |
| AI và execution | Typed state UIA nói rõ bước Apply còn thiếu, giữ Stop và hậu kiểm. | Chất lượng lựa chọn và completion trên app thật phải đo riêng. |

[Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Backlog](MASTER_ROADMAP.md)

## V13 · AI Foundation và Conversational Intelligence

| Hạng mục | Triển khai | Gate còn mở |
|---|---|---|
| Resource guard | RAM/commit quan sát được, ngưỡng cũ và fallback Auto có giới hạn | Đo context/KV thích ứng và peak RAM trên cấu hình khác |
| Local Chat | Mode Chat, stream, context phiên, Stop và gửi lại từ nội dung đã sửa | Chấm chất lượng VI/EN độc lập, render Markdown và lịch sử có opt-in |
| Web, Research và Knowledge | Hợp đồng nguồn, consent, truy hồi và quyền ghi đã được mô tả | Chọn provider, adapter, phạm vi nội dung, tests đối kháng và runtime |
| Android và Computer Use | IPC Chat dùng chung, Android giữ route Thiết bị. Windows giữ giới hạn fixture/pilot được duyệt. | Model Android, thiết bị thật, foreground fixture, VM bộ cài và xác nhận host |
