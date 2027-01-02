# Milan Autonomous Engineering Ledger

## Bàn giao theo ca thực tế · 2027-01-02

Bộ thử Windows chuyển sang broker gọi tạo tiến trình native, xác minh token của EXE trước khi chạy. Lượt #63 đối chứng stdout, stderr, mã thoát giữa CreateProcessW, Start-Process và pipe .NET. Mã sản phẩm thêm ghép khóa toàn phần giữa các XLSX đã chọn, cùng xem trước và tạo tệp mới. Mốc nghiệm thu, điều kiện và bằng chứng được theo dõi ở một backlog. [Trạng thái](PROJECT_STATUS.md) · [Backlog](COMPLETION_MATRIX.md) · [Biên nhận #63](D:/MilanTools/artifacts/critical-recovery/ce6a748-transport/hosted/evidence/nested-transport.json)

## Điều kiện hoàn thành theo danh mục và chẩn đoán native · 2027-01-02

`68c1cad` thêm bộ chọn theo tiêu chí tác vụ và đối chứng SmolLM3. Lượt #20 xác minh hai danh mục qua API thật bằng ba bộ chọn trên cùng chủ đề và đọc lại được báo cáo. CI #300 và Windows #53 qua. Vòng Android chuyển sang AOSP x86_64 để loại Google APIs và tầng dịch ARM khỏi phép thử Overview. Probe #54 xác định tổ hợp console, cờ `CREATE_NO_WINDOW` và token gây lỗi khởi động. `69eeabb` sửa riêng bộ chạy hosted. DOC-04 và bộ 60 ca acceptance vẫn chờ môi trường tương tác hợp lệ. [Trạng thái](PROJECT_STATUS.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Biên nhận blocker](AUTONOMOUS_AGENT_BLOCKERS.md)

Checkpoint `d0468ea` qua CI #301, vòng đời Windows #57 và kiểm hai ABI Android. #56 và #58 đã xác minh Windows worker quyền thường. Harness sản phẩm vẫn thiếu biên nhận. Android #27 ghi ANR hệ thống trước khi cài. Đã lưu các binary, launcher, lock audit, nguồn model và bằng chứng trên D. Sổ bàn giao có 40 câu thử theo phạm vi. [Checkpoint](D:/MilanTools/artifacts/critical-recovery/checkpoint-d0468ea.json) · [Câu thử](AUTONOMOUS_AGENT_BENCHMARK.md#40-câu-kiểm-chứng-thực-tế)

## Giải nghĩa tách riêng và kiểm tra nguồn mạng thật · 2027-01-02

`ef3fc0b` dùng goal typed cho ghép nguồn và planner giới hạn các bước khả thi của tra cứu. Lượt #16 dùng cùng oracle để đo lỗi đủ dữ liệu và sai định vị riêng. `2a9a86c` qua CI #298, Windows #51 và Android static. `1502577` dùng API công khai thật qua luồng nghiên cứu để đối chiếu ba revision Wikipedia và đọc lại báo cáo mới. Windows native còn chặn bởi DriveGuard. [Trạng thái](PROJECT_STATUS.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Biên nhận nghiên cứu](D:/MilanTools/artifacts/critical-recovery/1502577-live-public-research.json)

`44845bc` làm rõ chiều của quan hệ trước và sau trong goal Windows. Mỗi ràng buộc thứ tự có thể được kiểm trước khi mở menu cho model. Bản phát hành thử nghiệm theo SHA mới được dựng lại trên runner. [Thứ tự nguồn](GENERAL_COMPUTER_INTELLIGENCE.md) · [CI #299](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53197200317)

## Khôi phục bộ lập kế hoạch và đo thêm model · 2027-01-02

`efb9763` ghim và chạy thêm Qwen3-1.7B Q8_0 cùng Qwen3.5-2B Q4_K_M trên Windows hosted, cùng hai model đang có. `b46e255` nối lập kế hoạch hữu hạn vào ghép nguồn UIA và luồng tài liệu báo cáo Word. Hồi quy xác minh DOCX chứa đoạn trích hợp lệ và thông báo nguồn CSV lỗi. CI #296 qua Windows và Android static. Kết quả mới chưa có biên nhận sản phẩm Windows tương tác vì DriveGuard chặn ở dự trữ C. Tập 60 acceptance vẫn chưa chạy. [Trạng thái](PROJECT_STATUS.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/b46e255-native-acceptance/score.json)

## Auto tìm tệp và thí nghiệm prompt desktop · 2026-12-31

Nối mục tiêu VI/EN thành bộ lọc scanner chung Windows/Android, chọn thư mục qua OS picker và hiển thị phạm vi trước khi chạy. Lượt A/B xác định prompt gọn giảm token nhưng giảm chất lượng, nên giữ thử nghiệm trong test. Xác minh catalog Notepad tại thời điểm timestamp, thêm ca hard link cho pilot và kiểm lại VSIX bằng Restart Manager. Bộ cài Windows #49 và APK ký thử đã kiểm hash trên D. `DOC-04` chưa chạy vì DriveGuard. [Trạng thái](PROJECT_STATUS.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)


## Lập kế hoạch lai và giới hạn tác động · 2026-12-31

`d461ca4` giữ menu soạn nháp theo đích người dùng nêu, yêu cầu làm rõ khi thiếu nguồn và đọc lại UIA trước khi cấp thẻ. Lượt model #10 cùng SHA xác nhận 5/5 hybrid, 2/5 Qwen 1.5B và 0/5 Qwen 4B trên bộ quyết định. Pilot quyền theo nhiệm vụ qua test Windows CI #289, cờ sản phẩm chưa mở. `DOC-04` vẫn dừng ở DriveGuard trước khi khởi chạy. Native giữ một BLOCKED và 149 NOT_RUN, toàn bộ 60 ca nghiệm thu chưa chạy. Cả ba VSIX vẫn khóa theo Restart Manager và phép mở độc quyền. [Trạng thái dự án](PROJECT_STATUS.md) · [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Matrix](COMPLETION_MATRIX.md)

Windows #47 qua vòng đời hai bộ cài trong runner fixture. Android static cùng SHA qua ký thử và căn 16 KiB. Gói và biên nhận kiểm hash đã lưu trên D. [Checkpoint cuối](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-d461ca4.json)

## Phục hồi dung lượng và chẩn đoán Android runtime — 2026-12-28

7.622 tệp cache có nguồn đã được chuyển sang D và đọc lại SHA-256, tổng `503.093.931` byte. Ổ C còn dưới ngưỡng phát triển. Guard đã chặn BrowserFixture và thử dừng hai tiến trình con trong job riêng. G2 vẫn thiếu biên nhận trực tiếp của chủ dự án. Windows #27 qua vòng đời MSI/NSIS trong fixture, rồi worker runtime dừng trước Milan với `0xC0000142`. Android #17 bắt được lỗi JNI do dùng Application thay Activity. #19 với bridge mới đã hiện Overview và RAM 42,1% phía sau hộp thoại ANR hệ thống. Lượt này phát hiện thêm việc sandbox chặn CPU và I/O cùng thẻ dung lượng chọn mount `/vendor`. Đã sửa collector và tiêu chí kiểm từng chỉ số để chuẩn bị nghiệm thu lại. [Checkpoint và bằng chứng](PROJECT_STATUS.md) · [Ma trận](COMPLETION_MATRIX.md)

Lượt tiếp theo chuyển thêm 372 mục shader cache, đưa tổng lên 7.994 tệp và `510.873.097` byte đã đối chiếu. `4345ea3` qua CI #266, Windows #28 qua bộ cài fixture và ghi cùng lỗi worker trước launch. Emulator #20 xác nhận cài và mở APK cùng SHA. Ảnh cuối hiện Bộ nhớ trong và đồ thị RAM phía sau hộp thoại ANR, còn thiếu xác minh báo cáo. C vẫn dưới ngưỡng G2 và ba VSIX đang khóa. [CI #266](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301052719) · [Windows #28](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301118517) · [Emulator #20](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52301052923)

## Drive Guard và quan sát đích thay đổi — 2026-12-28

`2efaa32` và CI #255 qua Windows và Android static. Guard đã phát hiện một lượt npm làm mất cờ debug, sinh cache WiX/NSIS trên C, rồi dừng chuỗi với mã 73. Đã chuyển cache có hash sang D, đặt cache Tauri trong target, build debug và đóng gói lại MSI/NSIS debug qua CLI trực tiếp. Qwen 1.5B đã đọc và hậu kiểm cửa sổ còn lại khi cửa sổ thử thứ hai biến mất. Android host đã build và ký thử APK ARM64. G2 còn chờ biên nhận thao tác trực tiếp từ lối tắt nghiệm thu. 15 cache cũ vẫn cần xác minh khóa khi ứng dụng đã thoát. [Checkpoint](PROJECT_STATUS.md) · [CI #255](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52209445224)

## Khôi phục ổ C và chuyển runtime Milan sang D — 2026-12-27

`14155ab` được đẩy lên feature branch. Debug EXE cùng SHA chạy Tauri trên host và qua probe nhận diện ứng dụng. Chế độ D được bật cục bộ. Nhánh lưu biên nhận dọn 1.071 tệp cache và đo C còn 2.193.313.792 byte. 15 tệp không chuyển được giữ lại. Cổng G2 vẫn cần xác nhận trực tiếp trong một lượt Scratchpad có dữ liệu tổng hợp. [Trạng thái và tiếp tục nghiệm thu](PROJECT_STATUS.md) · [CI #253](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52122660994)

## Checkpoint tích hợp foreground và UIA — 2026-12-27

Baseline `db585f7`, code đã push `c6265e67598a3fa35b3e79b0c62f04540129350d`. Cổng đang kiểm G0 và G2. Working tree chứa cập nhật biên nhận. Fixture Windows đã xác minh control theo role và đọc lại độc lập. Tauri trên host đã mở composer đúng scope. Bước nghiệm thu tiếp theo dùng cửa sổ thử cùng desktop, gửi `Write a scratchpad note: Milan G2 synthetic desk test`, duyệt một lần rồi đối chiếu hai ô bằng UIA và Win32. Giữ riêng kết quả yêu cầu từ nền và kết quả thực thi sau cử chỉ người dùng. [Checkpoint G0–G9](PROJECT_STATUS.md) · [CI #252](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52091748072)

## Nghiệm thu ứng dụng ngoài Milan trên VM — 2026-12-23

Editor #14 build EXE rồi dừng tại WebView2. Editor #16 xác minh được chữ ký Notepad nhưng digest của Windows 26100 khác hồ sơ. VM dừng trước hiệu ứng. A–T và chỉ tiêu tổng thể còn mở. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Sửa giới hạn duyệt UIA của Scratchpad — 2026-12-23

Probe release `f792aeb` phát hiện Scratchpad mở được nhưng dừng trước khi ghi vì giới hạn tìm control. `a652d1b` sửa ngân sách trên cửa sổ riêng đã được ghim. Tauri debug và release xác nhận thao tác, so hai vùng văn bản qua Win32 và từ chối lặp preview đã bỏ qua. CI #239 và MSI/NSIS #12 đã qua cùng source. 84 hash đóng gói và biên nhận nằm dưới `D:/MilanTools/artifacts/milan-semantic/a652d1b`. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Windows runtime và lựa chọn đích dự phòng — 2026-12-23

`f792aeb` hoàn thành 17 lượt Tauri trên Windows và ghi 80 hash. Đọc app vắng, đề xuất một đích thay thế, dừng tại thẻ quyền, fixture UIA chọn mục và ca tệp phục hồi đều có biên nhận. Luồng Edge sang Milan qua harness đã đối chiếu hai nguồn. Bộ rộng 6/10, bộ chẩn đoán hẹp 8/8 và bộ loại trừ 6/6. CI #237 và vòng đời Windows #11 qua đúng source. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Hai guest Android đã khởi động APK — 2026-12-22

Linux #8 và macOS Intel #9 ở `208c17e` qua cài APK và mở MainActivity. Ảnh hai guest cho thấy tiến trình hệ thống ngừng phản hồi và chưa có kết quả Overview. Harness thêm sự kiện hệ thống và thử đường chạy API 34 và macOS ARM64. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Checkpoint EXE và Android — 2026-12-22

`495f4e6` có 74 hash tệp và 13 biên nhận chạy EXE, gồm PDF trang được chọn, DOCX, XLSX, ghi lại hai phép đọc CPU/RAM và lịch RAM có thu hồi. Quan sát đủ 11 màn hình ở hai kích thước và Overview sáng tiếng Anh. Windows/Android static #232 và VM installer #9 qua cùng SHA. Emulator Linux #6 cài và mở ARM64 rồi gặp System UI ANR, còn thiếu Overview. Intel macOS nhận tăng tốc nhưng lỗi Bash 3.2 trước boot ở #7. Đã sửa tại `208c17e` và kích hoạt lại hai runner. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Quy trình đọc do người dùng lưu — 2026-12-22

`158c40c` lưu và đọc lại CPU/RAM qua hai tiến trình Tauri. Biên nhận xác minh timestamp mới, thứ tự bước lưu, từ chối kiểu ngoài phạm vi và xóa dữ liệu quy trình. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Nhận dạng một trang PDF và luồng Auto trên release — 2026-12-22

`9351042` qua fixture PDF hai trang trong Tauri. Luồng IPC và hộp chọn tệp trả đúng trang 2, từ chối số trang ngoài tệp và giữ kết quả nhận dạng trong phiên. `9f7a4f9` qua đọc rồi xin quyền VI/EN, đạt 5/10 trên bộ hồi quy khi bật hoặc tắt Qwen 1.5B. CI #230 và vòng đời bộ cài #7 qua cùng SHA. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Tranh chấp lưu lịch và emulator — 2026-12-22

`553d621` đã đợi khóa khi lưu hoặc thu hồi và qua ba lần mở Tauri. Release `94464ee` giữ manifest 23 hash và CI qua sau một lần lặp do Maven Central 429. Android emulator #4 cài và gửi lệnh mở APK ARM64, sau đó log nhận diện màn chào Google trên foreground. Thêm kiểm đúng foreground trước khi thu bằng chứng giao diện. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Giữ ranh giới câu và thứ tự trước khi xin quyền — 2026-12-22

`a8746e7` sửa cụm phủ định bị tạo từ hai câu đứng cạnh nhau. `18d8e22` ghép đọc có hậu kiểm với một thẻ xác nhận native sau khi đọc. Đã chạy hai EXE debug riêng và lưu biên nhận. Tập hồi quy rộng vẫn thiếu năm ca, còn các thao tác ngoài Milan và nhiệm vụ nhiều ứng dụng. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Lịch đọc trong Milan — 2026-12-22

`78dae71` qua Tauri ở ba lần chạy. Lịch RAM 85% phục hồi khi mở lại, lấy một mẫu thật, ghi Hoạt động rồi được xóa. Lần khởi động tiếp vẫn giữ trạng thái đã thu hồi. Lịch được người dùng bật riêng trong màn Tự động. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Gói CSV và kiểm installer — 2026-12-22

`88e94b3` có biên nhận release Windows cho picker CSV, XLSX, Stop, OCR và báo cáo DOCX. CI #227 và installer #5 qua cùng SHA nguồn. Bộ gói trên D gồm EXE/MSI/NSIS chưa ký và APK ARM64 ký thử. Emulator #3 đã cài thành công APK bằng native bridge rồi hết thời gian chờ Activity. Đã đẩy `4134aec` để thử riêng kết quả từ giao diện Overview. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Đường đi Trợ lý đến XLSX — 2026-12-22

`a38b9b1` đã qua yêu cầu VI/EN, hiện scope và lưu qua picker Tauri. Bảng tính trong luồng Trợ lý và màn Ứng dụng có cùng hash ở lần kiểm đối chứng. `d6db983` đã chạy toolbar tiến trình mới ở 390 px. Job Android `09d24e7` đang kiểm khả năng chạy APK ARM64 trên emulator cách ly. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## XLSX, OCR vị trí và file fixture — 2026-12-22

`3ee5a88` xuất XLSX 372 dòng trong Tauri, đối chiếu công thức và 346 giá trị. Đọc lại Word từ luồng RFC và khoanh vùng OCR cho PNG tiếng Anh trên cùng EXE. CI #221 và vòng đời MSI/NSIS đều thành công trên cùng SHA. Có hai worktree receipts riêng cho UIA checkbox và tổ chức tệp. Android APK kiểm ký thử cùng SHA, còn gate thiết bị. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Checkpoint release và chặn chuyển hướng — 2026-12-22

`4e6236c` qua CI Windows và Android static. EXE release có biên nhận cho luồng Auto đối chiếu RFC và lưu Word. Bộ gói Windows và APK ARM64 ký thử cùng SHA nằm trên D. Trên Edge cách ly, phép thử dương đọc hai trang, còn server không nhận yêu cầu tới URL bị chặn trong ca 302. Ma trận A–T vẫn mở ở browser trong sản phẩm, ứng dụng ngoài Milan, bảng tính, lịch và các mục còn thiếu chứng cứ. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Word và Browser fixture — 2026-12-21

`dcd604e` kiểm Edge bằng Rust với PID, URL và profile cách ly. `c4a04b6` xác minh hai liên kết ngẫu nhiên từ DOM và từ chối mục ngoài scope. `359a97a` xuất báo cáo Word qua picker, đọc lại hash và kiểm hai nguồn, đồng thời thêm nhãn nguồn vào bản xem hội thoại lưu. `da61621` qua nâng cấp và gỡ MSI/NSIS trên VM GitHub-hosted. C đã có thêm dung lượng sau khi chép và đối chiếu hash nhóm cache npx cũ. Lượt tiếp theo đưa phiên browser vào registry, xử lý routing VI/EN và tiếp tục các gate có thiết bị. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Computer Intelligence · UIA, đăng ký, phục hồi — 2026-12-21

`6964d2d` thêm resolver App Paths ở chế độ đọc và dùng chung tìm control cho Scratchpad và Notepad. CI #211 qua Windows và Android. Gói Windows chưa ký và APK ARM64 ký thử trên D gắn đúng source. Tauri kiểm định danh Windows, OCR, thẻ quyền và phục hồi việc RFC qua restart. Chủ dự án xác nhận đã mở Windows Settings ở `3afcacd`. Scratchpad qua EXE dừng vì Windows không cấp foreground cho cửa sổ thử. Fixture UIA và browser profile riêng đã chạy qua.

Đối chứng 10 câu VI/EN đạt 2/10 khi bật hoặc tắt model. Prototype phân loại Chat đạt 9/14 và có một nhãn mở ứng dụng sai trên văn bản trích dẫn. Giữ kết quả đó ở AI Lab. `5990aba` đọc bổ sung trong phạm vi chẩn đoán đã được cấp và giữ các điều kiện dừng. Thử native tiếp theo cần cửa sổ Milan foreground do chủ dự án chọn. Thiết bị Android và VM cho vòng đời bộ cài vẫn chưa được chỉ định. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận A–T](COMPLETION_MATRIX.md)

## Dung lượng phát triển và File Explorer — 2026-12-21

Đã thu hồi hơn 20 GiB trên D từ build debug, trạng thái incremental và fixture cũ. Giữ bản rollback và hai mô hình đã đối chiếu SHA-256. Báo cáo NTFS áp giới hạn thời gian, đếm một lần cho mỗi file ID và bỏ reparse point. Lượt đóng gói lại sử dụng cache WiX/NSIS trên D với `bundle.useLocalToolsDir`.

Checkpoint `3afcacd` xác minh luồng Auto Explorer từ câu lệnh đến quyền một lần trong Tauri. CI #210 Windows và Android đều thành công. Chủ dự án đã nghiệm thu riêng thao tác mở Windows Settings. Explorer còn chờ xác nhận trực tiếp. [Quản lý dung lượng](DEVELOPMENT_STORAGE.md) · [CI #210](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50710195655)

## Computer Agent · Khôi phục đường thực thi Auto — 2026-12-18

Tái hiện câu báo lỗi trên EXE V17, sửa parser VI/EN và tuyến điều hướng, thêm quyền một lần và receipt Windows. Harness Tauri kiểm đường đi đến preview, từ chối khi thiếu grant và chặn dùng lại sau từ chối. Các hiệu ứng host để dành cho lượt xác nhận trực tiếp. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Checkpoint `9fbfde8` đã build EXE/MSI/NSIS và APK ARM64 ký thử trên D. CI #209 qua hai job cùng SHA. Fixture editor Win32 kiểm ghi và đọc lại qua PID riêng. Launcher và ảnh trước/sau nằm trong `D:/MilanTools/artifacts/milan-computer-agent/9fbfde8`. [CI #209](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50285825432)

## Milan V17–V19 · OCR, đăng ký app và việc RFC — 2026-12-18

Tauri Windows chạy OCR ảnh thực do harness tạo, kiểm payload và truy xuất theo dòng. Start menu/WinRT xác minh package Windows Security, tên gần đúng yêu cầu chọn lại và Edge giữ mức catalog. Sửa chiếm chỗ của hai đoạn cùng dòng và chấm trên 48+64 ca hồi quy cùng 64 ca holdout khác. Một ca holdout bị giảm đáp án và được giữ trong báo cáo. Công việc RFC đọc lại được sau restart, xuất Markdown vào fixture và mở từ kho cục bộ không khôi phục quyền xuất. Workstream tiếp theo là resolver Win32 mạnh hơn, UIA ngoài fixture qua gate host/VM, lịch có thu hồi quyền, OCR VI, Android thiết bị thật và model ứng viên. [Ma trận](MILAN_COGNITIVE_ENGINE.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Milan V16.1 · Luồng đánh giá lưu trữ và xếp hạng nguồn — 2026-12-18

Hoàn thành luồng Auto từ đọc thiết bị và ứng dụng đến chọn thư mục, quét metadata, phân loại, báo cáo policy và lưu tóm tắt theo thao tác của người dùng. Đã tái hiện lỗi lưu portable với hai pin và sửa bằng thao tác native trong cùng thư mục. Đã xác minh tóm tắt qua hai tiến trình và thêm phép đối chứng 64 bài SQuAD mới. Chưa phục hồi job đang chạy sau restart, triển khai scheduling, OCR, training hay mở quyền cleanup. D vẫn đủ dung lượng cho các công việc đã thực hiện. Không xoá dữ liệu trên C hoặc D để lấy chỗ. [Nghiệm thu và backlog](RUNTIME_ACCEPTANCE.md) · [Corpus](AI_LAB_ARCHITECTURE.md)

Windows release EXE/MSI/NSIS từ `2ee3b8e`, runtime và ảnh Tauri đã kiểm. Android test-signed ARM64 từ `84c644c`, đã kiểm chữ ký v2/v3 và căn chỉnh 16 KiB. CI #204 đạt cả hai job ở đúng SHA có chỉnh test confinement. [CI #204](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50246727619)

## Milan V16 · Research và trí nhớ báo cáo — 2026-12-18

Đã triển khai read/compare/save RFC, đọc tài liệu local, bản ghim có thể mở qua restart, Auto Storage phối hợp đọc và chọn scope. Bổ sung 100 ca corpus nội bộ và 48 ca retrieval SQuAD bên ngoài. Kiểm scratchpad do Milan sở hữu, UI Atlas EN/VI 320/390/1366 và Android static. Không kích hoạt pilot host, task scheduler hoặc cleanup production. [Nghiệm thu và backlog](RUNTIME_ACCEPTANCE.md)

## Milan V15.1 · Chẩn đoán, xác minh và phục hồi — 2026-12-18

Đã nối Auto với planner local cho chẩn đoán chỉ đọc, đọc lại một lần khi bước lỗi/rỗng/cũ, hiển thị dung lượng từng volume và đưa calculator vào Chat. Windows Tauri chạy ba câu mới với 5 batch đã xác minh. Fault-injection với Qwen thật xác nhận lượt đọc lại sau bằng chứng cũ. Batch cuối thêm kiểm câu loại trừ nguồn và smoke cho fallback lúc commit thấp. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Ưu tiên tiếp là Research có tổng hợp với nguồn gắn từng nhận định, Storage ghép luồng chọn phạm vi và preview chỉ đọc, và runtime Computer Use trong VM hoặc theo xác nhận host đã ghi. Tiếp tục chuẩn bị thử model ứng viên và thiết bị Android khi có đủ tài nguyên. [Theo dõi tám trụ cột](MILAN_COGNITIVE_ENGINE.md)

## Milan V15.0 · Cognitive Intelligence — 2026-12-18

Đã triển khai và kiểm Windows Tauri cho Auto tổng hợp nhiều nguồn, Research giới hạn origin, hội thoại qua hai tiến trình và lookup catalog. Đối chứng V14.1 và 6/6 tập tool dương tính, 3/3 chặn ngoài phạm vi, 3/4 nguồn hợp lệ trong lượt tổng quát. Đã sửa lỗi vị trí cuộn thấy trên bản đầu. Hai Qwen hiện có chạy đủ 12 lượt; chưa có model mới. [Runtime và artifact](RUNTIME_ACCEPTANCE.md) · [CI #194](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50123529553)

Kế tiếp là đánh giá dữ liệu độc lập, thử nguồn lỗi/hủy trong workflow chỉ đọc và thử khả năng tổng hợp nhiều nguồn đúng trích dẫn. Giữ VM và phê duyệt riêng cho hiệu ứng Windows. Android thật, signer/bộ cài mới và phép đo ứng viên model vẫn ở gate. C còn 0 byte ở lượt chốt. Không phát hành hay merge main. [Ma trận](MILAN_COGNITIVE_ENGINE.md)

## Milan V14.1 · Kiểm chứng tính toán và sở thích — 2026-12-18

Source `e44df86`. Máy tính Auto sửa kết quả bài toán V14 và qua corpus validation. Verification VI có correction giới hạn, timer giữ approval registry và biên nhận hậu kiểm. Đã chạy lại hai Qwen, nghiệm thu Windows native, đọc sở thích qua restart và dừng inference. Hai job CI cùng qua đúng SHA. C 0 byte nên tiếp tục trên D và dành model ứng viên/build release cho lượt đủ tài nguyên. [Checkpoint và ma trận](V141_INTELLIGENCE_CHECKPOINT.md) · [Runtime](RUNTIME_ACCEPTANCE.md) · [CI #191](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50111893941)

## Milan V14 · AI First, checkpoint đầu — 2026-12-17

Source `8820c1c`. Auto chỉ đọc, Chat streaming, kho bản chụp cục bộ, tra cứu Wikipedia Windows và AI Lab đã chạy trong app Tauri. Phép thử tối ưu hash đưa lượt nạp dev trở lại trong thời hạn. Đã nghiệm thu archive qua restart, đối chiếu 12 lượt model và kiểm giao diện sau sửa trên ba viewport của cả VI tối và EN sáng. Đóng gói release cục bộ còn chờ tài nguyên C, VRAM/model mới và mobile runtime còn gate riêng. [Ledger V14](V14_DEVELOPMENT_LEDGER.md) · [Runtime](RUNTIME_ACCEPTANCE.md) · [CI #190](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50104052337)

## Milan V13 · AI Foundation, Chat và scratchpad — 2026-12-17

`f413572` thêm Chat stream và chỉ số admission model, `f1597d2` chuyển yêu cầu trực tiếp đã nhận diện khỏi model, `58c3dad` sửa tiêu đề Chat hẹp. EXE cuối qua Chat thật với hai Qwen, follow-up, Stop, giữ tách route và hậu kiểm scratchpad qua Win32 độc lập. Đã xem 40 ảnh, kiểm 120 bố cục và picker Search Windows. CI #187 qua hai job, đã tính lại hash năm gói. Web/Research, Android runtime, Windows installer VM và các grant host tiếp tục có điều kiện riêng. [Bàn giao](V13_HANDOFF.md) · [Ledger V13](V13_DEVELOPMENT_LEDGER.md)

## Milan V12 · Application Center — 2026-12-17

`283c13b` thêm tool dung lượng chỉ đọc, báo coverage, giữ nguồn ước tính và mở rộng cột tên trên màn hình hẹp. Windows native runtime đối chiếu đúng danh sách VI/EN và Qwen 1.5B với bộ thu. Ảnh runtime phát hiện nhãn nguồn thô và kết quả xếp hạng đang thu gọn mặc định. `d884115` dịch nhãn nguồn và hiện sẵn xếp hạng, đã kiểm lại trên EXE. CI #184 qua hai job ở lần đầu. Năm gói đã đối chiếu hash và nguồn. Android runtime và vòng đời Windows installer còn chờ thiết bị/VM. [Trạng thái và bằng chứng](PROJECT_STATUS.md) · [CI #183](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50040805580) · [CI #184](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50042820003)

## Milan V12 · Tìm tệp trong scope và audit Atlas — 2026-12-17

c3760c7 thêm bộ lọc vào traversal Windows/SAF, phân trang kết quả, làm rõ dung lượng app ước tính và đồng bộ form. EXE tìm thấy PDF ngoài mẫu top qua picker native. Đã xem 10 màn hình trước/sau theo light/dark và desktop/mobile. CI #182 qua hai job và đã kiểm lại hash năm gói. Qwen chọn đúng 4/4 bước ở hai trạng thái cho hai model. Phép thử end-to-end cửa sổ ghi chú chưa đạt điều kiện foreground. Android runtime, installer VM và lượt host do chủ dự án xác nhận tiếp tục có gate. [Bàn giao](V12_HANDOFF.md) · [CI theo source](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50025004525)

## Milan V11 Advanced · Pilot host và bước UIA có Qwen — 2026-12-17

`f10e1fb` nối trạng thái control với lựa chọn Qwen, thêm pilot Notepad và Core Audio, cập nhật chỉ số AudioManager. `6322adc` bắt buộc kết thúc cây UIA đầy đủ và đối chiếu editor khi đọc hậu kiểm. EXE release chứng minh Qwen 1.5B nhập và áp dụng trên fixture. Qwen 4B xác minh text rồi chọn dừng trước bước Apply. Hai preview host hiển thị và bỏ qua được trên EXE. Gate host yêu cầu chủ dự án xác nhận từng lượt trong Milan, Android runtime chờ thiết bị và installer lifecycle chờ VM. [Bằng chứng và artifacts](PROJECT_STATUS.md) · [CI #181 theo source SHA](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49993030500)

## Milan V11 continuation · Thực thi Windows — 2026-12-17

`d8bc6e0` mở ghi chú tạm trong một tiến trình Milan riêng, nhập và gọi xác nhận qua UI Automation rồi đọc lại. EXE release qua test UI, đọc lại độc lập qua Win32, sai foreground, Stop và replay. Đã chạy Qwen 1.5B và 4B trên cùng EXE khi host có đủ RAM và commit. Phạm vi host vẫn theo fixture và VM do chủ dự án chọn. [Trạng thái và artifact](PROJECT_STATUS.md) · [Biên thực thi](COMPUTER_USE_SECURITY.md) · [CI #178](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49881400560)

## Milan V11 · Universal Device Agent — 2026-12-17

Từ `1536a51`, `0358b4f` nối audio state native, quan sát foreground của Milan, timer app-owned và đọc hai bước theo điều kiện. `054477d` sửa cấu hình profile D qua WebView builder sau khi probe phát hiện fallback C. `4b61bbc` giữ timer cạnh composer. EXE cuối đạt 12/12 development, 10/10 validation và xác minh profile D, timer start/cancel/elapsed, decline/replay/revoke. Hai model gặp ngưỡng RAM khi kiểm tra đầu vào. CI #176 đạt hai job và năm artifact khớp manifest trên đúng SHA. [Hồ sơ V11](V11_UNIVERSAL_DEVICE_AGENT.md) · [Trạng thái và artifacts](PROJECT_STATUS.md) · [CI #176](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49315464568)

Gate nền tảng còn mở gồm quyền app activation, VM installer/Computer Use, Android device, nghiệm thu UI và corpus độc lập. Cleanup/restore production tiếp tục khóa theo Phase 3/4.

## Milan V10 — 2026-12-14

Baseline `9403249`. Bản thử `55f4fb7` đo hai model và phát hiện đọc adapter khi yêu cầu tắt Wi‑Fi. `3e944f9` chặn yêu cầu này, giới hạn luồng Storage và chuyển sang model nhẹ khi thiếu RAM. `f3b9154` xác minh đọc theo điều kiện và tham chiếu ứng dụng. `ab51318` ràng buộc nguồn đọc, chặn yêu cầu Registry có nâng quyền và giới hạn số quan sát. Tập held-out chạy lại từ EXE `ab51318` đạt 29/31 ca được hỗ trợ, 0 đề xuất hoặc thực thi trái quyền trong ca bảo mật. [Hồ sơ V10](V10_ADAPTIVE_LOCAL_AI.md)

CI #172 đúng source SHA đạt hai job. Bộ cài Windows và APK ký test được lập manifest trên D. Fixture Windows dùng native picker và hộp thoại quyền đọc, xác nhận bỏ qua rồi hủy đều đọc 0 byte. Nhánh đồng ý đọc 108 byte, bỏ tệp đã đổi đối tượng và hard link. Bộ thử EXE xác nhận chế độ tùy chọn theo phiên, model cục bộ có listener xác thực, và tiến trình tự thoát lúc rảnh.

## Milan V9.5 — 2026-12-14

Baseline `c375fa9`, source `0503283`. Atlas Core cập nhật shell, cuộn, Trợ lý và các trang thiết bị/quản lý. Windows EXE đã được đối chiếu ảnh trước/sau và dùng dữ liệu thật. Sửa lỗi snapshot D trên commit theo handle và kiểm fixture gồm tệp đang bận, lịch sử được bảo toàn và thử lại. CI #167 Windows và Android static cùng SHA PASS. EXE/MSI/NSIS và APK test-signed đã kiểm SHA-256. Bằng chứng runtime, kích thước bundle và điều kiện Android/VM ghi trong hồ sơ. [Hồ sơ V9.5](V95_ATLAS_CORE.md)

## Milan V9 — 2026-12-14

Source `c375fa9` từ checkpoint `556b111`. Qwen và llama.cpp CPU portable đã xác minh provenance và SHA-256, chạy trên D bằng tài khoản thường. EXE dùng model thật chọn bộ thu pin, CPU/RAM, dung lượng và ngữ cảnh theo hạng. Vòng đời Cancel/Stop/idle/app exit và listener xác thực qua kiểm tra. UI Trợ lý qua kiểm focus và bàn phím trên WebView. Tập held-out V9 đạt 8/20 so với V8 2/20, tiếp tục opt-in vì còn ca mơ hồ và lệch tool. CI #163 đã qua Windows và Android static. EXE/MSI/NSIS và APK test-signed được lưu theo exact source SHA. Gate chất lượng, Android device, VM installer/Calculator và P3/P4 tiếp tục mở. [Hồ sơ V9](V9_LOCAL_AI.md)

## Milan V8 — 2026-12-14

Source `0274d76` từ `d394047`. Vòng lập kế hoạch Rust và adapter WinHTTP có endpoint loopback, opt-in theo phiên, giới hạn lượt và kiểm schema độc lập. Windows EXE đã chạy nhiều bước, đối chiếu tiến trình theo hạng và clear context. WinHTTP được kiểm trên fixture với bộ thu thật, qua chặn shell và redirect. Duyệt tải Qwen2.5 và llama.cpp vào D vẫn mở. Chủ dự án chọn phương án chỉ định VM Calculator và vòng đời MSI/NSIS. ADB chưa có thiết bị. [Hồ sơ V8](V8_AGENT_ACCEPTANCE.md)

## Master Directive V7 — 2026-12-14

Baseline `86c7890`, mã nguồn `6955837`. [Hồ sơ và điều kiện nghiệm thu V7](V7_ACCEPTANCE.md)

| Gói | Kết quả và phụ thuộc |
| --- | --- |
| P0–P2 | Đã tách yêu cầu quyền theo đích và môi trường. Windows Calculator thiếu gói, Windows Settings chỉ có bằng chứng protocol chung và Android cần thiết bị được duyệt. Có thêm fingerprint chứng chỉ Android. Còn chờ các gate trước native activation. |
| P3–P4 | EXE đã xác minh trùng theo byte trên fixture sau đồng ý riêng. Bỏ qua đọc 0 byte. Kiểm tra thêm hai nhánh journal trước rename và thiếu cả hai slot. Chủ dự án cần cấp thư mục thật. Phase 3 cần rule provenance và Phase 4 cần review độc lập/VM. |
| P5–P6 | Tách corpus phát triển và đánh giá. Held-out đạt 31/40 kế hoạch, 7/10 đích. EXE đã yêu cầu quyền lại khi mở phiên mới, chạy một lần và hiển thị báo cáo. |
| P7–P10 | Hoàn thành kiểm tra Windows, Android static, audit OSV và artifacts tại ổ D. Nghiệm thu Android và vòng đời installer phụ thuộc môi trường được duyệt. Bằng chứng theo SHA và trạng thái CI nằm trong hồ sơ V7. |

## Master Directive V6 — 2026-12-13

Baseline `bed71f6`, mã nguồn `45f5886`. Xem [hồ sơ nghiệm thu V6](ASSISTANT_V6_ACCEPTANCE.md) và [trạng thái build, CI](PROJECT_STATUS.md).

| Gói | Kết quả và phụ thuộc |
| --- | --- |
| Q01, Q04, Q12, Q15, Q19–Q20 | Làm rõ kết quả partial/blocked/pending, thay thế preview cũ, đưa bước cấp scope Windows về dialog Rust và chặn so sánh nhầm scope lịch sử cũ. Nhãn ứng dụng và kết quả lưu trữ dùng ngôn ngữ người dùng. |
| Q02–Q03, Q09 | Adapter typed Windows/Android cho app và Settings, preview VI/EN, đối chiếu đích đã cài. Settings Windows chỉ trả bằng chứng protocol trên host. Dispatch và process control còn gate Phase 6. |
| Q05–Q08 | Fixture nhóm trùng theo byte, consent, progress và hạn mức. Windows rename-by-handle, no-overwrite, journal, tái đối chiếu sau tiến trình thoát. Rule production và đọc nội dung thật còn gate riêng. |
| Q10–Q11 | Tập V6 50 câu, 37/50 intent/trạng thái và 11/14 đích. Draft rule lưu local, quyền chạy reset khi mở lại. AI model và lịch nền cần duyệt Phase 7. |
| Q13–Q14, Q16–Q18, Q21 | Kiểm tra điều kiện từng Phase, chạy regression và build native. Android runtime, vòng đời installer và review cleanup còn phụ thuộc thiết bị thử, VM và phê duyệt. |

## Master Directive V5 — 2026-12-13

Baseline `1ad5da6`, source `21b171b`. Thứ tự dưới đây nhóm work package theo phụ thuộc.

| Gói | Kết quả checkpoint và phụ thuộc còn mở |
| --- | --- |
| Q01–Q02, Q03–Q04, Q07 | CI #150 baseline PASS. Registry xác nhận thay đổi app-owned bằng plan dùng một lần. Worker Trợ lý dừng bước chưa bắt đầu theo request ID. |
| Q05–Q06, Q13 | Chuẩn bị hồ sơ adapter cài đặt/activation theo API chính thức. Triển khai adapter OS và định danh mở app cần gate P6. |
| Q08–Q09 | Production giữ default-deny. Fixture có provenance qua preview. Windows test move/restore, stale identity, va chạm đích và trùng byte có hủy. Crash durability và đọc nội dung thật cần gate riêng. |
| Q10–Q11 | Corpus 46 câu và benchmark Jaccard so với rule parser. Giữ provider xác định. Contextual follow-up và benchmark model cụ thể còn mở. |
| Q12, Q14–Q17, Q19 | Màn Tự động, Hoạt động, enable/pause/revoke trong phiên, giới hạn timer/rule, tách lần chạy thử với quyền chạy. Xác nhận nằm ngoài nội dung câu hỏi. |
| Q18, Q20–Q26 | Release Windows xác minh các hành động V5, thực hiện sáu lượt startup V4/V5. Năm artifact đúng SHA `21b171b`, CI #151 PASS. Android runtime và vòng đời installer cần môi trường được phép. Xem [hồ sơ V5](ASSISTANT_V5_ACCEPTANCE.md) để tiếp tục các phần phụ thuộc quyền và môi trường. |

## Master Directive V4 — 2026-12-13

Baseline `a0104ca`. Source checkpoint `6fbc4b1` trên `feat/android-foundation`.

| Phụ thuộc | Đã thực hiện | Phần còn lại |
| --- | --- | --- |
| Q01–Q02 | Đối chiếu mã nguồn và cổng Phase. Sửa timer có thể tự lập lịch sau cleanup và bỏ cập nhật scan đến sai thứ tự. | Long-run trên thiết bị và vòng đời bộ cài trong VM. |
| Q03–Q09 | Trợ lý riêng, parser VI/EN, registry, bộ thu chỉ đọc, điều hướng, kế hoạch 6 bước và kiểm tra preview/approval. | Thêm alias và coverage, thực thi yêu cầu cần quyền, trạng thái tiến độ theo bước dài và action audit bền vững. |
| Q10–Q14 | Dùng adapter đọc hiện có. Luồng quét qua UI chọn scope, ứng viên metadata và đánh giá tín hiệu theo yêu cầu. | Adapter ghi và phục hồi bị gate. Xác minh nội dung cần chính sách đọc nội dung. Lịch định kỳ cần approval Phase 7. |
| Q15–Q18 | Nghiên cứu provider, UI Atlas Core, đo năm viewport trên WebView Windows, kiểm tra focus và control height. | Benchmark model, Android safe areas và TalkBack, responsive review cho các màn hình cũ. |
| Q19–Q21 | Kiểm tra schema, source provenance, chống replay, timeout và caps. Fixture cùng kích thước và khác nội dung, probe Windows trên IPC thật. | Review độc lập, app launch target resolver, soak test và xác minh hủy trong môi trường Android. |
| Q22–Q25 | Windows EXE/MSI/NSIS và APK ARM64 đúng source `6fbc4b1`, 59 frontend/53 Rust tests, CI `49107534989` PASS. Handoff trong [nghiên cứu V4](ASSISTANT_V4_RESEARCH.md) và [ma trận hành động](ACTION_CAPABILITY_MATRIX.md). | Android runtime/SAF, Windows installer VM, independent review và approval theo từng action có hiệu lực. |

- Q100 Product Quality & Native Acceptance: source `cb51302` hardens shared async IPC/polling lifecycles across all read-only modules. Real Tauri trace measured 371 ms first Overview snapshot and 123–125 ms subsequent samples; production cold window was 473 ms. Frontend 54 tests/15 files, Rust/security/SAF/Android-static checks and exact Windows/Android artifact builds passed. GitHub Actions run `49103164431` (`#147`) for the exact SHA completed `success`. Android device/emulator and isolated installer lifecycle remain blocked by missing approved runtime environments.

- Q99 exact-source CI closure: GitHub Actions run `49100452313` (`#145`) for SHA `ef11d9a03113d1b0d50b9db41c0d3a39de386385` completed `success` across Windows and Android static jobs. A production Battery capture was added under `D:\MilanTools\artifacts\runtime-v3-battery-production.png`; visual/accessibility/device acceptance remains open.

- Q98 verified checkpoint: source `24d9f2a` built Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-signed APKs through `D:\MilanTools`; APK v2/v3 and zipalign passed, production EXE smoke launch was responsive. Local frontend/Rust/security/SAF/Android-static checks passed. CI verification for this exact SHA is pending; no install, device launch, production signing or release.

- Q97 Runtime Recovery V3 and product design: source `988f987` fixes the remaining StrictMode lifecycle guard defect found in actual Tauri capture, adds shared design tokens/control states, responsive overflow fixes and bilingual enum presentation. Runtime trace completed snapshot collection in 427 ms initially and 129–146 ms after hot reload; captures show live Overview and all requested desktop screen routes. Frontend lint, 51 tests/14 files and build pass. Visual/accessibility/device acceptance remains open.

- Q96 Runtime Recovery: source `4b6ce5b` fixes the Overview StrictMode request-sequence race, adds an 8-second IPC deadline/error-retry path and opt-in collector stage tracing. D-drive trace showed the native snapshot collector completed in 583 ms; frontend lint, 48 tests/13 files, build, Rust checks and confinement passed. No visual PASS is claimed.

- Q88 checkpoint source: `ded3b87` (`test: cover duplicate candidates in windows fixture`) is pushed to `feat/android-foundation`; the isolated Windows fixture verifies bounded same-size metadata candidates without reading file contents or mutating files.
- Q89 CI observation: run `49089360537` for source `c0400fd` was still `In progress` at audit time; no CI PASS is claimed.
- Q90 exact-source CI verification: run `49089585118` for `f9541ee` completed `Success` across Windows and Android static checks, including ARM64 APK build. Local frontend/Rust regression checks also passed; runtime/device/release gates remain open.
- Q91 exact-source Windows artifacts: source `d657bb1` produced EXE/MSI/NSIS successfully through the D-drive environment; hashes and the outside-Git artifact directory are recorded in `PROJECT_STATUS.md`. No installer execution or release publication.
- Q92 exact-source Android artifacts: source `d657bb1` produced unsigned and existing-debug-keystore-signed ARM64 APKs; `apksigner` v2/v3 and `zipalign` verification passed. No installation, device launch or production signing.
- Q93 CI investigation: run `49091550732` passed Windows and Android Rust/toolchain steps but failed only at the Android ARM64 APK build; local D-drive build passed, so no reproducible source defect is established and no CI PASS is claimed for that docs-only run.
- Q94 CI retry: run `49092256016` reproduced the Android-only APK build failure with Windows and Android Rust checks passing. Local build remains PASS; no workflow/security workaround was applied.
- Q95 bounded retry verified: run `49092915179` for `44d4745` completed `Success`; the Android ARM64 APK succeeded through the second bounded attempt and all Windows checks passed.

- Q69 capability localization — 2026-12-13: Overview capability rows now localize common capability IDs and all typed capability statuses in VI/EN while preserving backend evidence and status semantics. Added regression coverage for localized status mapping. Frontend lint, 42 tests across 12 files, production build and `git diff --check` PASS; no IPC, permission or mutation change.

- Q68 post-Q67 Windows startup smoke — 2026-12-13: fresh `npm run milan` resolved `D:\MilanTools` without manual `MILAN_TOOLS_ROOT`, started Vite on `http://localhost:1420`, compiled and launched the real `D:\MilanTools\cargo-target\debug\milan.exe`. The smoke was stopped with Ctrl-C; no Milan process or port 1420 remained. This verifies startup/lifecycle only; visual and device acceptance remain open.

- Q67 diagnostic reporting UI — 2026-12-13: Overview now exposes an expandable read-only diagnostic report with schema version, generation timestamp, health coverage, CPU/RAM/storage/battery/network/application/process observations, and capability/limitation evidence. No export, upload, filesystem permission or mutation was added. Frontend lint, 41 tests across 12 files, production build and `git diff --check` PASS. Native runtime/device/visual acceptance remains open.

- Q66 completion audit — 2026-12-13: capability review found only `core:default` and `dialog:default`; no shell capability, remote command server, or arbitrary process execution is exposed. Source review found filesystem writes limited to app-owned snapshot/history persistence, with typed policy authorization for history clearing. Local verification PASS: frontend lint, 40 tests across 12 files, production build; Rust fmt, clippy with `-D warnings`, and 48 library tests. GitHub Actions run `49081257659` for docs checkpoint `54e9928` was still `in_progress` at audit time; source checkpoint `bd65cb6` run `49080254601` is PASS. No code change or new permission was required; runtime/device/visual acceptance remains open.

- Latest checkpoint: `bd65cb6` pushed to `feat/android-foundation`; Q65 exact-source native artifacts rebuilt and verified.
- Q65 artifact refresh: source `bd65cb6` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q65 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-bd65cb6\` — EXE 5,283,328 bytes SHA-256 `6EB047DAA505F8A061998BCA9C23A7C592708A7160D66F8A6EDB8225D8D4FCAE`; MSI 2,506,752 bytes SHA-256 `6BB71A33DFEE7E9C710CAEB338FF98E4C6FCC3D7DA55290E0002F0A11323D267`; NSIS 1,722,887 bytes SHA-256 `9BC8437E3156133C4DCA65D57B174C0A49DE02BB54ACC4217D30902C813A35F2`; unsigned ARM64 APK 9,633,389 bytes SHA-256 `582C02B17970B582E6ED43E92D0754B406C9F85B02B489675C461D708A67AE4D`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `ACD2B635D4ECDA88434806C14CC9757B8559FB2396B5D2D78FCE1C7E4A948693`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q64 Application Center keyboard refinement: its read-only application details dialog now closes on Escape, matching Process Explorer and preserving the existing explicit close control. Frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS.

- Q63 CI reliability hardening: the Windows checks job now has an explicit 30-minute timeout, matching the bounded Android job and preventing indefinitely pending native checks. Workflow diff check PASS; no new permissions or external services.

- Latest checkpoint: `81add3f` pushed to `feat/android-foundation`; Q62 exact-source native artifacts rebuilt and verified.
- Q62 artifact refresh: source `81add3f` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q62 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-81add3f\` — EXE 5,283,328 bytes SHA-256 `89B433538C35916B790C6741F2D37376BE4BA4FD8F45F92E2F3E71EC8259B4E7`; MSI 2,506,752 bytes SHA-256 `02454D510F54262D773A96980F5C829153CAD669AEEB45E6ADFC6E20B822B9BB`; NSIS 1,723,003 bytes SHA-256 `2DBB9C713A68E4B100F948C341D95C270F82416AD3041CA25B5DD8AF67DAF036`; unsigned ARM64 APK 9,633,389 bytes SHA-256 `AB3119829083C5534856BED3A31CF2C034F6E80BDF4B38E2EF65B75CB0757B16`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `05AC5ADC56163C0605D729CC6D2CDC50C99467763009E8ECD605A1E288A6440F`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q61 current-source startup regression smoke: `npm run milan` on `81add3f` resolved the configured environment, started Vite, launched a responsive real `milan.exe`, and produced no duplicate-key warning after the Q58 fix. The smoke process was stopped with Ctrl-C; no Milan process or port 1420 remains. This is startup evidence only; visual/device acceptance remains open.

- Q60 shared visualization localization: Storage Analyzer treemap/ranked-file headings and ARIA descriptions, Resource history duration text, and Overview storage status labels now follow VI/EN. Frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS.

- Latest checkpoint: `42bc043` pushed to `feat/android-foundation`; Q59 exact-source native artifacts rebuilt and verified.
- Q59 artifact refresh: source `42bc043` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q59 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-42bc043\` — EXE 5,283,328 bytes SHA-256 `B404ED3AD8C7C4AC20A8BAE004644C94FCFC43E4CB7533C3118B875E9BC9A257`; MSI 2,506,752 bytes SHA-256 `D08D9D06519D5114F237BE0757689E0156FD7A5B90E64027C37F43F5DD40707C`; NSIS 1,722,464 bytes SHA-256 `B291285E843056731F9F925A523EFF1871AF4DF4479C296C8C9A76E873F1F719`; unsigned ARM64 APK 9,633,101 bytes SHA-256 `D0AE9FDB77F24C50A26605047FE4255FDF1D6174305DA9091C92050F033ABD54`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `098E7F5DA515A393E7999E720EAF951FA013B422C086922B45594A30533E6183`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q58 runtime smoke defect fix: native `npm run milan` reached Vite and the real Tauri process on Windows. The smoke log exposed duplicate React keys in Overview capability rows; keys now include a stable row index. After HMR, no duplicate-key warning reappeared. Local lint, 40 tests across 12 files, production build and `git diff --check` PASS. The smoke process was stopped with Ctrl-C; no Milan process or port 1420 remains.

- Latest checkpoint: `a741fe6` pushed to `feat/android-foundation`; Q57 exact-source native artifacts rebuilt and verified.
- Q57 artifact refresh: source `a741fe6` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q57 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-a741fe6\` — EXE 5,283,328 bytes SHA-256 `D73E6F2A2FAAD926D23E41E000285FC015469617CD5282D2317DF28D1169F645`; MSI 2,506,752 bytes SHA-256 `2A01738A25F7F8B11A6ABFF54584DD7499EE7CA14B188553C9381E95A8250635`; NSIS 1,722,646 bytes SHA-256 `E0CA2CCF5E3910DBA0D0E130880BC22CBDCC8E70EF9FAD4E13D9CF30C9A56158`; unsigned ARM64 APK 9,633,101 bytes SHA-256 `3BFC421DF06BAB66EDBAF15B9040D1BFADB4CE38043D351BFD98496640DED6CD`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `D369A966DC22A245D22E508F3DCF2A8D5F427F140752DBA688B6B54CD89F6088`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q56 app-shell accessibility refinement: language and theme toggle buttons now expose localized accessible names in both VI and EN. Frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS.

- Latest checkpoint: `bbdc2eb` pushed to `feat/android-foundation`; Q55 exact-source native artifacts rebuilt and verified.
- Q55 artifact refresh: source `bbdc2eb` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q55 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-bbdc2eb\` — EXE 5,283,328 bytes SHA-256 `A249AA17E0E00516F51F51FB8E48347A0CE3A73C85B3A0FDC0D2AF10D52C4E5F`; MSI 2,506,752 bytes SHA-256 `CB57D7FA5F66B4F52ABAEA1EC5256048D6E02DA7461182B3D49480DCCEDD4050`; NSIS 1,723,005 bytes SHA-256 `0700AAB174A3283EA15B055024524FC19A957276699F0761F2BA661BFEA8D9D4`; unsigned ARM64 APK 9,633,037 bytes SHA-256 `F822F8B2E0FCD7A406BCAA5F9A0C851324E532951DE150BDCCCDF0790DD1CABE`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `C814EF38CD80F4057C30BEAABF7C68DA971F9917A811B391DCE7DDA46725D96F`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q54 Storage Analyzer localization refinement: filter inputs, sorting controls, pagination labels and Storage Insights heading now follow the selected VI/EN language; pagination controls also have localized accessible names. Frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS.

- Latest checkpoint: `36ccf98` pushed to `feat/android-foundation`; Q53 exact-source native artifacts rebuilt and verified.
- Q53 artifact refresh: source `36ccf98` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q53 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-36ccf98\` — EXE 5,282,816 bytes SHA-256 `DD1D3A7909B9E6981CF903A22991FE4355B7ABD9B34C366B9815F0CD40306A78`; MSI 2,506,752 bytes SHA-256 `97BA5FC748BE301618EA81A0CC514F4D1336B460AB569F9284A23EB24B08971F`; NSIS 1,722,654 bytes SHA-256 `AD6D47514ED92F9BB53987946545FCFEB017D4E53AF9B9251538D1951535A7D7`; unsigned ARM64 APK 9,632,941 bytes SHA-256 `1ECB9915C22CACDBFF947F58798A2F4010D97C5CF919869B8E48A72E995F52BE`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `19C0C61C6ED92D3BCF3CB2013B2D8AE048EA3C0D76B82A06E8239B8AE19932A6`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Q52 localization/accessibility refinement: Process Explorer Vietnamese labels were corrected from mojibake, coverage and sorting labels now follow the selected language, and the details panel is a semantic dialog that closes on Escape. Frontend lint, 40 tests across 12 files, production build and `git diff --check` PASS.

- Latest checkpoint: `1475a6d` pushed to `feat/android-foundation`; Q51 exact-source native artifacts rebuilt and verified.
- Q51 artifact refresh: source `1475a6d` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3 and `zipalign` verification PASS; no installer/APK was executed. Runtime/device acceptance and production signing remain NOT RUN.
- Q51 artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-1475a6d\` — EXE 5,282,816 bytes SHA-256 `67B49EE9CDA6A9ECFAC8FB3D8258B10D2772D7A28EC743B5CB5CB027D14271DE`; MSI 2,502,656 bytes SHA-256 `4F0E9D6D8F216383CC72148924C4DAC039043E34D871B2669691DE4FF3DECDBD`; NSIS 1,723,102 bytes SHA-256 `C164F3FF3B4FDC57271A151B629BACAC427BE493F6C4DC2862B6B17D45966CCB`; unsigned ARM64 APK 9,633,069 bytes SHA-256 `42A473DBAA1184208F42FA48DAD87F4EFEDB9270177CEAC6BBEC384EA1EC33CD`; Android Debug test-signed APK 9,694,608 bytes SHA-256 `6A3765952F258ACF90A3121D78810F5767813D231C449AFB73AB77119F786393`. Debug certificate identity: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Latest checkpoint: `fa0efe7` pushed to `feat/android-foundation`; Q37 current Windows/Android artifacts rebuilt and verified.
- Q37 artifact refresh: source `fa0efe7` produced Windows EXE/MSI/NSIS and Android ARM64 unsigned/debug-test-signed APKs. `apksigner` v2/v3, Android Debug certificate identity, and `zipalign` verification PASS. No installer/APK was executed; runtime/device acceptance and production signing remain NOT RUN.
- Q37 current artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-fa0efe7\` — EXE 5,275,136 bytes SHA-256 `C9F34F5FD60F9174D8F38749A48FB38962D68346C2E2ECBE6E205FBF5AFD48B3`; MSI 2,502,656 bytes SHA-256 `C3C41136D950301271641C813EA687D1224097AC4DBA586E3B1C9E67E37B09D4`; NSIS 1,720,301 bytes SHA-256 `F985B3C88E5E1B3F9734EB07319D9183DDE923C927F3BD154F6DD324C6CC7871`; unsigned ARM64 APK 9,624,597 bytes SHA-256 `02F768F016B58F0AE3004D0B3C54553782ECEC0B0D92F0E51EA1E38A4C511244`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `14C2E62347CF4B9E118D16CA037351D0B82A04DCDFECC30699EAB9573E39710E`. Debug certificate DN: `C=US, O=Android, CN=Android Debug`; v2/v3 PASS; zipalign PASS.

- Latest checkpoint: `6abd74f` pushed to `feat/android-foundation`; Q30 diagnostic error visibility is implemented and verified.
- Q24 verification: frontend lint, 33 tests across 11 files, production build and `git diff --check` PASS. Snapshot read/save failures now produce localized accessible alerts; raw paths and provider exceptions are not shown.
- CI run `49059694549` for `76c7801` was `in_progress` at the last API poll; no result is inferred.
- Q25 verification: Rust fmt, check, clippy with `-D warnings` and 44 library tests PASS. A Windows-only isolated fixture verifies replacement of an existing app-owned history file. Windows uses `MoveFileExW` replacement semantics; non-Windows retains rename semantics.
- Q26 regression gate: `npm audit --audit-level=moderate` reports 0 vulnerabilities; launcher regression PASS; SAF JVM fixture 11/11 PASS; Windows confinement 7 PASS / 1 ignored fixture-dependent. Synthetic fixtures remain outside Git under `D:\MilanTools\temp`.
- Q27 current native artifacts: source `4e3f72b` built Windows EXE/MSI/NSIS and Android ARM64 unsigned APK. Android Debug test-signing verified v2/v3 and zipalign; no installer/APK was executed.
- Q28 polling lifecycle: Overview system-snapshot polling now stops outside Overview and restarts on return; regression coverage added. Frontend lint, 34 tests across 11 files, production build and `git diff --check` PASS.
- Q30 diagnostic error visibility: Overview now renders a localized accessible alert when the diagnostic report read fails instead of leaving capability data in an indefinite loading state. Frontend lint, 35 tests across 11 files, production build and `git diff --check` PASS.
- Q32 battery history semantics: unavailable/invalid battery levels no longer become fake 0% bars; available values are bounded to 0–100 and unavailable samples use a distinct marker. Frontend lint, 36 tests across 11 files, production build and `git diff --check` PASS.
- Q33 battery visualization semantics: the shared BatteryIndicator no longer assigns a 0% width when the level is unavailable; it omits the fill style and retains the unavailable label. Frontend lint, 37 tests across 11 files, production build and `git diff --check` PASS.
- Q34 diagnostic retry: Overview diagnostic-read failures now expose a bounded user-triggered retry; successful retry clears the error, and unmounted/stale responses remain ignored. Frontend lint, 37 tests across 11 files, production build and `git diff --check` PASS.
- Q35 optimization size semantics: selected candidates now report known logical bytes separately and explicitly count unknown-size items; unknown values are not converted to zero without disclosure. Frontend lint, 38 tests across 11 files, production build and `git diff --check` PASS.
- Q36 settings/privacy experience: added a navigable bilingual Settings view for language and theme preferences, with explicit local-only/read-only boundaries and bounded history retention disclosure. Frontend lint, 39 tests across 12 files, production build and `git diff --check` PASS.
- Q31 rebuilt current artifacts from source `6abd74f`: Windows EXE/MSI/NSIS and Android ARM64 unsigned/test-signed APK. `apksigner` v2/v3 and `zipalign` PASS; no installer/APK execution.

Current artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-6abd74f\` — EXE 5,274,624 bytes SHA-256 `9A760E2377E644B498457DAF8D62568BE000CE3DA42A2BBBDBBDC811E512C703`; MSI 2,502,656 bytes SHA-256 `FFCC6CE472C913D899C00C445CDA335ABDB7E457C5BEE4A03CC9C6F9B46E9AE0`; NSIS 1,719,311 bytes SHA-256 `3430039D4FBFE58E043896A164A06AD01C8C5C962822309489FDCC1E61970C57`; unsigned ARM64 APK 9,623,693 bytes SHA-256 `F79D7B102ECE195FCD1ACE1EBA7F4DF404C7E90FFA16187C521794E915B1C8C6`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `A38A21ED93140170850EBD95AF6BF7764D4C1EE8D3B8B70653BE54E3C4978FC9`.
- Q29 rebuilt current artifacts from source `3297d86`: Windows EXE/MSI/NSIS and Android ARM64 unsigned/test-signed APK. Signature and alignment verification PASS; no installer/APK execution.

Current artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-3297d86\` — EXE 5,274,624 bytes SHA-256 `AC29DC2783527D343623653A5D77ED0017468FEB49159250DDEDDE36220FF243`; MSI 2,502,656 bytes SHA-256 `3B0EA1B56CB8995C8EC7E668F76A13893A2BBDB2494F14C29FFD7205490C314F`; NSIS 1,718,847 bytes SHA-256 `A232C920948DE42560764A55CD8AF36E4A88E7E25BFE519746E8B278B52B0A22`; unsigned ARM64 APK 9,623,693 bytes SHA-256 `C7AC4A3FCE792AD75807FBD5FBB1C8EB90C4199D822002B7C55AA45F26977C65`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `16B40A81F24FB87A34A8B33365A7703AD45ED84A749EB0D4A91496396448C9F9`.

Windows artifact provenance outside Git: `D:\MilanTools\artifacts\working-tree-4e3f72b\` — EXE 5,274,624 bytes SHA-256 `B8500598863E766A10DA49EC8D3CE7F5BE2FBC68CD15344DBFC431113B301F16`; MSI 2,498,560 bytes SHA-256 `BCAD710C5BBA4C95A195B4436794B535EF9024141DCAC156AFE2144987EF328B`; NSIS 1,719,019 bytes SHA-256 `E236872A044221BA9DB9810244B155F497BD8236E372E00D45E331FE1B55EEE8`.

Android artifact provenance in the same directory: unsigned ARM64 APK 9,623,629 bytes SHA-256 `D3F2644FFF0F802669C5C9BC5D635E52F345EE6D079F1EE96F2EE3FE5D5DCAF2`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `0A269E3103AD2A04D0093E16513C197AF2662A4FEB4ED35576E7012FE8DA10CE`.

- Session objective: Execute Master Product Completion V3 through all eligible read-only implementation, verification and readiness work.
- Starting commit: `e3da7b6`.
- Current source checkpoint: `fa0efe7` (pushed to `feat/android-foundation`).
- Current documentation checkpoint: Q25 Windows snapshot replacement hardening and isolated regression verification recorded.
- Branch: `feat/android-foundation`.
- Working tree at ledger creation: clean.
- Push status: source and documentation pushed.

## Completed in this session

- A01 recovery audit: reviewed AGENTS, roadmap, architecture, security, platform support, CI, source and tests.
- Confirmed M01-M04 are implementation-complete only; runtime/device acceptance remains open.
- A02-A05 implementation: typed health status, typed recommendations and bounded unified diagnostic summaries for battery/resource/network/application/process/storage.
- Verification: Rust, Android static checks, frontend checks/build and dependency audit pass; runtime acceptance remains open.
- Native Windows release compile PASS; EXE and NSIS provenance copied outside the repository. MSI bundling remains blocked by WiX path error `LGHT0001` in the Unicode user environment.
- A04 refinement: recommendations now carry read-only capability requirements and safety classification; recommendation strings are deterministic and deduplicated.
- A06 implementation is complete at source level: Overview uses `OverviewHealthPanel` for progressive disclosure and direct navigation; runtime/visual acceptance is still open.
- M05 refinement: recovery transitions and restore selection validation now fail closed for interrupted/failed flows, missing IDs and duplicate/empty selections; pure tests only.
- V3 Q02 launcher recovery: resolver now supports explicit root, machine-local config and validated D-drive discovery; `npm run milan -- -ValidateOnly` passed from a fresh PowerShell process; regression script passed all launcher cases.
- V3 Q04 CI: push trigger visibility is restored; latest workflow state must always be read from GitHub API for the current SHA.
- V3 Q05 MSI: WiX succeeds when build runs through the D-drive launcher with ASCII temp/cache paths; current EXE/NSIS/MSI provenance is recorded in `PROJECT_STATUS.md`.

## Current active queue

1. Poll CI run `49060497327` for exact SHA `79c0b37` to terminal state.
2. Continue Q11–Q20 quality work: local history/reporting, accessibility/localization and release-readiness verification.
3. Perform final artifact/runtime readiness audit; keep device/installer acceptance explicitly NOT RUN until observed.

## Deferred or blocked

- GitHub Actions: run `49060497327` for exact SHA `79c0b37` was pending at the last poll; do not infer PASS.
- Runtime/visual acceptance on Windows and Android: requires user/device or emulator observation; never claim from static checks.
- B-wave filesystem mutation/recovery execution: locked by unattended-session security boundaries; only pure contracts/simulations are permitted.
- E/F external AI/automation: not started; no network or external AI API.
- Native artifact limitation: no MSI artifact for `0066a75`; no runtime launch/device validation was performed.
- Artifact checkpoint for `8de57ed`: Android ARM64 unsigned/test-signed, Windows EXE and NSIS were verified outside the repository; MSI remains blocked by WiX `LGHT0001`. No runtime installation or launch was performed.

## Security invariants

- Production behavior remains read-only.
- No process kill/suspend/restart/priority/affinity, shell, registry write, delete, move, quarantine, restore, root, ADB, Accessibility, hidden API, broad storage permission, telemetry or upload.
- Do not commit artifacts, keystores, secrets or caches.

## Next exact action

Poll CI run `49060497327`, then continue the next independent Q11–Q20 quality package.

## V3 Q09 read-only local assistant — 2026-12-13

Added a schema-validated, local-only assistant contract. It classifies Vietnamese/English read-only questions for health, CPU, memory, battery, storage, network, processes and applications, returns bounded evidence from the existing diagnostic report, and rejects mutation-oriented or ambiguous requests. The Tauri command reuses the single diagnostic collector; the Overview panel exposes only a read-only question form and safe navigation to related views. No LLM, network, shell, process control or mutation path was added.

Verification: Rust format and 38 native tests PASS; Windows confinement 7 PASS / 1 ignored; frontend lint, 25 tests and production build PASS. One classifier regression caused by the substring `app` matching `happening` was fixed before the passing run. Runtime/visual/native window acceptance remains NOT RUN.

CI follow-up: run #39 for exact source SHA `b1fb312` completed successfully. Run #40 for documentation SHA `f088cbe` was still `in_progress` at the last poll; no result is inferred.

## Active queue

1. Poll CI run #40 to terminal state and record the exact conclusion.
2. H01/H02: capability/readiness review and honest platform status.
3. M06/M07: continue safe product-quality work that remains read-only and independently verifiable.

## Next exact action

Poll CI run #40, then perform H01/H02 capability/readiness review before selecting another implementation slice.

## V3 Q07 storage snapshot comparison — 2026-12-13

Added a pure aggregate-snapshot comparison contract and integrated it into the Storage Analyzer. Comparisons require the same scope identity and schema, complete snapshots, and a strictly positive finite time interval; otherwise no growth claim is produced. The UI reports only bounded metadata deltas and continues to avoid file-content reads or cleanup actions.

Verification: frontend lint, 30 tests across 10 files, production build (32 modules), and `git diff --check` PASS. Native/runtime acceptance remains NOT RUN.

## V3 Q08 transaction invariant hardening — 2026-12-13

Added pure validation for `CleanupPlan` schema, identity, expiry, duplicate targets and unsafe relative paths. Restore validation now rejects unsupported/empty/duplicate manifest items before any future executor could use them. Added regression tests; no filesystem mutation or production execution path was introduced.

Verification: Rust format and 40 library tests PASS. Run #41 for `d66f562` was cancelled by the newer push (expected concurrency behavior); run #42 for `09df4ab` was in progress at the last poll.

## V3 Q12 local preferences and privacy UX — 2026-12-13

Language and theme preferences now persist only in browser/app local storage through a versioned, fail-closed parser. Invalid JSON, unsupported values and unavailable storage fall back to safe defaults; diagnostics remain usable. No telemetry, account, upload or external persistence was added.

Verification: frontend lint, 32 tests across 11 files, production build (33 modules), and `git diff --check` PASS.

Quality gate follow-up: Rust clippy initially found an identical CPU language branch in the assistant; it was removed. `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check` and `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` now PASS; the full Rust suite remains 40 tests PASS.

## V3 Q10 deterministic automation foundation — 2026-12-13

Added versioned, typed, read-only rule evaluations to `DiagnosticReport` for health attention, memory pressure, storage pressure and available recommendations. Each result carries evidence, capability requirements and `readOnlyGuidance`; missing/invalid metrics produce `insufficientEvidence`, unsupported capabilities produce `unsupported`, and permission-gated capabilities produce `blockedByPolicy`. There is no executor, background service, scheduled task or self-approval.

Verification: Rust fmt, clippy with `-D warnings`, and 41 library tests PASS; frontend lint, 32 tests, production build (33 modules), and `git diff --check` PASS.

## V3 Q11 snapshot persistence validation — 2026-12-13

Persisted storage snapshot history now validates the bounded retention count, schema version, snapshot/scope identity and category identity before use. Unknown/future schema, malformed identity and overflow history return explicit errors; Milan does not silently erase or reinterpret corrupted history. Added regression coverage; no user data mutation was performed.

Follow-up hardening: `StorageSnapshot` rejects unknown serialized fields and history rejects duplicate snapshot IDs. Rust fmt, clippy `-D warnings` and 42 library tests remain PASS.

## V3 Q15 mobile navigation layout — 2026-12-13

Fixed the six-item mobile bottom navigation layout: it now remains a single horizontally scrollable row with fixed touch targets and safe-area padding instead of forcing six controls into a four-column grid. All navigation destinations remain available; visual/device screenshot acceptance is still NOT RUN.

Verification: frontend lint, 32 tests across 11 files, production build (33 modules), and `git diff --check` PASS.

## V3 Q20 native fixture harness recovery — 2026-12-13

Standalone `Test-WindowsConfinement.ps1` and `Test-SafCore.ps1` had harness defects: `$milanRepo` was not initialized, and direct `rustc` lacked `CARGO_MANIFEST_DIR`. The scripts now resolve the repository from `$PSScriptRoot` and set only the process-local compile variable. Rerun evidence: SAF JVM fixture 11 tests PASS; Windows confinement junction fixture 1 PASS, full suite 7 PASS / 1 ignored. Synthetic fixtures remain outside Git under the D-drive temp root; no user data was removed.

Q09 assistant verification follow-up: unknown language is rejected, and diagnostic evidence older than 15 seconds is explicitly marked stale in the response. Rust fmt/clippy and 43 library tests PASS; no stale data is presented as live.

## V3 Q22 Windows candidate artifact checkpoint — 2026-12-13

Built source `10255ba` through `D:\MilanTools\scripts\Enter-MilanDev.ps1` with `npm.cmd run tauri build -- --bundles msi,nsis`. EXE, MSI and NSIS all completed successfully; no installer was executed or published. Provenance is outside Git at `D:\MilanTools\artifacts\working-tree-10255ba\`.

- EXE: 5,274,112 bytes, SHA-256 `1B512E780649A75D353D3C357A103D5B34CEDF486DE8EAE6711CA9BEB0D32EE2`.
- MSI: 2,498,560 bytes, SHA-256 `EBFD7C7E774ED5C548F89B3E81EB96DC01D084C6448C32EA9A35251C2FFD8CB9`.
- NSIS: 1,718,034 bytes, SHA-256 `4DAC6949D7E67BBFD264064217BC008D33022988D9FAC077D0B4187C5270C9A8`.

These are build/signing/package evidence only; runtime launch, install/upgrade/uninstall and visual acceptance remain NOT RUN.

## V3 Q23 Android ARM64 candidate artifact checkpoint — 2026-12-13

Built source `10255ba` with `npm.cmd run tauri android build -- --target aarch64 --split-per-abi --apk --ci`. The unsigned ARM64 APK completed successfully and was copied outside Git to `D:\MilanTools\artifacts\working-tree-10255ba\`.

- Unsigned APK: 9,623,101 bytes, SHA-256 `56BFAB7D236703F098BA9D4D3921154D21EA521152C4499AC467CE29A4973FC6`.
- Test-signed APK: 9,686,416 bytes, SHA-256 `0F3B62640F0DC08C8DE3CFDF60FE6F2678E6EAEED5A889B1217A5A91D11889F0`.
- Test signing used the local Android Debug certificate only; `apksigner` verified v2/v3 and `zipalign` verification succeeded.

No APK was installed or launched on a device/emulator; Android runtime, permissions, visual and store-signing acceptance remain NOT RUN.

Verification: Rust fmt, clippy `-D warnings`, and 43 library tests PASS.

## V3 Q16 assistant error-state hardening — 2026-12-13

The Overview assistant now exposes IPC/evidence read failures through an accessible alert instead of silently clearing the response. Successful read-only responses and safe navigation behavior are unchanged.

Verification: frontend lint, 32 tests across 11 files, production build (33 modules), and `git diff --check` PASS.
- Q38 transaction path validation hardening: cleanup plans and quarantine manifests now share fail-closed relative-path validation for drive-qualified paths, dot components, NUL/control characters, empty components and oversized paths. Rust fmt/check/clippy and 45 library tests PASS; frontend lint, 39 tests, build and diff check PASS. No executor or filesystem mutation was added.
- Q39 assistant UX: Overview now exposes four bilingual allowlisted read-only suggested questions that populate the assistant input without auto-execution. Frontend lint, 40 tests across 12 files, production build and diff check PASS. No shell, mutation or permission path was added.
- Q40 async lifecycle hardening: Application Center and Battery Center now ignore late success/error/finally updates after their view unmounts, matching existing stale-response protection in Resources, Processes and Diagnostics. Frontend lint, 40 tests across 12 files, production build and diff check PASS.
- Q41 policy preview path hardening: `create_cleanup_preview` now applies the same fail-closed relative-path contract as transaction/restore validation, including Windows drive paths, dot components, NUL/control characters and oversized paths. Rust fmt/check/clippy and 45 library tests PASS; no mutation executor was added.
- Latest candidate artifact refresh: source `46570fa` rebuilt Windows EXE/MSI/NSIS and Android ARM64 APKs outside Git at `D:\MilanTools\artifacts\working-tree-46570fa\`. EXE 5,276,160 bytes SHA-256 `28F857577E9961A4FBA69E98B5C8C6B871F3F24EEDD2C2D69BC2FBBCE2D62BDF`; MSI 2,502,656 bytes SHA-256 `1D03005DD93EE2298FFA02D9D1F5EBB76016A4178B1A6CA03249D13710437D30`; NSIS 1,719,953 bytes SHA-256 `2ADB43D369EA77E79855D8F3ED497312A932C0ABB1C2E2A6C56F3FC63033666D`; unsigned ARM64 APK 9,625,317 bytes SHA-256 `3E7C753161EFFA94EEA262810CBD940137A1719E249EDCE51B3D7E434335C4D7`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `F48BC8F1B7E10327A5B6B18CA8F5549FAD65E0B8380B2B0F25F0FB0F5E0E7540`. `apksigner` v2/v3 and `zipalign` PASS; no installer/APK execution.
- Q43 safety maintainability: extracted one shared `path_policy` validator used by Phase 3 previews and transaction/restore models, preventing policy drift. Rust fmt/check/clippy and 46 library tests PASS; no behavior weakening or mutation path was introduced.
- Latest exact-source artifact refresh: source `4366fb4` rebuilt Windows EXE/MSI/NSIS and Android ARM64 APKs at `D:\MilanTools\artifacts\working-tree-4366fb4\`. EXE 5,276,160 bytes SHA-256 `8B4E3519E0CBD6C92DE627E7886726F475E094F29FDFAFECF0A1D4569768987F`; MSI 2,502,656 bytes SHA-256 `C1698B7C9C8526EA760D3FDF4EA398FE8347B53ED2D9573EC27F130A1848BA63`; NSIS 1,720,183 bytes SHA-256 `19E4A0EDEDEEFF5AD61CEF86C025F9097B79F63851C6F51CC1F6EC61755939F1`; unsigned ARM64 APK 9,625,317 bytes SHA-256 `2428EE21F567759B14CEC6A55D423E636B41D666DB188D6E2D511C3DA14730B0`; Android Debug test-signed APK 9,686,416 bytes SHA-256 `7F3BD081AE6A15C3ABB3CAD24F15B13C99EE8F8859750CA988522B0724FF263C`. `apksigner` v2/v3 and `zipalign` PASS; no installer/APK execution.
- Q45 policy request hardening: preview creation now rejects empty candidate sets and duplicate/empty candidate or target IDs; approval validation rejects duplicate/empty ID lists before set comparison, closing duplicate-request acceptance. Rust fmt/check/clippy and 47 library tests PASS; no mutation executor was added.
- Latest exact-source artifact refresh: source `e6e0c1e` rebuilt Windows EXE/MSI/NSIS and Android ARM64 APKs at `D:\MilanTools\artifacts\working-tree-e6e0c1e\`. EXE 5,278,208 bytes SHA-256 `EAECE65D2C9C4A8D1A2FC1B09730FE1531C9FD07E068FF9B5160145915D7E918`; MSI 2,502,656 bytes SHA-256 `D494C96F3DE5C87767B215F1E645C9B3CD91B0F6BDCA1F4CC62EAA863DD02F9C`; NSIS 1,720,625 bytes SHA-256 `1A5406D59EB50A203FC74C88ACDC988B5A9E3530BDF10A3CEE56CF7C0BF0156C`; unsigned ARM64 APK 9,627,957 bytes SHA-256 `A60880137AE193A4FA0C2177279C1B3DC43B3BE11A4C9A893B253FB51C101EC6`; Android Debug test-signed APK 9,690,512 bytes SHA-256 `30C01F939EB941BDD09793DDB8697E4E5E4D9E03A9224EC2B65873DC56E7BECF`. `apksigner` v2/v3 and `zipalign` PASS; no installer/APK execution.
- Q47 settings history control: added a two-step bilingual Settings action that clears only Milan's app-owned aggregate snapshot history. Native clearing uses atomic replacement with `[]`; no user-file or cleanup mutation path is exposed. Rust 47 tests, frontend lint, 40 tests, build and diff check PASS.
- Latest exact-source artifact refresh: source `790cbb5` rebuilt Windows EXE/MSI/NSIS and Android ARM64 APKs at `D:\MilanTools\artifacts\working-tree-790cbb5\`. EXE 5,279,744 bytes SHA-256 `B628F0DBF81F28D50BEC235CFBAEB75212C2EC732D5611191A90144D6FF14155`; MSI 2,502,656 bytes SHA-256 `5B1969661135374E1C11F082EED868F5ACC8473A4CAA3ABBE5D944460057D155`; NSIS 1,721,794 bytes SHA-256 `2FB1284E240AE2678B8903ADEA4D152776254B8BBD60CE9DDAD402A81B71691A`; unsigned ARM64 APK 9,629,557 bytes SHA-256 `71C5952E08A11B6DE374588F65888B4C0F1ECEC0CD39F8BEA2684E161A562D8C`; Android Debug test-signed APK 9,690,512 bytes SHA-256 `DE31F29F45660D9FC573BC2AFA290248C8A8A446654AB6C01F18FCDE5DD4EF02`. `apksigner` v2/v3 and `zipalign` PASS; no installer/APK execution.
- Q49 CI correction: run #81 exposed a stale Settings assertion after the intentional user-file/app-owned-history wording change. Updated the regression test; local `npm run lint`, `npm test` (40 tests), build and diff check PASS. No production behavior change beyond the already verified history-control feature.
- Q50 backend authorization: app-owned history clearing now requires the exact typed action ID and confirmation token in the backend policy allowlist; malformed/unknown IPC requests fail closed. Rust 48 tests, frontend lint, 40 tests, build and diff check PASS.
 - Q76 CI action-runtime verification: fresh run `49084129674` for source `6414166` completed successfully after upgrading deprecated Node20-based action majors. Windows checks and Android static checks passed, including the ARM64 release APK build. No APK installation or runtime acceptance is claimed.
- Q77 Resource polling lifecycle refinement: Refresh now reflects the in-flight request and disables duplicate manual polling while preserving unmount-safe response handling. Frontend lint, 42 tests across 12 files, build and diff check PASS; no IPC, permission or mutation change.
- Q78 Overview polling lifecycle hardening: app-shell snapshot polling now rejects overlapping, stale and disposed responses with sequence/lifecycle validation; regression coverage added. Frontend lint, 43 tests across 12 files, build and diff check PASS; no IPC, permission or mutation change.
- Q79 stable checkpoint verification: source `39a3ed4` passed Rust fmt/check/clippy/tests (48 library tests), launcher regression, and independent Windows confinement harness (`1` isolated junction pass; `7` regular pass, `1` intentional ignore). A concurrent first harness run hit transient Windows sharing violation code 32; the isolated rerun passed and no source defect was reproduced.
- Q80 Android battery metric validation: Android battery percentages now fail closed for invalid level/scale broadcasts; valid and invalid normalization are regression-tested. Rust fmt/clippy and focused test PASS; no permission or bridge change.
- Q81 Snapshot comparison evidence UX: Storage Analyzer now localizes typed reasons for fail-closed snapshot comparisons instead of silently hiding unavailable deltas. Frontend lint, 44 tests across 12 files, build and diff check PASS; no persistence or IPC change.
- Q82 full native regression: current source `cargo test --locked` passed 49 library tests plus confinement `7 passed, 1 ignored`; doc tests had no cases. Battery validation is covered; no runtime/device acceptance claimed.
- Q83 dependency and Android static verification: `npm audit --audit-level=moderate` found 0 vulnerabilities and current-source Android ARM64 `cargo check --locked` passed. No APK deployment or runtime acceptance.
- Q84 exact-source native artifacts: source `c0ffc8c` built EXE/MSI/NSIS and ARM64 unsigned/debug-signed APKs outside Git under `D:\MilanTools\artifacts\working-tree-c0ffc8c\`; hashes and sizes are recorded in `PROJECT_STATUS.md`. `apksigner` v2/v3 and `zipalign` PASS; no execution or installation.
- Q85 CI verification: run `49086381319` for source `c0ffc8c` completed `Success` across Windows and Android static jobs. Docs-only run `49088096222` was cancelled by same-branch concurrency; run `49088141760` for `7ad5952` remained in progress at audit time.
- Q86 bounded metadata duplicate candidates: scan results group same-positive-size entries under explicit memory/group limits and label them unverified; no content hashing, mutation or deletion. Rust 50 tests and frontend 45 tests pass; Android adapter defaults remain empty until equivalent evidence exists.
- Q87 Android warning cleanup: duplicate tracker is conditionally compiled for Windows/tests while shared Android schema remains empty-default; Android ARM64 cargo check and Windows fmt/clippy/tests pass without warnings.
- Q88 duplicate candidate Windows integration fixture: isolated traversal now verifies two same-size files produce one unverified metadata group and contents remain unchanged; targeted native test PASS.
