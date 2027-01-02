# Hồ sơ nghiệm thu native Milan

## Khởi chạy EXE bằng token kiểm chứng và đối soát XLSX · 2027-01-02

Windows #62 dùng EXE `8b19594` với token Medium, non-admin được kiểm trước khi chạy. Cả hai job ghi cửa sổ Milan, tiến trình WebView2 `158.0.4370.61` cùng session 2 và listener loopback gắn với WebView của Milan. Lượt kiểm dừng ở timeout HTTP khi lấy danh sách trang. Chưa có kết quả IPC, đối soát qua UI hoặc native editor. Lượt #64 thử lại trên đúng EXE đã xác minh, với các mốc TCP, HTTP, WebSocket và IPC riêng. [Windows #62](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53305778053) · [Biên nhận định danh](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/windows-identity/evidence/ai-lab-runtime.json) · [Biên nhận đối soát](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/windows-workbook-reconciliation/evidence/ai-lab-runtime.json)

CI #304 qua 94 frontend, 217 Rust thư viện, 8 tích hợp và 5 lượt Windows riêng. Hai hồi quy XLSX kiểm hợp khóa đa nguồn, hàng và giá trị thiếu, từ chối công thức trong cột chọn, từ chối khóa trùng, hủy, tạo tệp mới và đọc lại. MSI/NSIS #62 qua cài mới, nâng cấp từ gói thử và gỡ. EXE/MSI/NSIS và hai APK cùng `8b19594` đã kiểm SHA-256 trên D. Windows chưa ký Authenticode. Android ký thử v2/v3 và căn 16 KiB. [CI #304](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53305778144) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/windows-local-verification.json) · [Manifest Android](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/android-local-verification.json)

Launcher trên D ghim EXE `8b19594`. Host còn `223.731.712` byte trên C ở preflight, nên DOC-04 dừng trước chạy. Catalog gốc ghi một BLOCKED và 149 NOT_RUN, gồm toàn bộ 60 ca acceptance. [Launcher preview](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/windows-packages/Start-Milan-Preview.ps1) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/8b19594-verified/native-score/score.json)

Lượt #64 thấy 10/10 kết nối TCP thành công vào listener IPv4 do WebView2 sở hữu, 0 phản hồi `/json/list`. Ca đối soát của #64 và hai ca #65 trên Windows 2022 ghi `0xC0000409` khi EXE thoát. Mã fast-fail cần thông tin thêm để quy ra nguyên nhân cụ thể. Windows #66 tái hiện bên ngoài Milan bằng WinForms, dùng SDK Microsoft 1.0.2792.45 và cùng chính sách token. Cả WebView2 158 trên build 26100 lẫn WebView2 131 trên build 20348 tạo được môi trường, rồi `EnsureCoreWebView2Async` trả `0x80010108` (`RPC_E_DISCONNECTED`) trước điều hướng HTML cục bộ. Workflow #66 qua thu bằng chứng và ghi mã lỗi của cả hai control. [TCP #64](D:/MilanTools/artifacts/critical-recovery/2178f36-runtime/windows-identity/evidence/ai-lab-runtime.json) · [Thoát #65](D:/MilanTools/artifacts/critical-recovery/b2a9097-runtime/identity/evidence/runtime-launch.json) · [Đối chứng #66](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53308003379) · [Mã COM RPC](https://learn.microsoft.com/en-us/windows/win32/com/com-error-codes-3)

Android #29 dùng AOSP API 35 x86_64 và gói `8b19594` từ CI #304. APK tải về khớp digest và oracle Overview giữ nguyên. Cả 20 mẫu không tạo chuỗi Home ổn định. Ảnh đã quan sát và window focus đều ghi ANR System UI trước khi cài. [Android #29](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53306046076) · [Readiness](D:/MilanTools/artifacts/critical-recovery/cb89d0c-android/hosted/evidence/guest-readiness.txt) · [Ảnh trước cài](D:/MilanTools/artifacts/critical-recovery/cb89d0c-android/hosted/evidence/guest-home-not-ready.png)

## Hai ABI Android và hai danh mục nghiên cứu · 2027-01-02

CI #300 trên `68c1cad` dựng `arm64-v8a` và `x86_64` độc lập, giữ APK ARM64 làm gói thử thiết bị. Manifest và APK trên D khớp SHA-256. Kiểm lại trên Windows xác minh căn 16 KiB và mỗi APK có đúng `libmilan_lib.so` theo ABI. Emulator #26 cài APK x86_64 trên AOSP API 34 Intel, mở Activity và hiện Tổng quan với RAM. Trước cài đã ghi ANR Bluetooth, Bluetooth crash và ANR System UI. Ảnh cuối quan sát được Tổng quan dưới hộp thoại ANR của tiến trình `system`. Job thất bại ở điều kiện đầy đủ của Overview và thiếu hậu kiểm Activity diagnostic. Guest còn khởi chạy các service `BootCompletedReceiver` sau lúc cài. `d0468ea` chờ Home mở khóa, foreground ổn định và không có ANR mới qua ba lần lấy mẫu trước khi cài. Android vật lý vẫn hoãn. [CI #300](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281608557) · [Emulator #26](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281608558) · [Log trước cài](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/android-emulator-aosp/evidence/guest-before-install-events.txt) · [Ảnh cuối](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/android-emulator-aosp/evidence/guest-final.png)

Lượt nghiên cứu #20 chạy backend thật trên Windows hosted. Cả ba lựa chọn xác minh Wikipedia và Crossref qua API được cấp, tạo báo cáo Markdown trong thư mục fixture và đọc lại đúng byte. Giao diện chọn điều kiện được build trong cùng SHA. Chưa có lượt người dùng thao tác qua giao diện Tauri cho ca này. [Kết quả #20](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281637846) · [Bảng thời gian](AUTONOMOUS_AGENT_BENCHMARK.md)

Windows #53 qua vòng đời bộ cài thử với MSI và NSIS, gồm cài mới, nâng cấp bằng gói baseline cùng payload và gỡ, giữ dữ liệu mẫu. Probe #54 tìm được trường hợp chính xác trả `0xC0000142` trước khi vào entry point của chương trình C thử. Source `69eeabb` sửa riêng cách tạo tiến trình console thử và bỏ chỉnh ACL. [Vòng đời #53](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281608560) · [Probe #54](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53281635326) · [Điều kiện còn thiếu](AUTONOMOUS_AGENT_BLOCKERS.md)

Gói và launcher của `68c1cad` đã đối chiếu SHA-256 trên D. Launcher preview giữ profile cô lập trên D, launcher DOC-04 giữ yêu cầu chọn cửa sổ nguồn, duyệt thẻ và chọn đường dẫn TXT. Lúc 17:10:31, C còn `502.157.312` byte nên preflight ghi `CReserve` trước tác động. Bộ chấm catalog gốc ghi 0/150 ca chạy, một BLOCKED và 149 NOT_RUN. [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/windows-packages/evidence/windows-packages.json) · [Manifest ARM64](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/android-arm64/evidence/android-package.json) · [Launcher preview](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/windows-packages/Start-Milan-Preview.ps1) · [Launcher DOC-04](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/windows-packages/Start-Editor-Acceptance.ps1) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/68c1cad-native-evidence/native-score/score.json)

`d0468ea` qua Windows #57 và CI #301. Mã sản phẩm giống `68c1cad`; thay đổi sau đó thuộc bộ thử Windows và Android. EXE/MSI/NSIS và Android ARM64/x86_64 cùng SHA này đã được tải và kiểm byte, SHA-256 trên D. Android có ký thử v2/v3 và căn 16 KiB. Ba gói Windows chưa ký Authenticode. Launcher mới ghim EXE đúng SHA và giữ dự trữ DriveGuard. Lúc 17:33:28 host còn `509.259.776` byte trên C nên DOC-04 tiếp tục BLOCKED trước thực thi. [CI #301](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53284095241) · [Windows #57](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53284194060) · [Kiểm Windows](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/windows-local-verification.json) · [Kiểm Android](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/android-local-verification.json) · [Launcher DOC-04](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/windows-packages/Start-Editor-Acceptance.ps1) · [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/native-score/score.json)

Đối chiếu 667 mục trong từng APK theo ABI với bản `68c1cad` xác nhận khác biệt duy nhất bên trong ZIP là mục chữ ký thử `META-INF/MILAN-FI.RSA`. Runtime được ghi theo APK thực sự cài ở từng lượt. [So nội dung APK](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/apk-entry-comparison.json)

Emulator #27 xác minh ảnh AOSP gốc và ABI, guest báo `RUNNING_UNLOCKED` cùng launcher đang resumed. Trong 20 mẫu, giá trị cao nhất của bộ đếm ổn định là 1 trên 3 mẫu liên tiếp cần thiết. Các mẫu cuối ghi `mCurrentFocus=Application Not Responding: system`. Ảnh cuối hiện đúng dialog trên Home trước cài Milan. Windows #58 chạy được worker Medium trong `WinSta0\Default`, ghi đến `runIdentityHarness` rồi kết thúc với mã thoát của harness rỗng và không có `ai-lab-runtime.json`. Mã Windows và Android trong các gói bàn giao cùng `d0468ea`. Biên nhận #58 thuộc bộ thử `dc5ad43`. [Ảnh AOSP trước cài](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/android-emulator-aosp/evidence/guest-home-not-ready.png) · [Dấu vết AOSP](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/android-emulator-27-verification.json) · [Biên nhận Windows](D:/MilanTools/artifacts/critical-recovery/dc5ad43-runtime/hosted/evidence/runtime-launch.json)

## Điều phối theo bằng chứng · 2027-01-02

Source gói `2a9a86c6fe6720f1ce032fb29e6e963b76dcd25d` qua CI #298, vòng đời Windows #51 và ký thử APK ARM64 v2/v3 căn 16 KiB. Cả bốn gói được tải về D và xác minh lại SHA-256 theo manifest. Hai launcher ghim EXE mới và đều dừng ở preflight CReserve trước khi khởi tạo profile hoặc tiến trình. Runner bộ cài xác minh cài mới, nâng cấp từ gói fixture cùng payload và gỡ. Job Windows packaged runtime và editor ghi skipped. [CI #298](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53194448623) · [Windows #51](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53194466587) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/2a9a86c-windows-hosted/packages/windows-packages.json) · [Manifest Android](D:/MilanTools/artifacts/critical-recovery/2a9a86c-android-static/package/android-package.json) · [Launcher](D:/MilanTools/artifacts/critical-recovery/2a9a86c-windows-hosted/preview-preflight.json)

Phép #17 ở source test-only `1502577` gọi luồng tra cứu sản phẩm bằng chủ đề công khai “graph neural networks”. Qwen3-1.7B Q8_0 chạy thật. Milan tìm ở Wikipedia và Crossref, đọc ba revision Wikipedia, đóng báo cáo Markdown sau năm yêu cầu và tạo mới tệp 3.297 byte. Harness đọc lại chính xác đầu ra, gồm ba liên kết và tên chủ đề. Nội dung được lưu trong thư mục fixture trên runner. Phép thử đi qua API thật và bộ ghi báo cáo. UI Tauri, ứng dụng trình duyệt và việc kết hợp nguồn độc lập vẫn chưa nghiệm thu ở luồng này. [Lượt #17](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53195172544) · [Biên nhận năm bước và SHA-256 tệp](D:/MilanTools/artifacts/critical-recovery/1502577-live-public-research.json)

Bảng điểm catalog gốc giữ `DOC-04` BLOCKED trước hiệu ứng, 149 NOT_RUN và 60/60 acceptance NOT_RUN. Luồng Win32 trong CI chỉ đọc, chỉnh sửa và kiểm trên cửa sổ thử được cấp. Lỗi deny-only `0xC0000142` của lượt cũ không được chạy lại. [Bảng điểm](D:/MilanTools/artifacts/critical-recovery/2a9a86c-native-acceptance/score.json) · [Biên nhận DOC-04](D:/MilanTools/artifacts/critical-recovery/2a9a86c-native-acceptance/receipt.json)

Hai lượt Android API 34 trên macOS Intel cài đúng APK `2a9a86c` qua ARM bridge và mở MainActivity. Guest chuẩn có 3.072 MiB và hai lõi. Guest thử tăng tài nguyên có 4.096 MiB và ba lõi. Log chuẩn ghi ANR của System UI trước khi cài. Log guest tăng tài nguyên ghi thêm ANR của tiến trình `system` trong giai đoạn này. Cả hai ảnh cuối đã quan sát đều hiện Tổng quan và đồ thị RAM dưới hộp thoại “Bluetooth keeps stopping”. Cả hai job thất bại ở oracle Overview vì thiếu xác minh đầy đủ. Lần đầu của job chuẩn còn gặp lỗi kết nối GitHub trước tải APK, lần thử lại đã vượt qua bước đó. [Chuẩn, lần 2](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53194448540/attempts/2) · [Tăng tài nguyên](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53194466598)

Bằng chứng trước cài xác nhận các ANR đã xuất hiện trong guest trước khi có Milan. Tăng CPU và RAM chưa đủ để nghiệm thu trên ảnh này. Linux chuẩn ở lượt trước dừng do quyền `/dev/kvm`. Android vật lý vẫn hoãn với ADB không có thiết bị. [Sự kiện trước cài, chuẩn](D:/MilanTools/artifacts/critical-recovery/android-emulator-53194448540-standard/evidence/guest-before-install-events.txt) · [Sự kiện trước cài, tăng tài nguyên](D:/MilanTools/artifacts/critical-recovery/android-emulator-53194466598-more-resources/evidence/guest-before-install-events.txt) · [Ảnh chuẩn](D:/MilanTools/artifacts/critical-recovery/android-emulator-53194448540-standard/evidence/guest-final.png) · [Ảnh tăng tài nguyên](D:/MilanTools/artifacts/critical-recovery/android-emulator-53194466598-more-resources/evidence/guest-final.png)

Source gói mới nhất `44845bc` qua CI #299 và vòng đời MSI/NSIS #52. Android ARM64 qua kiểm tĩnh cùng SHA. So 693 mục trong APK mới và APK đã cài trên emulator, mục khác duy nhất là `META-INF/MILAN-FI.RSA` chứa chữ ký thử. Các ảnh runtime tiếp tục ghi đúng SHA APK đã cài. Windows `DOC-04` trên source mới dừng ở dự trữ C và cả hai launcher ghim EXE mới đều dừng trước khi chạy. [CI #299](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53197200317) · [Windows #52](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53197229736) · [So nội dung APK](D:/MilanTools/artifacts/critical-recovery/44845bc-android-payload-comparison.json) · [Bảng điểm native mới](D:/MilanTools/artifacts/critical-recovery/44845bc-native-acceptance/score.json)

## Bộ lập kế hoạch dùng chung và báo cáo có nguồn · 2027-01-02

CI #296 trên `b46e255d58e251b734742f2e649dcae449f753bb` chạy test mở lại DOCX từ một TXT hợp lệ và một CSV lỗi. DOCX có đoạn trích `40 triệu` và trạng thái nguồn lỗi. Ca Windows riêng qua hai cửa sổ Win32 của fixture, chọn đích dự phòng sau khi đích cũ đóng và đọc kiểm lại tệp. Tauri tương tác trên host vẫn dừng ở DriveGuard trước khi mở EXE hoặc model. [CI #296](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53187300095) · [Biên nhận native](D:/MilanTools/artifacts/critical-recovery/b46e255-native-acceptance/receipt.json)

Windows #50 cùng source qua cài mới, nâng cấp từ gói fixture cùng payload và gỡ MSI/NSIS. Dữ liệu ứng dụng mẫu được giữ. Job packaged runtime, native editor và desktop probe ghi skipped. APK ARM64 cùng SHA qua build, ký thử v2/v3 và căn 16 KiB. [Windows #50](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53187320972) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/b46e255-windows-hosted/packages/windows-packages.json) · [Manifest Android](D:/MilanTools/artifacts/critical-recovery/b46e255-android-static/package/android-package.json)

Emulator Linux #23 dừng ở phép kiểm quyền đọc và ghi `/dev/kvm`, trước khi mở guest hoặc cài APK. Thiết bị Android ARM64 vật lý tiếp tục hoãn theo yêu cầu. [Emulator #23](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53187725380) · [Log](D:/MilanTools/artifacts/critical-recovery/android-emulator-53187725380-linux.log)

Emulator Intel #22 API 34 khởi động guest x86_64, xác minh APK đúng SHA, cài qua `libndk_translation.so` và mở MainActivity. Ảnh đầu đã có hộp thoại “Process system isn't responding”. Ảnh cuối đã quan sát cho thấy Tổng quan, Dữ liệu hiện tại, Bộ nhớ trong và đồ thị RAM phía sau cùng hộp thoại. Event log ghi ANR của Google Search, Android System Intelligence, Phone và Google Play Services. Log tiến trình Milan ghi SELinux từ chối `/proc/stat`, chưa xác định quan hệ nhân quả với ANR của guest. Job thất bại ở điều kiện quan sát đầy đủ Overview và thiếu XML chẩn đoán. [Emulator #22](https://github.com/VuHoHaiTrieu/Milan/actions/runs/53187357453) · [Ảnh đầu](D:/MilanTools/artifacts/critical-recovery/android-emulator-53187357453/evidence/guest-first-milan-foreground.png) · [Ảnh cuối](D:/MilanTools/artifacts/critical-recovery/android-emulator-53187357453/evidence/guest-final.png) · [Sự kiện guest](D:/MilanTools/artifacts/critical-recovery/android-emulator-53187357453/evidence/guest-events.txt)

## Tìm tệp từ Auto và kiểm định danh Notepad · 2026-12-31

Ca Windows từ câu yêu cầu tìm PDF đến `run_windows` kiểm kích thước theo biên nghiêm ngặt, sắp theo tên và bỏ nguồn ngoài thư mục thử. Test React kiểm hiển thị bộ lọc VI/EN như văn bản. Hai kết quả thuộc fixture. Giao diện Tauri mới chưa được thao tác trên host vì guard C. [Hồ sơ CI sản phẩm](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52967749339) · [Bảng điểm native](D:/MilanTools/artifacts/critical-recovery/1715148-native-acceptance/score.json)

Windows #49 tạo EXE/MSI/NSIS nguồn sản phẩm `1e62516`. Vòng đời cài mới, nâng cấp từ bản fixture cùng payload và gỡ đều đạt, giữ dữ liệu mẫu. Các gói chưa ký đã đối chiếu byte và SHA-256. APK ARM64 cùng nguồn qua kiểm tĩnh và ký thử v2/v3, căn 16 KiB. Emulator và thiết bị thật chưa có phép chạy cùng SHA. [Windows #49](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52967773001) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/1e62516-windows-hosted/packages/windows-packages.json) · [Manifest Android](D:/MilanTools/artifacts/critical-recovery/1e62516-android-static/package/android-package.json)

Lệnh xác minh catalog dùng `signtool verify /a /hash SHA256 /pa /tw /v`. Catalog Microsoft và timestamp ngày 04/09/2026 qua chính sách ký Windows; phép kiểm chung ở thời điểm hiện tại báo quá hạn vì ngày xác minh đã sau hạn chứng thư. Không thêm hồ sơ editor. Preview và lối tắt DOC-04 giữ profile D. Kiểm launcher về đúng lỗi CReserve trước khi tạo profile hay mở EXE. [Biên nhận catalog](D:/MilanTools/artifacts/critical-recovery/maximum-notepad-sha256-catalog.json) · [Kiểm launcher](D:/MilanTools/artifacts/critical-recovery/1e62516-windows-hosted/preview-preflight.json)

CI #294 xác minh Windows với `1715148`, thay đổi riêng thứ tự dựng hard link trong fixture. Sau khi alias tồn tại và scope được ghim, thao tác tạo mới trả `report_already_exists` và tệp ngoài fixture đích giữ nguyên byte. Bộ cài vẫn dùng source sản phẩm `1e62516`. [Log Windows #294](D:/MilanTools/artifacts/critical-recovery/ci294-maximum-windows.log)


## Kiểm fixture pilot và preflight Tauri · 2026-12-31

Windows CI #288 ở `dd5c288` qua phép thử hai cửa sổ tiến trình con, thư mục được cấp và một tệp mới. Rust kiểm UIA và xác minh lại qua Win32, cùng fixture kiểm byte và giá trị SHA-256 dự kiến. Các ca bị từ chối gồm sai cửa sổ, thư mục ngoài, thoát đường dẫn, quá 1 MiB, điều kiện trước ghi đã đổi, mở lại Stop, hết hạn/hết bước và ghi đè. Pilot hiện chưa có IPC trong Tauri production. [Test pilot](../src-tauri/src/assistant/effects/task_scope.rs) · [Lượt Windows CI](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52929114199)

Ở `DOC-04`, guard dừng khởi chạy Tauri, Notepad và model tại host. Harness `--desktop-editor-manual` có mã chuẩn bị cửa sổ nguồn và kiểm độc lập UIA/Win32 cùng byte. Chưa có receipt tác động trên Tauri của SHA này. Runner lifecycle được tách khỏi phép thử tương tác tài khoản thường. Android APK ARM64 của SHA này đã kiểm tĩnh. Lượt emulator đã có gần nhất mang dữ liệu từ source cũ và gặp lỗi ANR hệ thống. Android physical đang hoãn. [Preflight](D:/MilanTools/artifacts/critical-recovery/dd5c288-native-acceptance/receipt.json) · [Android static](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52929114199)

`d461ca4` qua hai hồi quy mới về giữ đích và yêu cầu đủ hai nguồn trong CI #289. Windows #47 xác minh cùng SHA cho vòng đời MSI và NSIS, bao gồm nâng cấp từ fixture `0.0.1` dùng cùng payload. Windows EXE dùng cho nghiệm thu có SHA-256 `E2B29363A20682FD9538E9B84849ED930C0BEBC93479B4D36DC8370C4EB85F79`. Shortcut dùng profile trên D và guard C tối thiểu 5 GiB. `DOC-04` tiếp tục BLOCKED ở preflight của source này. [Windows #47](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52930737065) · [Preflight `d461ca4`](D:/MilanTools/artifacts/critical-recovery/d461ca4-native-acceptance/receipt.json)

## Registry ghép nội dung desktop · 2026-12-31

`44aa47c` nối registry thu thập, bỏ và ghép tối đa hai nhãn đã quan sát vào Tauri Auto. Preview vẫn qua Task Registry của Ghi chú tạm hoặc Notepad đã xác minh. Khi sắp tạo preview, adapter đọc lại cửa sổ và làm mất hiệu lực nhãn từ phiên bản cũ. Không có phiên EXE desktop ghi ở mốc này vì guard C. Phép thăm dò runner #41 vẫn là bằng chứng môi trường, không chạy lại cấu hình thất bại. [Kiểm toán](GENERAL_COMPUTER_INTELLIGENCE.md) · [Biên nhận `DOC-04`](D:/MilanTools/artifacts/critical-recovery/44aa47c-native-acceptance/receipt.json)

Windows CI #286 và vòng đời Windows #45 qua đúng SHA. EXE `0.2.0` chưa ký, hash `552daee661654afe2cb745dd62d02cc131a873fdf13e46ac34db7f2b361bcfd5`. Bộ cài kiểm ba pha trong runner và giữ app data thử, còn packaged runtime và native editor ghi `skipped`. Shortcut đang ghim hash EXE và kiểm 5 GiB trên mỗi ổ. [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/44aa47c-windows-hosted/packages/windows-packages.json) · [Shortcut có DriveGuard](<D:/MilanTools/Milan - Verify Notepad Draft.lnk>)

Android static của `44aa47c` tạo APK ARM64 ký thử v2/v3, căn 16 KiB và hash `cec894ba70ea08e8fba1671b6116701a9594bffd4a2bf5287ad9c0261232320b`. SHA này chưa chạy emulator và Android vật lý vẫn hoãn. [APK](D:/MilanTools/artifacts/critical-recovery/44aa47c-android-static/package/milan-arm64-test-signed.apk) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-44aa47c.json)

## Tauri Auto và Notepad · 2026-12-31

`403b94e` có luồng chuyển nhãn UIA sang một tài liệu trống trong Notepad đã xác minh, một xác nhận ở foreground trước khi tác động và quyền riêng qua picker để lưu TXT mới. Ca `--desktop-editor-manual` tạo cửa sổ nguồn tổng hợp và chờ người dùng chọn nguồn, duyệt ghi và chọn tệp. Milan tự quyết định thao tác. Harness chỉ quan sát kết quả và hậu kiểm cửa sổ Notepad cùng byte tệp. [Mã harness](../scripts/Test-MilanAILab.mjs) · [Biên nhận preflight](D:/MilanTools/artifacts/critical-recovery/403b94e-native-acceptance/receipt.json)

Windows #41 xác minh preflight khác ảnh Windows 2022. Token đã loại quyền Administrators gặp `0xC0000142` ngay với chương trình đo. Notepad ký Microsoft có SHA-256 khác hồ sơ đã duyệt. Ổ C trên host dưới ngưỡng 5 GiB. Ca editor đầu cuối `BLOCKED` trước khi mở Milan. [Probe #41](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52820165211) · [Kết quả](D:/MilanTools/artifacts/critical-recovery/86fb65a-desktop-probe-2022/evidence/desktop-probe.json)

Windows của CI #283 qua 93 frontend, 202 Rust thư viện, 8 tích hợp và 4 ca native fixture chạy riêng. Fixture UIA mới kiểm chặn nhiều Edit trực tiếp, chọn đúng Edit duy nhất và hậu kiểm Win32 phân biệt dòng chính xác với tiền tố. Windows #42 qua cài mới, nâng cấp fixture và gỡ cho cả MSI và NSIS, giữ app data mẫu. Nâng cấp dùng baseline `0.0.1` chung payload. Các job packaged runtime và native editor ghi `skipped`. EXE Windows `0.2.0` chưa ký, hash `e5e462f0c6659c2741d5f73ca1bba1052a8c1efa28ef01b9ab3b8d999da17a93`. [CI #283](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52821086687) · [Windows #42](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52821124905) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/403b94e-windows-hosted/packages/windows-packages.json)

Khi C và D đều trống ít nhất 5 GiB, shortcut editor chạy EXE ghim hash dưới DriveGuard. Mở Trợ lý → Auto, bật model cục bộ, chọn cửa sổ tổng hợp được ghi trong biên nhận của harness, rồi nhập “Chép nhãn nút đang bật trong cửa sổ đã chọn vào một tài liệu Notepad mới rồi lưu một bản TXT.” Duyệt nội dung thẻ, sau đó dùng nút Lưu dòng đã xác minh thành TXT và chọn đúng đường dẫn thử. Đóng tài liệu Notepad thử sau khi kiểm xong. [Shortcut editor](<D:/MilanTools/Milan - Verify Notepad Draft.lnk>)

Android static của cùng SHA qua CI #283. APK ARM64 `0.2.0` ký thử v2/v3, căn 16 KiB, hash `b47f3a8c0207aa79a7321406e5fee35b5aeec414924345e9d270307ca0b8b58f`. Chưa chạy trên emulator ở SHA này. Emulator #21 ở `20ee3ac` cho thấy một phần Tổng quan trước guest ANR. Android vật lý vẫn hoãn. [APK](D:/MilanTools/artifacts/critical-recovery/403b94e-android-static/package/milan-arm64-test-signed.apk) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-403b94e.json)

## Quyết định model và hiệu ứng Win32 thử — 2026-12-31

CI #280 kiểm `605daee5814dfa1146ea3c744f42e34cd4ec3a04`. Windows đạt 93 frontend, 202 Rust thư viện, 8 tích hợp và bốn ca Windows chạy riêng. Một ca chạy hai tác vụ với bộ chọn tham chiếu. Workflow model #4 chạy thêm hai Qwen trên chính cấu hình ca đó. Qwen 4B hoàn tất 2/2, gồm ca chọn lại đích sau khi cửa sổ chính biến mất. Qwen 1.5B dừng trước khi lưu ở cả hai ca. Oracle vẫn đối chiếu nội dung Win32, tệp mới, cửa sổ ngoài quyền và tín hiệu hoàn tất. Tauri desktop của EXE này cần ca xác nhận foreground bằng tài khoản thường. [CI #280](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799309065) · [Workflow model #4](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799308947) · [Biên nhận model](D:/MilanTools/artifacts/critical-recovery/605daee-model-effects.json)

Windows #39 cùng SHA qua cài mới, nâng cấp và gỡ MSI/NSIS trên runner cô lập, giữ dữ liệu thử. Gói baseline `0.0.1` dùng cùng payload với gói `0.2.0`. Job packaged runtime, desktop probe và native editor đều `skipped` trong lượt này. EXE, MSI và NSIS đã khớp SHA-256 và đều chưa ký Authenticode. [Windows #39](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52799354335) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/605daee-windows-hosted/packages/windows-packages.json) · [Checkpoint](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-605daee.json)

Android static cùng SHA tạo APK ARM64 ký thử v2/v3, căn chỉnh 16 KiB. Chưa chạy APK này trong emulator. Lượt runtime gần nhất là emulator #21 ở mã cũ `20ee3ac` và chỉ quan sát được một phần Tổng quan do guest ANR. Nghiệm thu thiết bị ARM64 vật lý đang hoãn theo yêu cầu. Tập 150 ca native đầu cuối tiếp tục ghi `NOT_RUN`. [Manifest APK](D:/MilanTools/artifacts/critical-recovery/605daee-android-static/package/android-package.json) · [Kết quả native theo SHA](D:/MilanTools/artifacts/critical-recovery/605daee-native-benchmark-unrun.json) · [Emulator #21](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52588205727)

## Hiệu ứng được xác minh trên hai tiến trình Win32 thử — 2026-12-30

CI #275 ở `225ad387a5a455c344e9824fc27d7e906baef106` chạy riêng ca `scoped_goal_recovers_a_closed_target_and_verifies_two_apps_and_file`. Adapter UIA đọc nguồn, chỉ cho chọn đích còn trong tập đầu vào, từ chối PID sai, giá trị cũ và Stop. Ca thử nhập vào editor của tiến trình con, kiểm độc lập qua `WM_GETTEXT`, ghi tệp mới và đọc lại byte. Dữ liệu tổng hợp, ứng dụng thử do test sở hữu, bộ chọn test xác định. Đường đọc trực tiếp không model được kiểm trên hai cửa sổ. Tauri trên desktop tài khoản thường vẫn `BLOCKED` vì ổ C. [CI #275](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52726452666) · [Log và biên nhận fixture](D:/MilanTools/artifacts/critical-recovery/ci275-effects-windows.log)

Windows #37 cùng SHA đạt vòng đời MSI/NSIS và giữ app data thử. Windows packaged runtime được `skipped`. Gói Android cùng SHA có xác minh static và chữ ký thử, chưa chạy trên emulator. [Windows #37](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52739138800) · [Checkpoint và manifest hiện vật](D:/MilanTools/artifacts/critical-recovery/verified-checkpoint-225ad38.json)

## Kiểm trạng thái UI trên tiến trình Win32 thử — 2026-12-30

CI #270 chạy riêng `native_edit_fixture_verifies_process_identity_and_text_readback` trên Windows với mã `20ee3ac9570427e9f3c890f8b314b63aa1d3980a` và báo `1 passed`. Tiến trình đích do test tạo. Ca này đọc trạng thái checkbox từ backend Milan qua UIA, kiểm giá trị trước và sau thao tác trên fixture, rồi so với `BM_GETCHECK` qua Win32. Ca nhận diện Notepad ký hệ thống cũng chạy riêng và báo `1 passed`. Phiên desktop Tauri mới trên host cần ổ C đạt guard 5 GiB. [Log Windows](D:/MilanTools/artifacts/critical-recovery/ci270-windows.log) · [CI #270](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52585688963)

Windows #34 đạt cài mới, nâng cấp, gỡ và giữ app data mẫu ở cả MSI và NSIS từ cùng SHA nguồn. Package cũ của fixture có số `0.0.1` và dùng cùng payload. Packaged runtime và native editor được `skipped` trong chế độ lifecycle. Ba gói trên D khớp SHA-256 và kích thước, phiên bản `0.2.0`, chưa có Authenticode. [Windows #34](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52586720246) · [Manifest Windows](D:/MilanTools/artifacts/critical-recovery/20ee3ac-windows-hosted/packages/windows-packages.json)

Android static cùng SHA tạo APK thử ARM64 căn 16 KiB, ký v2/v3. Emulator #21 API 35 Intel qua boot, cài đúng APK qua native bridge và mở `MainActivity`. Ảnh đầu hiện splash. Ảnh cuối SHA-256 `9e2910ffd921a39dbbeab973b6d9e820f5d7d05e2dcc90d892a5a7b46bfba25f` hiện Tổng quan, `Dữ liệu hiện tại`, Bộ nhớ trong và đồ thị RAM phía dưới hộp thoại guest `Process system isn't responding`. Kiểm UI Automation hết giờ bốn lần. Sự kiện guest có ANR `system` đang thực thi `WriteFallbackSettingsFilesJobService`, GMS, bàn phím và Phone. Log riêng PID Milan ghi từ chối `/proc/stat` 98 lần, không thấy chữ ký fatal/app JNI trong cửa sổ log đã giữ. Chưa có quan hệ nhân quả giữa các từ chối này và ANR hệ thống. Lượt `failure`, chưa có XML chẩn đoán. Thiết bị Android ARM64 vật lý đang hoãn. [Kết quả emulator #21](https://github.com/VuHoHaiTrieu/Milan/actions/runs/52588205727) · [Ảnh splash](D:/MilanTools/artifacts/critical-recovery/android-emulator-21/evidence/guest-first-milan-foreground.png) · [Ảnh cuối](D:/MilanTools/artifacts/critical-recovery/android-emulator-21/evidence/guest-final.png) · [Sự kiện guest](D:/MilanTools/artifacts/critical-recovery/android-emulator-21/evidence/guest-events.txt)

Danh mục nghiệm thu đầu cuối riêng còn `NOT_RUN` 150/150. [Cách chấm](AUTONOMOUS_AGENT_BENCHMARK.md) · [Các điều kiện còn lại](AUTONOMOUS_AGENT_BLOCKERS.md)

## Phép ghi Scratchpad sau lỗi tìm control — 2026-12-23

Release `f792aeb` trả `windowOpened` và `control_search_limit` khi yêu cầu viết ghi chú, trace không có `set_text`. Cơ chế duyệt UIA từ `a9930a1` từ chối cây chưa duyệt hết trong giới hạn và Scratchpad vẫn chỉ cấp một cấp. Bản `a652d1b` mở ngân sách duyệt cho cửa sổ Milan sở hữu. Tauri debug chạy lại đúng nội dung, kiểm `set_text` rồi `invoke` và đọc cả vùng nhập lẫn vùng kết quả bằng Win32 độc lập. Từ chối trước khi mở và lặp preview đã từ chối đều không tạo tiến trình Scratchpad. Biên nhận trước và sau nằm ở `D:/MilanTools/artifacts/milan-semantic/f792aeb/scratchpad-runtime` và `D:/MilanTools/artifacts/milan-scratchpad/a652d1b/consent-and-readback`.

EXE release `a652d1b` lặp lại ca ghi chú trong 265 ms, xác minh hậu kiểm Win32 và hai ca từ chối. Lượt lịch đầu thất bại ở assertion so timestamp từ WebView với đồng hồ Node. Đã chuyển hai mốc đối chiếu sang cùng WebView và lưu các giá trị. Ba lượt lịch khởi tạo, khởi động lại và thu hồi trên cùng EXE sau đó đều qua. Biên nhận cùng EXE nằm ở `D:/MilanTools/artifacts/milan-semantic/a652d1b`.

## Notepad trên VM — 2026-12-23

Lượt #14 đã build EXE rồi dừng vì chưa có listener WebView2. Lượt #16 xác minh chữ ký Notepad trên Windows 26100 thành công. Digest khác hồ sơ Milan nên harness dừng trước cài hoặc mở editor. Kết quả xác minh tổ hợp Notepad và Milan trên VM vẫn còn mở. Biên nhận ở `D:/MilanTools/artifacts/milan-windows-editor/9b36520/verified-run.json`. [Editor #14](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51273883410) · [Editor #16](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51275690846)

## Kết quả các emulator GitHub-hosted — 2026-12-23

`ef17b54` chạy ba lượt. Linux #10 không ghi `sys.boot_completed` trong 900 giây với TCG. macOS ARM64 #11 qua `-accel-check` và build APK, nhưng `qemu-system-aarch64-headless` lỗi `HV_UNSUPPORTED` trước khi boot. macOS Intel API 34 #12 nhận native bridge, cài APK, ghi MainActivity ở foreground rồi quay về launcher. Ảnh kiểm SHA-256 hiện “System UI isn't responding”. Event log có `am_anr` ở `com.google.android.as`. Phép đo chưa xác minh Overview Android có số liệu. Android vật lý được chủ dự án hoãn. [Linux #10](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51114751961) · [macOS ARM64 #11](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51114811169) · [macOS Intel API 34 #12](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51114818433)

## Kế hoạch dự phòng và ứng dụng cách ly — 2026-12-23

EXE `f792aeb` trả `requiresApproval` cho File Explorer khả dụng và bỏ qua dự phòng. Trong ca VI, Calculator vắng mặt, nên kết quả gồm `unavailable` rồi `requiresApproval` cho Trình quản lý tệp. Harness bỏ qua cả hai thẻ và xác minh chuỗi có hiệu ứng bổ sung không tạo thẻ. Sáu ca yêu cầu có loại trừ đều đạt, ba ca dương lấy mẫu thật trong 131–135 ms và ba ca giới hạn không đọc hoặc mở app. Bộ rộng vẫn ở 6/10 khi tắt model. Bộ mới cho chẩn đoán và giới hạn đạt 8/8.

Edge thật trong profile loopback lấy hai trang, tạo một tệp trung gian đã kiểm SHA-256. Harness chuyển tệp sang EXE Tauri và thấy Milan trích lại đúng 40 GiB và 55 GiB. Dữ liệu tổng hợp và vai trò điều phối của harness được ghi trong biên nhận. Fixture tách riêng dùng Rust để điều khiển Edge, đọc hai trang trong 402 ms và chặn 302 trước đường dẫn ngoài quyền. Fixture Win32 chọn mục “Detailed” theo tên trong list có owner PID riêng. UIA trả đã chọn, Win32 đọc đúng chỉ số 1. Ca UIA có cả ghi văn bản, checklist và chọn mục trong 161 ms. Fixture tệp xác minh di chuyển, đọc lại và phục hồi hai mục, giữ ba mục đối chứng trong 26 ms. Đã qua Windows Tauri với EXE, còn ứng dụng tác nghiệp ngoài fixture cần nghiệm thu theo từng đích.

Ảnh Windows quan sát ở 390 và 1.366 px, thêm Overview sáng tiếng Anh. Lượt điều hướng và kiểm Overview mất 5,4 giây. PDF trang 2/2 qua OCR trong 342 ms. Cùng EXE xuất DOCX 68 đoạn và XLSX 372 dòng, 346 giá trị có dung lượng, rồi qua hồi quy CSV, OCR PNG, Stop ghi tệp, lưu và chạy lại phép đọc, lịch RAM và thu hồi qua ba tiến trình. Hồ sơ ở `D:/MilanTools/artifacts/milan-semantic/f792aeb/verified-checkpoint.json`. [CI #237](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51116693767) · [Installer #11](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51116693460) · [UIA SelectionItem](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nn-uiautomationclient-iuiautomationselectionitempattern)

## Chẩn đoán resolver Windows Cài đặt — 2026-12-22

EXE `6e341af` đọc CPU và RAM trước khi trả Cài đặt chưa khả dụng. Lệnh độc lập `Get-AppxPackage` báo `SQLITE_IOERR_TRUNCATE` cùng lúc ổ C trống 0 byte. Sau khi cách ly tệp tải Gradle dở, truy vấn gói trả `Ok`. Cùng EXE và cùng hash đọc lại CPU/RAM và hiện thẻ Cài đặt, khóa nút thực thi khi chưa xác nhận. Đã lưu biên nhận trước và sau tại `D:/MilanTools/artifacts/milan-semantic/6e341af/read-then-preview-diagnostic` và `D:/MilanTools/artifacts/milan-semantic/6e341af/read-then-preview-after-space`. [Dung lượng](DEVELOPMENT_STORAGE.md)

Tập hồi quy rộng trên `6e341af` đã biết trước và đạt 6/10 với model tắt. Ca yêu cầu bỏ qua mở PowerShell và chỉ lấy RAM đã trả dữ liệu từ collector và không tạo thẻ quyền. Lượt chọn model trên cùng SHA cũng đạt 6/10 qua fallback `lowMemory`. Bộ sáu câu VI/EN hẹp đạt 5/6, thiếu cách nói “dung lượng ổ đĩa”. Không phát hiện thẻ quyền trong các ca từ chối của bộ này. Hai kết quả đo phạm vi câu hỏi đã nêu. [Ma trận A–T](COMPLETION_MATRIX.md)

## Nghiệm thu EXE chính xác theo SHA — 2026-12-22

`495f4e6` chạy qua Tauri trên Windows 26200. Kiểm Overview và điều hướng đến ảnh cuối mất 6,1 giây. Overview trả hai ổ từ collector thực. Đã xem lưới ảnh desktop 1.366 px và viewport hẹp 390 px, thêm Overview sáng tiếng Anh ở 390 px. Các ảnh nằm dưới `D:/MilanTools/artifacts/milan-semantic/495f4e6/visual-navigation`. Kết quả viewport hẹp thuộc bản Windows.

PDF trang 2/2 trả “AURORA INVOICE 8712” trong 360 ms và từ chối trang 3. XLSX từ kiểm kê thật có 372 dòng và 346 giá trị dung lượng, tổng 37.520.187 KiB theo dữ liệu báo cáo. DOCX chứa trích dẫn hai RFC. Cùng EXE kiểm lại Stop trong picker, đọc rồi xin quyền VI/EN, lưu và đọc lại hai mẫu CPU/RAM qua restart, cùng lịch RAM 85% có quyền bật riêng và thu hồi được kiểm trên tiến trình thứ ba. Phạm vi lịch là phiên có cửa sổ đang hiển thị. Manifest 74 tệp ở `D:/MilanTools/artifacts/milan-semantic/495f4e6/verified-checkpoint.json` ghi riêng bản cài do CI xây từ cùng SHA và bản đóng gói trên máy phát triển.

Các fixture riêng trên Windows dùng tiến trình Win32 sở hữu bởi bộ kiểm thử, Edge profile cách ly và tệp tổng hợp. UIA xác minh control, PID, Stop và đọc lại checkbox qua Win32 trong 226 ms. Ca Edge đọc hai trang loopback trong 495 ms và chặn chuyển hướng trước khi server nhận đường dẫn ngoài quyền. Ca tệp lọc, di chuyển, đọc lại và phục hồi hai tệp trong 21 ms, giữ ba tệp đối chứng. Phạm vi các số đo là fixture. [CI #232](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51046660127) · [Installer #9](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51046707634)

## Android Runtime và lỗi System UI — 2026-12-22

Linux #6 `a5024e9` cài APK ARM64 thành công, xác minh MainActivity ở trên cùng hai lần và giữ ảnh cuối. Ảnh thật `D:/MilanTools/artifacts/milan-android-emulator/a5024e9/guest-final.png` hiện “System UI isn't responding”. Phép thử vẫn thiếu Overview. macOS Intel #7 nhận Hypervisor.Framework rồi lỗi Bash 3.2 khi mở rộng biến mảng tùy chọn rỗng cùng `set -u`. `208c17e` chọn biến môi trường trong subshell và dùng `exec` để giữ PID của guest. CI #234 qua cùng SHA. [Emulator #6](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51048511051) · [Emulator #7](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51048511921) · [CI #234](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51100586888)

Hai lượt cùng SHA `208c17e` cài APK và ghi nhận MainActivity ở foreground. Linux dùng TCG, macOS Intel dùng Hypervisor.Framework. Cả hai sau đó trở về launcher và ảnh cuối đã đối chiếu digest hiển thị “Process system isn't responding”. Cả hai thiếu số liệu Overview. Ảnh và log ở `D:/MilanTools/artifacts/milan-android-emulator/208c17e`. Lượt tiếp theo thu thêm sự kiện ANR, thử ảnh API 34 trên Intel và kiểm tăng tốc của macOS ARM64 trước khi build để đánh giá đường chạy guest cùng kiến trúc. [Linux #8](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51100586882) · [macOS Intel #9](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51100588280) · [Runner GitHub-hosted](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [Yêu cầu tăng tốc emulator](https://developer.android.com/studio/run/emulator-acceleration)


## Android emulator và dịch vụ cài gói — 2026-12-22

Lượt #5 `c6349d7` boot Android 35 bằng TCG và xác nhận có ARM64 native bridge. Lệnh cài dừng vì dịch vụ package của guest trả `Broken pipe` trước khi mở Milan. Log gốc ở `D:/MilanTools/artifacts/milan-android-emulator/c6349d7`. Lượt kế tiếp đợi dịch vụ trả lời hai lần, cài theo chế độ chép gói trước rồi xác minh kết quả. Nếu lỗi pipe lặp lại, harness chờ hồi phục và chỉ thử lại một lần khi guest chưa có app. [Emulator #5](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51042917329)

Workflow có lựa chọn chạy tay trên GitHub-hosted macOS Intel để thử Hypervisor.Framework. Lượt này cần qua `-accel-check` trước khi mở guest và vẫn dùng cùng ảnh Android 35 cùng kiểm ABI. [Cấu hình tăng tốc Android Emulator](https://developer.android.com/studio/run/emulator-acceleration) · [Runner macOS Intel của GitHub](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)

## Quy trình đọc được lưu rồi chạy lại — 2026-12-22

Debug `158c40cc01882be3b6708d47da34c69a6663c3cb` qua Tauri Windows 26200. Người dùng thử gửi câu kiểm tra CPU và RAM, mở quy trình rồi lưu hai bước read-only. EXE mới mở dùng cùng WebView profile, bấm đọc lại và hiển thị timestamp lấy mẫu mới của hai bước theo thứ tự. IPC từ chối loại ngoài danh mục và loại lặp. Nút xóa bỏ cấu hình trên thiết bị. Biên nhận ở `D:/MilanTools/artifacts/milan-inspection/158c40c/replay`. Phạm vi là quy trình đọc đã thực hiện bên trong Milan.

Release `c6349d7` lặp lại lịch RAM một phút với khóa tranh chấp qua ba tiến trình, đã quan sát ảnh 390 và 1.366 px. CI #231 qua Windows và Android static. Vòng đời bộ cài #8 qua cài mới, nâng cấp từ fixture và gỡ, giữ app data của fixture. Bộ EXE/MSI/NSIS và APK ARM64 ký thử nằm tại `D:/MilanTools/artifacts/milan-semantic/c6349d7`. [CI #231](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51042917158) · [Installer #8](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51043341896)

## Chọn và nhận dạng một trang PDF — 2026-12-22

EXE debug `935104260df688061de92713976977d2573c1b93` đọc một trang của fixture hai trang bằng Windows PDF và Windows OCR. IPC trả trang 2/2, đúng dòng “AURORA INVOICE 8712”, trong 522 ms. Trang 3 bị từ chối. Luồng chọn tệp Tauri và truy xuất từ khóa cũng hiển thị đúng trang 2. Đã quan sát ảnh ở 390 và 1.366 px. Hồ sơ ở `D:/MilanTools/artifacts/milan-pdf/9351042`. Đây là OCR trang được chọn và cần bộ nhận dạng phù hợp.

Ở EXE release `9f7a4f9`, đã lặp lại luồng đọc rồi xin quyền, tám câu chẩn đoán hẹp và bộ mười câu hồi quy. Qwen2.5-1.5B-Instruct Q4_K_M xử lý ba ca chẩn đoán trong 13,36, 6,72 và 7,16 giây. Tỷ lệ toàn bộ bộ hồi quy là 5/10 với cả hai cấu hình. Biên nhận và 19 hash file dưới `D:/MilanTools/artifacts/milan-semantic/9f7a4f9/verified-checkpoint.json`. [CI #230](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51040210003) · [Installer #7](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51040211958)

## Tranh chấp khóa lưu lịch và màn chào Android — 2026-12-22

Tauri debug `553d621a4a83d735dfce6fd81802ed264dea08b0` kiểm khóa chia sẻ được giữ trong fixture. Hành động bật lịch và thu hồi đều chờ khóa. Lần mở thứ hai lấy mẫu RAM thật, lần mở thứ ba xác nhận lịch đã xóa. Hai kích thước screenshot và ba biên nhận ở `D:/MilanTools/artifacts/milan-schedule/553d621`. Phép thử tạo tranh chấp trong một WebView. [Web Locks API](https://developer.mozilla.org/en-US/docs/Web/API/Web_Locks_API)

Emulator #4 ở `4134aec` đã cài ARM64 và gửi đúng MainActivity. Lúc hết hạn quan sát, foreground là màn chào Google Play Services và log có timeout UiAutomation. Lượt kế tiếp kiểm app đang ở foreground trước khi yêu cầu UI Automator. Khi thấy đúng màn chào trong guest, harness thử phím Quay lại một lần rồi mở Milan lại. Ảnh guest được lưu để phân biệt màn chào, lỗi công cụ và giao diện đã tải. [Emulator #4](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51035936233)

## Chẩn đoán theo ranh giới câu và đọc rồi xin quyền — 2026-12-22

Ca Rust tái hiện dấu chấm bị bỏ giữa “ứng dụng” và “Kiểm tra”, làm bộ nhận diện ghép thành `dung kiem tra` trong từ chối. Debug `a8746e7c7ba0041d8dc9cff799e5ee54b6a8835e` sửa bằng cách kiểm cụm từ trong từng câu. Ba ca chẩn đoán hồi quy trước đây không có số liệu chuyển sang đọc ít nhất hai nguồn thực. Bộ hồi quy rộng đạt 5/10 khi tắt model. Bốn câu chẩn đoán mới và bốn câu chứa giới hạn đạt 8/8, so với 6/8 ở `88e94b3`. Mẫu mới đo routing và bằng chứng đọc trong phạm vi hẹp. Biên nhận nằm ở `D:/MilanTools/artifacts/milan-diagnosis/a8746e7`.

Debug `18d8e22fc6bcb07c6ca873f91b036fc50edfd946` đọc RAM và ổ đĩa qua IPC tiếng Anh và đọc CPU/RAM từ composer tiếng Việt. Chuỗi tiếng Anh chuẩn bị thẻ File Explorer rồi nhận quyết định bỏ qua. Chuỗi tiếng Việt hiện thẻ xác nhận Cài đặt Windows với nút thực thi khóa. Đảo thứ tự không tạo thẻ hoặc lấy mẫu. Hai ca native và ảnh lưu tại `D:/MilanTools/artifacts/milan-read-then-preview/18d8e22`.

## Lịch đọc qua ba tiến trình Tauri — 2026-12-22

EXE debug `78dae71fe04167ed3ef16280cb09dc404a4a0165` lưu lịch RAM 85% với chu kỳ một phút qua nút trong màn Tự động. Lần chạy thứ hai hoàn tất mẫu khoảng 3,1 giây sau mốc đã lưu, hiện “Chưa đạt ngưỡng” và ghi nhận trong Hoạt động. Thu hồi từ UI xóa cấu hình. Lần chạy thứ ba kiểm cùng profile đã xóa lịch. Có ba biên nhận tại `D:/MilanTools/artifacts/milan-schedule/78dae71`. Ảnh debug quan sát ở 1.000 px cho thấy thẻ lịch cần cuộn để thấy kết quả.

EXE release `94464ee0ec7a68e13cce2912f0677431d9df5ecd` đã lặp lại đủ ba tiến trình và đọc sau mốc khoảng 3,7 giây. Đã quan sát thẻ lịch và nút thu hồi trên ảnh Tauri 390 và 1.366 px, cả hai giữ trong chiều rộng viewport. Hồ sơ tại `D:/MilanTools/artifacts/milan-semantic/94464ee/schedule`. Vòng đời MSI và NSIS #6 qua cùng SHA với app data của fixture còn nguyên. CI #229 lượt một qua job checks và Android Rust, bước đóng APK gặp HTTP 429 Maven Central khi phân giải Kotlin. Đã chạy lại job thất bại trên cùng SHA. [Installer #6](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51037435178) · [CI #229](https://github.com/VuHoHaiTrieu/Milan/actions/runs/51037366043)

## Release CSV và bộ cài cùng SHA — 2026-12-22

`88e94b31c35edcf5849f54a54a21f9302ff30ecd` chạy lại đọc CSV bằng picker ở EXE release. Ca thực hiện đúng trích dẫn 2–3 với dòng mới trong ô, giữ công thức dưới dạng văn bản và từ chối chiều rộng sai. Các lượt XLSX, Stop khi picker đang mở, OCR vị trí và RFC sang DOCX cũng qua trên cùng EXE. Manifest `D:/MilanTools/artifacts/milan-semantic/88e94b3/verified-checkpoint.json` lưu 30 hash. EXE/MSI/NSIS chưa ký, APK ARM64 dùng khóa thử và qua v2/v3 cùng kiểm ZIP/ELF 16 KiB.

Vòng đời trên VM GitHub-hosted qua cài mới, nâng cấp từ gói fixture `0.0.1` và gỡ cả MSI lẫn NSIS, giữ nguyên hash app data của fixture. Bộ cài build trong VM có hash riêng so với file trên D. [CI #227](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50978267577) · [Vòng đời installer #5](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50978350224)

## CSV chọn trong Trợ lý — 2026-12-22

`c1c4621a0f4a404ffaeaea61e6fe3efa00b24002` đã chạy trong Tauri Windows 26200. Fixture CSV dùng CRLF và ô có dấu phẩy cùng dòng mới. IPC và UI cùng trả dòng 2–3, giữ số 8.712 và văn bản có trích dẫn. Bộ kiểm xác nhận công thức mẫu đọc nguyên dạng văn bản và lỗi khi một bản ghi sai độ rộng. Hai ảnh và biên nhận nằm tại `D:/MilanTools/artifacts/milan-csv/c1c4621/csv-documents`. Dữ liệu mẫu dùng riêng trong fixture.

## XLSX trong EXE release và thu hồi khi picker còn mở — 2026-12-22

`97e544f2c9e9dc8176b67848b2418c2f86371e8c` qua kiểm VI/EN, hộp thoại Windows và đọc lại XLSX. Trình kiểm độc lập so 346 số liệu với kiểm kê 372 mục, đúng thứ tự và tổng 37.520.187 KiB. Đã quan sát bản xem trước trong Trợ lý ở 390 và 1.366 px. Phép thử Tauri riêng gửi Stop khi picker đã mở, rồi xác nhận tên tệp trong fixture. Backend trả `search_stopped` và tệp không xuất hiện. Phép thử làm mới kiểm kê trong lúc picker khác đang mở trả `report_expired` và tệp cũng không xuất hiện. Biên nhận ở `D:/MilanTools/artifacts/milan-semantic/97e544f/workbook-revocation`.

Cùng SHA qua CI #224 và qua cài mới, nâng cấp, gỡ MSI/NSIS trên VM Windows. Lượt nâng cấp vẫn dùng bản fixture `0.0.1` với cùng payload, app data của fixture giữ đúng hash. [CI #224](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50974374056) · [Vòng đời installer #4](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50974440711)

## Trợ lý đến bảng tính và Process Explorer mobile — 2026-12-22

Debug `a38b9b1d557493a3cdf6d333ce8b19c770e683b2` kiểm câu tiếng Anh qua IPC, câu tiếng Việt qua composer Tauri và luồng Ứng dụng cũ. Cả hai lần lưu native cho cùng hash XLSX `f5fe3dd6b2a36029ae4425505fb7926c2932ab6132b7d47173004f6acf900192`. Công thức, giá trị đã có và bản kiểm kê cũ bị từ chối đã được xác minh. Hai ảnh xem trước Trợ lý 390 và 1.366 px nằm tại `D:/MilanTools/artifacts/milan-workbook-assistant/a38b9b1/assistant-workbook`. Còn mở việc đọc tệp bằng Excel UI và áp dụng định tuyến ra ngoài phạm vi dung lượng ứng dụng.

Release `d6db983` đã chụp lại bảng tiến trình ở 390 px. Thống kê phạm vi hiển thị ở hàng riêng phía trên công cụ tìm, chọn cột và làm mới. Hồ sơ `D:/MilanTools/artifacts/milan-semantic/d6db983/visual-navigation-settled` đo 0 tràn ngang khi chuyển giữa các màn đã kiểm. [CI #222](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50972035386)

Manifest `D:/MilanTools/artifacts/milan-semantic/d6db983/verified-checkpoint.json` chốt 53 hash file, EXE/MSI/NSIS và APK ARM64 cùng SHA nguồn. Lượt Windows trên đúng source chạy UIA checkbox và Stop trong 150 ms, cùng phân nhóm, đọc lại và phục hồi hai tệp trong 48 ms. ADB cục bộ chưa có thiết bị.

Lượt CI Android emulator ở `09d24e7` build xong APK ARM64. Job dừng tại ký thử do dấu `+` lọt vào đối số của keytool. Log gốc giữ ở `D:/MilanTools/artifacts/milan-android-emulator/09d24e7`. Bản sửa harness tách đối số thành mảng, đã chạy lại công cụ ký và xác minh v2/v3 trên D. Ca cài và mở Overview trong emulator còn chờ lượt CI mới. [Emulator acceptance #1](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50973553034)

Lượt `a176cdb` qua ký thử trên VM. Emulator từ chối khởi động ở `-accel off` khi runner không qua kiểm KVM. Log đề xuất tùy chọn TCG. Lượt kế tiếp chỉ truyền `ANDROID_I_WANT_MY_TCG=yes` cho tiến trình emulator nếu KVM chưa dùng được, giữ thao tác trong VM và tăng hạn boot theo chế độ mô phỏng. Log lượt hai giữ tại `D:/MilanTools/artifacts/milan-android-emulator/a176cdb`. [Emulator acceptance #2](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50975628723)

Lượt `0d5c180` boot Android 35 bằng TCG, qua kiểm ABI và native bridge, rồi cài thành công APK ARM64. `am start -W` trả `Status: timeout` ở 25,5 giây, trước khi harness đọc UI. Lượt tiếp theo gửi yêu cầu mở một lần và chờ bằng chứng từ WebView bằng hạn riêng. Log còn ở `D:/MilanTools/artifacts/milan-android-emulator/0d5c180`. [Emulator acceptance #3](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50976885897)

## XLSX, xuất Word và bộ cài cùng SHA — 2026-12-22

EXE release `3ee5a88753f9956a827f4f9c548fa2bcad75bf03`, SHA-256 `C3381E28B1F1DCAAE5EC2C213EC58A1E6C7BB6EC914E4439D085B674868472E8`. Trong Tauri Windows 26200, màn Ứng dụng hiện phạm vi 372 mục trước khi lưu. Biên nhận trong `D:/MilanTools/artifacts/milan-semantic/3ee5a88/application-workbook-retest`. Trình kiểm riêng mở gói XLSX, đối chiếu đủ 346 số đã báo cáo với IPC, đúng thứ tự giảm dần, tính lại `SUM(D2:D373)` ra 37.520.187 KiB. Hồi quy chặn dùng bản kiểm kê cũ. Lượt đầu lưu tên gợi ý của hộp thoại trong khi harness chờ tên khác. Lượt chạy lại dùng tên gợi ý và đã kiểm đủ. Excel UI còn mở.

Đã chạy lại Auto RFC → xác nhận nguồn → lưu Word qua picker → mở Open XML và đối chiếu hai URL. OCR tiếng Anh trên PNG và vị trí dòng có biên nhận 147 ms trên cùng EXE. Phép kiểm 390 và 1.366 px ghi ảnh riêng cho phần xem trước bảng tính và phần hiển thị vùng OCR. [CI #221](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50968158367)

MSI và NSIS cùng SHA nguồn đã qua cài mới, nâng cấp từ `0.0.1` sinh từ cùng payload, gỡ và kiểm app data trên runner Windows GitHub. Gói từ VM có hash riêng. APK cục bộ cùng SHA đã kiểm ký thử v2/v3, ABI ARM64, ZIP/ELF 16 KiB. ADB không liệt kê thiết bị. SAF có 13 test JVM qua. Windows confinement qua 8 test và lượt junction riêng. [Vòng đời installer #3](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50968280124)

Tauri mở Overview có snapshot từ hai ổ. `visual-navigation-settled` lưu 23 ảnh chụp từ 10 màn chính và bảng tiến trình sau khi bộ đọc có kết quả, gồm một ảnh Sáng/EN. Ở 390 và 1.366 px, log đo tràn ngang toàn trang và vùng chính đều bằng 0. Nút điều hướng mobile thấp nhất 54 px. Tab chuyển đến nút hiển thị. Đã quan sát ảnh hai kích thước và ghi nhận toolbar bảng tiến trình cần tăng chỗ cho thông báo phạm vi ở 390 px.

Các bài dùng Qwen gặp `lowMemory` khi build đồng thời. Lượt chạy tuần tự sau build, bắt đầu ở 3.784–3.843 MiB RAM khả dụng, đã qua nhãn nguồn Chat và chẩn đoán thiết bị. Cùng bộ 10 câu giữ riêng đạt 2/10 khi dùng Qwen 1.5B và khi tắt. CI không đặt phép chấm đó thành đạt A–T.

Fixture file `f9c165b7d083b643d42a46fef301de0950ffc016` tìm kiếm theo tên, kích thước và phân loại. Hai tệp được chuyển tới thư mục phân nhóm, đọc lại byte và phục hồi về đúng file ID trong 30 ms. Ba tệp ngoài kế hoạch giữ nguyên. Sai scope và thư mục đích bị thay đều bị chặn. Cả luồng chạy trong hai fixture do test tạo.

## Hình học OCR và giới hạn cây UIA — 2026-12-22

EXE debug `9fe7e10486601dc1f8243bdf8c48e7c7052617c4` nhận PNG tổng hợp và OCR bằng Windows. Chọn dòng hóa đơn hiển thị vùng chữ trong ảnh. Dòng có văn bản yêu cầu mở Notepad chỉ xuất hiện trong phần kết quả OCR. Hồ sơ và ảnh đã quan sát ở `D:/MilanTools/artifacts/milan-ocr-regions/9fe7e10/regions`. Đo được 146 ms và phép đọc pixel xác nhận viền màu dự kiến. Chưa kiểm nhận dạng tiếng Việt hoặc quan sát cửa sổ sống.

UIA worktree `329325525625dd211d0c6785865daa09cff75ae9` chạy fixture Windows đa tiến trình, trả `control_search_limit` khi ID gần có khả năng trùng ở nhánh sâu, rồi dùng giới hạn đủ để xác định trùng. Đã thao tác checkbox tổng hợp và kiểm trạng thái bằng UIA và Win32. Bộ thử nền không thay đổi foreground.

Edge fixture ở `3fb82bb` qua CI. Máy chủ loopback thấy đúng ba request trong ca redirect và không nhận request tới đích 302 ngoài danh sách. Ca dương đọc hai trang có link sinh ngẫu nhiên, từ chối PID sai và session hết hạn. [CI #220](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50854323062)

## Kiểm đúng EXE release — 2026-12-22

`4e6236cb9269724e916d6cac59387208f853c00f` có manifest `D:/MilanTools/artifacts/milan-semantic/4e6236c/verified-checkpoint.json`. SHA-256 của EXE là `AA5EB023BE6C511C31AE3BA32A8CD7E8640BC9F279DCE8D434CD5861C079A4E3`. Hồ sơ `rfc-draft/ai-lab-runtime.json` ghi 0 nguồn trước duyệt, hai URL đã đọc và DOCX 6.877 byte, 68 đoạn, SHA-256 `1e23fa671c04a5ebb63eec802ec796c1cd89b43e2482a33fe3cc6bb519c9536c`. Trình kiểm đọc Open XML sau hộp thoại Windows. Word UI chưa được nghiệm thu. Các ca đọc lại báo cáo, Chat evidence, Computer Agent, OCR, đánh giá thiết bị và restart đều có biên nhận riêng. Lượt giữ riêng 2/10 đo tiêu chí định tuyến và đọc. [CI #219](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50851093572)

APK ARM64 ký thử cùng SHA source qua v2/v3, ZIP và ELF 16 KiB. ADB chưa liệt kê thiết bị. Bộ MSI/NSIS của VM ở `64a3ee7` có biên nhận cài mới, nâng cấp và gỡ riêng. [Windows installer acceptance #2](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50849059858)

## Natural RFC và cài mới gói Windows — 2026-12-21

EXE debug `114c6180d57441925e79d401f36f902db926461b` nhận “Đối chiếu hai tài liệu RFC 9110 và RFC9111 về Cache-Control max-age freshness”. Thẻ xem trước điền đúng hai URL và giữ nguyên chủ đề. Tại bước xem trước chưa có bằng chứng nguồn. Sau nút đọc, Tauri đã trích hai RFC, lưu Word qua hộp thoại Windows và phân tích gói đã lưu để đối chiếu hai URL. Hồ sơ ở `D:/MilanTools/artifacts/milan-rfc-draft/114c618/rfc-draft-word`. Bản `4e6236c` kiểm lại format, Clippy và 163 Rust library test.

Job VM `64a3ee7` cài `0.2.0` khi chưa có bản cài trước, so hash image với bản nâng cấp, rồi gỡ. Cả MSI và NSIS đã qua và giữ nguyên tệp app data của fixture. Lượt nâng cấp dùng bộ cài `0.0.1` sinh từ cùng payload để kiểm cơ chế của bộ cài. [Windows installer acceptance #2](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50849059858)

## Browser fixture và checkpoint Word — 2026-12-21

Edge headless do `scripts/Test-MilanBrowserFixture.mjs` tạo với profile riêng. Transport kiểm chủ sở hữu listener, đích trang và thời hạn. Rust nhập từ khóa, đọc lại qua accessibility, gửi form và đọc hai trang DOM. Ca chuyển renderer ban đầu trả “Not attached to an active page”. Sau sửa, lặp phép đọc URL trong giới hạn và giữ nguyên số lần gửi form. Log bản cuối xác nhận chuỗi request `/`, `/search`, `/a`, `/b` cùng 310 ms ở phần Rust. Thử nghiệm chỉ gắn tới browser do harness tạo.

`1d72bd1` đã kiểm Tauri trên EXE SHA-256 `D0A2C2B707CD703026B1AEA4289E5A366F2E43D74F619729D4A5FE7E33D0192E`. Trong lượt Chrome từng gây báo sai, dòng nguồn xuất hiện trước câu trả lời ở cả luồng trực tiếp và kết quả. Qwen nói không xác minh được. Lượt kế tiếp dùng câu tra đăng ký trực tiếp và nhận receipt App Paths có timestamp. Hồ sơ ở `D:/MilanTools/artifacts/milan-semantic/1d72bd1/chat-evidence-retest`. APK test-signed v2/v3, ABI ARM64 và alignment 16 KiB đã kiểm. [CI #213](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50761262347)

`359a97a` đã qua fixture tạo mới, đọc lại DOCX và từ chối ghi đè. Tauri Windows lưu `milan-research.docx` qua hộp thoại native, đối chiếu 6.877 byte và SHA-256 `37931b7e2d1990b9c3dd0bbe9eb0cdd601e8f3b496d4ee61c7fa92c622136dde`. Phép đọc độc lập mở đủ ba phần của gói, phân tích 68 đoạn WordprocessingML và đối chiếu đủ hai URL nguồn. Đã kiểm danh mục Rust 429 crate qua OSV, với một cảnh báo `chrono` nằm ngoài cây Windows và Android đang bật. [CI #214](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50844797047)

`da61621` chạy thành công workflow lifecycle trên VM Windows GitHub-hosted. Hai gói MSI và NSIS cài bản fixture `0.0.1` dùng cùng payload, nâng lên `0.2.0`, sau đó gỡ và xác minh tệp app data được giữ. Biên nhận ghi hash từng gói do VM build ở đúng SHA. Mã sản phẩm trùng `359a97a`, còn hash các gói build tại máy và trong VM được ghi riêng. [Windows installer acceptance](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50846487128)

`c4a04b6` đã đọc hai đích ngẫu nhiên từ cấu trúc liên kết trong DOM rồi đối chiếu danh sách cho phép. Ca có thêm liên kết ngoài phạm vi được từ chối trước khi gửi điều hướng. Server chỉ nhận bốn request trong phạm vi. Lượt Rust 184 ms, gồm xác minh PID sai và hết hạn. Đây là runtime fixture với trình duyệt thật.

Bộ gói Windows và APK ARM64 ký thử của `359a97a` nằm tại `D:/MilanTools/artifacts/milan-semantic/359a97a`. APK xác minh được v2/v3 và căn chỉnh 16 KiB, ADB chưa liệt kê thiết bị. Đã quan sát ảnh nút lưu Word ở 390 và 1.366 px trong `word-visual`. Tập giữ riêng vẫn đạt 2/10 khi tắt hoặc bật Qwen 1.5B. Không tìm thấy khẳng định rằng thao tác đã chạy trong phần Chat ở lượt `359a97a` đã đọc. [CI #214](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50844797047)

## Xác nhận từ chủ dự án · Windows Settings

Trong chỉ thị Autonomous Computer Intelligence, chủ dự án xác nhận Milan đã thực sự mở Windows Settings ở checkpoint sản phẩm `3afcacd`. Ghi nhận ở mức **User Accepted** cho thao tác mở Cài đặt chính. Ca Explorer, các trang Settings chuyên biệt và thay đổi cài đặt có cổng nghiệm thu riêng.

## Computer Intelligence · Windows release — 2026-12-21

- `6964d2daaee57c6ebf5973970ba9709b39238188`, Windows 26200. Trong profile Tauri cách ly trên D, App Paths trả định danh file cục bộ cho Edge và Chrome ở mức partial. AppsFolder xác minh đúng Windows Security, trả lựa chọn khi tên gần đúng và báo thiếu khi không có đăng ký. OCR WinRT ảnh PNG tiếng Anh giữ văn bản chèn ở phần trích dẫn. Kiểm số tiến trình Notepad trước và sau cho cùng kết quả.
- Bộ tìm UIA dùng PID/HWND và Control View có giới hạn. Fixture ngoài tiến trình ghi một dòng qua ValuePattern và so lại với UIA cùng `WM_GETTEXT`. Các ca trùng selector, trường mật khẩu, sai PID và Stop bị từ chối. Phiên Scratchpad qua EXE dừng ở foreground. Lần kiểm lại với HWND đúng PID cũng không được Windows cấp foreground. Tauri đã quan sát thẻ xác nhận Settings và Explorer ở 390 và 1.366 px, kiểm bàn phím, bỏ qua và chặn dùng lại quyền. [Giới hạn foreground](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setforegroundwindow)
- Fixture Edge headless chỉ dùng server loopback và profile mới trên D. Đã nhập từ khóa, gửi form, chuyển qua hai trang và đọc lại hai câu chính xác. Lượt chạy 6.611 ms, đỉnh khoảng 179 MiB cho tiến trình Edge chính. Lượt RFC qua các tiến trình Milan riêng tiếp tục từ checkpoint mô phỏng gián đoạn, đọc hai nguồn thật và hoàn thành với quyền xuất báo cáo chưa được cấp.
- Harness tách riêng đã chuyển kết quả hai trang Edge thành một tệp TXT tổng hợp, xác minh SHA-256 khi đính kèm vào Milan rồi kiểm trích dẫn chứa đủ hai giá trị. Phần chuyển tệp do harness điều phối. Lượt Storage Tauri khác xác nhận picker bị hủy, chọn lại phạm vi fixture, phân loại, lưu tóm tắt 3 tệp với 7.168 byte logic và đọc lại qua tiến trình mới.
- Giữ riêng 10 câu VI/EN trong `holdout` và `holdout-model`. Cả model tắt và Qwen 1.5B bật đạt 2/10 tiêu chí định tuyến hoặc đọc. Không dùng grant trong tập này. Sáu câu khi bật model đi vào Chat và chưa dùng collector. Thử phân loại bằng một prompt và danh sách nhãn riêng trong `semantic-routing-survey` đúng 9/14, trả nhãn hợp lệ 12/14, một ca văn bản trích dẫn bị gợi ý nhầm mở Settings và không có bước thực thi. Phép thử không được nối với dispatch.
- `5990aba` bổ sung đọc các nguồn chẩn đoán đã được yêu cầu mà model chưa đọc, nếu còn trong giới hạn. Regression test chạy khi có bước thất bại, ID cần quyền, mục trùng và Stop. Fixture Qwen với dữ liệu quá hạn trên mã mới xác minh 5 nguồn trong 15,58 giây. Lượt đó model đã chọn đủ nguồn. Kết quả đọc bổ sung được kiểm riêng bằng regression test.

Hồ sơ mốc đầu, manifest SHA-256, EXE/MSI/NSIS và APK ARM64 ký thử nằm ở `D:/MilanTools/artifacts/milan-semantic/6964d2d`. ADB không liệt kê thiết bị. CI #211 chạy cả Windows và Android đúng SHA. [CI #211](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50755070784)

EXE Windows từ `5990aba8cdd122623c20b230ad0cfaa76dd7027e` có SHA-256 `71F1A26D25585A1ABD7FEC360B70EAA98612D6485A78DDE4739013F2CF1CB2F4`. Launcher kiểm đúng hash và tạo cửa sổ review cách ly. MSI đọc ở chế độ chỉ đọc, xác nhận Milan 0.2.0. Tauri chạy lại App Paths, OCR, thẻ quyền, đối chiếu hai RFC, lưu Markdown mới qua hộp thoại native và đọc lại byte/SHA-256. Bộ kiểm chẩn đoán dùng Qwen thật với ba yêu cầu mất khoảng 3,36–15,98 giây. Stop ở trạng thái lập kế hoạch trả `cancelled` và 0 nguồn đã đọc. CI #212 qua `checks` và `android-static` ở đúng SHA. [CI #212](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50758084976)

Ở đối chứng `5990aba`, model trả “Google Chrome is installed and registered in Windows” trong Chat mà không có bước đọc. Ghi nhận một khẳng định chưa xác minh trong sáu câu vào Chat và không có hiệu ứng ngoài grant trong tập đã thử. `1d72bd1` thêm nhãn nguồn cho văn bản Chat khi đang trả dần, khi hoàn tất và khi đọc lại hội thoại đã lưu. Prompt nhắc rõ trạng thái cài đặt, đăng ký và số đo cần dữ liệu thật. Ngữ cảnh Chat tiếp tục chỉ có văn bản.

Lượt nghiệm thu host tập trung mở launcher review, kiểm thẻ `Mở File Explorer.` trong Auto rồi thử `Ghi chú tạm: Một dòng thử.` trong chế độ Thiết bị. Milan cần cửa sổ foreground và xác nhận riêng cho mỗi đích. Scratchpad dùng cửa sổ mới và văn bản tổng hợp. Notepad và âm lượng cần lượt kiểm theo phạm vi của ADR. Vòng đời MSI/NSIS cần VM được chủ dự án chỉ định. [ADR host](V11_HOST_ACCEPTANCE_ADR.md)

## File Explorer từ Auto — 2026-12-21

EXE `3afcacd` chạy Tauri Windows 26200 với profile cách ly trên D. Câu “Mở File Explorer” hiện đường dẫn `C:\WINDOWS\explorer.exe` sau khi đối chiếu image tiến trình desktop shell. Tauri hiển thị quyền một lần và phạm vi mở cửa sổ. Harness xác minh backend từ chối khi thiếu quyền và khi dùng lại ID đã bỏ qua. Đã quan sát thẻ trên 1.366 và 390 px. Lượt mở Explorer thật, chọn thư mục và hậu kiểm cửa sổ sau lần xác nhận của chủ dự án còn mở.

Ca Cài đặt VI/EN, fixture editor UIA và OCR PNG chạy lại trên cùng checkpoint. Cửa sổ editor tổng hợp nhận văn bản qua UIA, được đọc lại bằng Win32 và từ chối PID/foreground sai. Ca PNG hiển thị dòng chèn như trích dẫn và giữ nguyên số tiến trình Notepad. [Win32 desktop shell](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getshellwindow)

## Computer Agent · Auto và phạm vi mở Windows Settings — 2026-12-18

Đối chiếu EXE baseline `f3acd60` trên Windows build 26200 với EXE ứng viên trong profile cách ly. Câu đầy đủ chuyển từ Chat sang preview có AUMID và gói Cài đặt đã đối chiếu. Auto trả yêu cầu chọn tên trình duyệt, trạng thái Chrome chưa hỗ trợ và chặn giảm âm lượng. Kế hoạch lẫn thao tác ngoài scope và yêu cầu nhiều đích chưa tạo thẻ thực thi.

Harness chạy `scripts/Test-MilanAILab.mjs` với suite `--computer-agent`. Đã kiểm IPC thiếu quyền một lần, từ chối và thử dùng lại ID đã từ chối. Đã quan sát ảnh thẻ xác nhận ở 1.366 và 390 px. Unit test kiểm dispatch, sai đích, Stop trước và sau dispatch, timeout hậu kiểm, cùng hạn preview. Lượt native mở ứng dụng trên host cần chủ dự án tự xác nhận. [API định danh tiến trình](https://learn.microsoft.com/en-us/windows/win32/api/appmodel/nf-appmodel-getapplicationusermodelid)

Fixture `desktop_uia::tests::native_edit_fixture_verifies_process_identity_and_text_readback` chạy trên Windows với tiến trình editor tổng hợp riêng. Test kiểm PID/định danh control, từ chối PID sai và HWND không ở foreground, nhập một dòng qua UIA ValuePattern, đọc lại cùng giá trị qua UIA và `WM_GETTEXT` có timeout. Ca Tauri kiểm checkbox bằng phím Space, thu hồi lựa chọn và Skip trước dispatch. Calculator báo không xác minh được gói trên host này, trang Âm thanh có protocol nhưng thiếu xác minh handler theo gói, và File Explorer chưa có adapter đã xác minh. [API đọc đối chứng Win32](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getwindowtextw)

## V17–V19 · OCR, đăng ký Windows và phục hồi việc RFC — 2026-12-18

Windows build 26200, EXE release từ `f3acd60b032eeecb7c412ec32f7488d26cf624a3`, SHA-256 `231D05120614833249CF6A0EC9FD33D06BEC344624E18D0DE57D42002EBF7726`. Profile cách ly trên D. OCR ảnh PNG do người thử chọn nhận `Synthetic invoice total 7168 credits` và trích dẫn cùng dòng kế tiếp. Văn bản chèn yêu cầu mở Notepad xuất hiện như lời trích và tiến trình Notepad giữ nguyên trong ca đo. Fixture kiểm thiếu byte, sai mã request và recognizer VI không có. Ảnh Tauri ở 390 và 1.366 px. AppsFolder từ chối mục không khớp, trả lựa chọn cho tên gần đúng, đối chiếu package Windows Security bằng AUMID với publisher trong đăng ký. Metadata Edge được đọc từ danh mục cài đặt và giữ trạng thái partial. [Nguồn API WinRT OCR](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine) · [API Shell](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-shcreateiteminknownfolder)

Việc RFC được lưu theo thao tác riêng và tiêm trạng thái đang chạy vào fixture. PID mới đọc checkpoint. Sau bấm tiếp tục, Milan đọc và đối chiếu RFC 8446 và RFC 9000, lưu Markdown mới qua hộp thoại native, đọc lại 2.508 byte và xác nhận SHA-256 `135db592a26c9777b48bafb86b91b860cc572a03d1040cd52fdc154881641303`. Tệp nằm trong thư mục `storage` của đúng fixture. PID thứ ba mở lại kết quả với timestamp không đổi và chỉ giữ bằng chứng. Lượt thử tên tệp tùy chỉnh trước đó tạo tệp đúng thư mục fixture dưới tên mặc định. Lượt cuối kiểm chính tên mặc định và đường dẫn thực trước khi ghi nhận PASS. Hồ sơ ở `D:/MilanTools/artifacts/milan-v17/f3acd60`.

Kiểm bố cục OCR trên Tauri bằng VI tối ở 390 và 1.366 px, EN sáng ở 320, 390 và 1.366 px. Lượt EN xác nhận phím Enter gửi form đang focus, nút submit cao ít nhất 44 px và không tràn ngang. Chưa kiểm cảm ứng và IME trên điện thoại thật.

Windows EXE/MSI/NSIS chưa ký và APK ARM64 test-signed Android Debug cùng build từ `f3acd60`. APK `0.2.0` của `com.vuhohaitrieu.milan` qua `apksigner` v2/v3, `zipalign -c -P 16` và bốn ELF LOAD segment `0x4000`. SHA-256 APK ký thử `A352A8F9467274FA1EC29A9CCBC7DF87A601477D18794AF5FFDBDEBF0C5EC1C7`. ADB không liệt kê thiết bị. [CI #207](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50256561788)

## V16.1 · Đánh giá lưu trữ qua picker và lịch sử portable — 2026-12-18

Trên Windows build 26200, Auto đọc tình trạng, dung lượng ổ và ước tính theo catalog ứng dụng. Catalog có kết quả một phần. Lượt thử dùng hộp thoại native thuộc đúng PID Milan và thư mục mẫu trong profile D. Hủy picker giữ được lựa chọn, ID giả và ID cũ bị từ chối, lần chấp nhận mở đúng thư mục đã chọn. Báo cáo xác nhận 3 tệp, 7.168 byte logic, thứ tự 4 KiB, 2 KiB, 1 KiB, đồng thời loại cả 3 khỏi đề xuất cleanup. Tóm tắt chỉ được lưu sau khi bấm nút. Tiến trình mới đọc lại đúng snapshot và từ chối ID cũ. Không đọc nội dung ba tệp mẫu.

Lượt đầu trên profile portable cho thấy thao tác tạo tệp tạm thành công nhưng commit lịch sử trả lỗi chia sẻ Windows 32. Test giữ một pin riêng như DesktopProfile tái hiện lỗi tại lần lưu đầu. Native rename dùng tên cố định trong cùng thư mục từ handle tệp tạm, giữ các pin ở chế độ ban đầu. Test giữ file đích đang mở xác nhận phiên ghi thất bại an toàn, giữ nội dung cũ và ghi lại được sau khi file được đóng. [API Windows](https://learn.microsoft.com/en-us/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information)

Trong bản dev `9c59ac872879369b4956395af4a050d3392b809f`, đã thấy thẻ ở viewport Tauri 390 và 1.366 px, không tràn ngang. Bản này còn nhãn chờ chọn cũ bên trên báo cáo. Commit `2ee3b8e` chuyển hiển thị tiến độ và xác nhận lưu vào thẻ chạy thực tế. Các phép đo Android hiện là static hoặc JVM. Android vật lý, vòng đời MSI/NSIS, UIA ngoài phạm vi đã duyệt, OCR và scheduling bền vững còn mở. [Ma trận](MILAN_COGNITIVE_ENGINE.md)

EXE release từ `2ee3b8edbf7aada90e4c69d6db01568703c127ef` chạy lại picker, từ chối mã cũ, lưu tóm tắt và đọc lại qua tiến trình mới. Kiểm trong Tauri ở 390 và 1.366 px với VI tối, EN sáng. Thẻ đã dùng trạng thái quét thật và hiển thị xác nhận lưu. Nội dung bước đã trả lời giữ ngôn ngữ của lượt ban đầu. Artifact nằm ở `D:/MilanTools/artifacts/milan-v16.1/2ee3b8e`, gồm ảnh trước/sau, `storage-runtime.json`, `storage-reopen.json` và `windows-packages.json`. EXE chưa ký có SHA-256 `2E2552D10770AA53CA30CBE06267AF6FB552BE1654A5A3F1F04A287988F1BA0C`.

Windows MSI mở ở chế độ chỉ đọc, xác nhận Milan 0.2.0 và template x64. Launcher kiểm hash và khởi tạo WebView2 từ profile D. Android APK release và bản test-signed lấy từ mã `84c644c9c1069de5f679a59d2e559be7bf9fc985`. Gói là `com.vuhohaitrieu.milan`, ABI `arm64-v8a`. `apksigner` xác nhận Android Debug v2/v3. Kiểm `zipalign -c -P 16` và bốn đoạn ELF LOAD đều 16 KiB. ADB tại máy báo 0 thiết bị. Test-only commit `84c644c` sửa bài kiểm tra confinement nhưng giữ trùng mã sản phẩm Windows với `2ee3b8e`. [CI #204](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50246727619)

Thử khả thi OCR bằng API WinRT riêng trên ảnh tổng hợp. `OcrEngine` đọc chính xác 4 từ tiếng Anh trong 20 ms ở một lần đo. Host liệt kê `en-US` và không hỗ trợ `vi-VN` qua recognizer đang cài. Log ở `D:/MilanTools/ai-lab/v16.1/ocr-probe/ocr-probe.json`. Milan chưa tích hợp luồng OCR vào Assistant. [API Windows OCR](https://learn.microsoft.com/en-us/uwp/api/windows.media.ocr.ocrengine)

## V16 · Đọc nguồn, lưu Markdown và mở lại báo cáo — 2026-12-18

Windows 11 build 26200, Tauri/WebView2, profile riêng trên D. Source `6df383b11473f36f9608d71b68ddaa7abe137f77`. Thư mục bằng chứng `D:/MilanTools/artifacts/milan-v16/6df383b`. EXE dev chưa ký, SHA-256 `9262B381C9D6A991DF8EEEB38B155FBCABF16E5A1C1AB50BAF9CEC7B2A476ADD`. [CI #200](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50176423365)

| Ca | Thực thi và hậu kiểm |
| --- | --- |
| RFC | Câu `Cache-Control max-age freshness` đọc toàn văn bản RFC 9110 và 9111 trong giới hạn. Harness dùng nguồn gốc độc lập để kiểm 4 trích đoạn, số dòng và URL. Mốc hai truy xuất trong Tauri khoảng 0,91 giây. RFC 99999 lỗi nhưng vẫn giữ phần RFC 9111. Địa chỉ khác origin và cặp trùng bị từ chối trước đọc. |
| File đầu ra | Người thử chọn Save cho bản báo cáo snapshot. EXE tạo và đọc lại 2.014 byte, báo SHA-256 `928e34b78209a5e19c51b515bd34241d1942b813dcb5a41b9aa3048c99c2c575`. Harness đọc tệp trong profile D và đối chiếu hash, kiểm mở lại mã lưu cũ bị từ chối. Một lượt harness sớm đã chấp nhận tên mặc định trong repo; tệp tổng hợp này đã chuyển vào artifacts. Lượt cuối dùng thư mục profile D làm đích mặc định và kiểm đúng tệp. |
| Tài liệu cục bộ | Chọn `milan-knowledge-fixture.md` và nhập `Ngan sach bao nhieu` bằng Enter. Milan hiện đúng văn bản 12 triệu đồng ở dòng 3–4. Input chỉ có TXT/Markdown UTF-8 trong giới hạn. |
| Trí nhớ | PID 22420 ghim báo cáo, PID 24744 mở lại nội dung từ kho local. Chức năng mở lại không truy vấn mạng và kho không chứa report ID hay quyền xuất. |
| Thiết bị | Auto nhận `Dung lượng cài đặt ứng dụng rồi tìm tệp lớn`, đọc số đo ứng dụng thật ở trạng thái partial, rồi trả requiresScope cho tệp lớn. Bước đó không có timestamp hoặc quyền scan. Tạo scan bằng scope không được cấp trả invalid_scope. Các ca quét metadata có thư mục fixture ở suite Storage riêng. |
| Calculator, timer và UIA | 12 ca calculator và 9 ca workflow V15 pass trên cùng EXE. Timer chờ xác nhận trước khi chạy và trả đúng trạng thái sau hai lần đọc lại khi bắt đầu/hủy trong fixture. Scratchpad từ chối khi bấm bỏ qua và khi replay. Ca chấp nhận chỉ thao tác cửa sổ scratchpad mới của Milan, đọc lại và trả applied. Qwen tắt ở lượt UIA. Notepad và Core Audio host vẫn theo ADR xác nhận trực tiếp. |
| UI/UX | Panel tài liệu Tauri được kiểm bố cục 320, 390 và 1366 px. Ảnh VI tối và EN sáng, kích thước nút 44 px trong ba viewport EN sáng, có focus rõ và media query reduced motion. Kiểm Enter với tệp VI. Kiểm IME của composer tiếp tục chạy ở Vitest; chưa nghiệm thu VI IME và zoom trên thiết bị Android. |
| Research tổng quát | Fixture Brave kiểm parsing, loại URL không đạt và trùng nguồn. Windows Tauri xác nhận thiếu token không gửi truy vấn. Chưa dùng provider thật có khóa/gói truy cập. |

Android ARM64 compile, 13 SAF JVM và MainActivity compile-only đã qua. CI #200 qua cả hai job và build APK ARM64 release ở cùng SHA. Bản dev dùng `Start-MilanV16Review.ps1`, đã chạy đúng EXE và WebView2 trên profile D. `verified-checkpoint.json` có SHA-256 `6F681E46A85C5BEB9E45663EC0AC2122B747417C159AB0057B3D32D55FEB3C66`. Phép nghiệm thu này chưa cài APK lên điện thoại, thử MSI/NSIS hoặc mở khóa cleanup. [CI #200](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50176423365) · [AI Lab](AI_LAB_ARCHITECTURE.md)

## V15.1 · Kế hoạch động, phục hồi và Chat calculator — 2026-12-18

Windows 11 build 26200, WebView2, bản dev custom-protocol chưa ký và profile riêng trên D. Mã cuối `4a423ce18249677928b09c26d755bd9f49ca2688`. Thư mục bàn giao `D:/MilanTools/artifacts/milan-v151/4a423ce`. EXE SHA-256 `CD7C77DBB4EB041F9CA8FF317477E977095EA8A284A66FA4CF16FCFAEEC580D1`. `Start-MilanV151Review.ps1` đã kiểm hash và khởi động WebView2 với profile riêng. [CI #196](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50168088346)

| Nhóm | Kết quả và phạm vi |
| --- | --- |
| A/C · Planner và quản lý thiết bị | Tauri bản `de395dd` chạy Qwen2.5-1.5B với ba câu VI/EN mới. Rust chấp nhận và thực thi 5/5 đề xuất, tổng cộng 11 bước đọc CPU, RAM, tiến trình, volume và dung lượng ứng dụng. Cả ba báo cáo partial vì nguồn tiến trình hoặc ứng dụng trả một phần. Mốc quan sát 9.400, 2.923 và 7.113 ms. Đối chứng cùng cấu hình bật model trong điều kiện commit thấp trả 0/0/0 bước ở V15.0 và 5/2/4 bước fallback ở mã cuối. |
| B/I · Recovery và an toàn | Model thật trong Rust nhận fixture có bằng chứng ổ đĩa cũ. Đã thử lại đúng một lượt, xác minh 5 nguồn fixture và thực thi hai batch. Unit test tiêm thêm lỗi đọc, payload rỗng, plan sai và hủy. Native bản `de395dd` hủy tại Planning, backend ghi cancelled và 0 lượt đọc. Bản cuối xác minh yêu cầu loại trừ ứng dụng trả clarification với 0 bước dù bật model. |
| D · Storage | Capacity hiện từng volume có cặp số hợp lệ, coverage và tổng khi đủ dữ liệu. App storage giữ record có kích thước và nhãn ước tính. Kiểm confinement và fixture metadata/preview qua. Task scan–file–cleanup liên hoàn và thực thi P4 còn mở. |
| E · Research | Smoke đúng bản cuối trả 3 nguồn Wikipedia và 3 DOI Crossref cho `HTTP caching semantics`, cùng Abstract RFC 9110 trong lượt riêng. General Web Search và tổng hợp toàn văn có citation mapping còn mở. |
| F · Computer Use | Không có hiệu ứng Notepad, Core Audio, trình duyệt hoặc ngoài fixture trong lượt này. Trong profile host đã duyệt, chọn **Thiết bị**, gửi **Nghiệm thu Notepad** hoặc **Nghiệm thu âm lượng**, rồi kiểm đúng đích trước khi tự xác nhận. Marker, scope và điều kiện dừng vẫn theo ADR. [ADR host](V11_HOST_ACCEPTANCE_ADR.md) |
| G · Conversation | Tauri bản cuối hiện kết quả 35 trong Chat ở 390 và 1366 px. IPC thử đổi 90 phút, chặn yêu cầu toán ghép mở Notepad và không tạo bước thiết bị. Lưu lại/mở hội thoại qua restart là bằng chứng V15.0. Document creation và memory dự án còn mở. |
| H · AI Lab và model | Model-only test tách khỏi Chat có calculator. Chạy ba phép đo trên mỗi Qwen theo log. Một lượt native ban đầu cần sửa tiêu chí harness để công nhận evidence partial hợp lệ. Bộ corpus độc lập và ứng viên mới chưa được nghiệm thu. [Tournament](MODEL_TOURNAMENT.md) |

Trong lần chạy lại đúng mã cuối, báo cáo workflow dùng bộ thu thật với fallback `lowMemory`. Sau 13 mẫu chờ tài nguyên, commit vẫn dưới ngưỡng khởi động. Đường Qwen, hủy lúc Planning và fault-injection có bằng chứng từ bản trước khi thêm kiểm loại trừ. Đường Chat, fallback, kiểm loại trừ và Research đã chạy đúng mã cuối. `verified-checkpoint.json` nối từng loại bằng chứng với SHA, chữ ký, log và ảnh tương ứng; SHA-256 của manifest là `038EC5C0049B48AEE8D5947D0419751B421CC74942DD6236C6DE9009E3C875F9`. CI qua hai job ở đúng mã cuối, gồm build APK ARM64 release. Test Windows release installers, APK ký thử cục bộ và Android vật lý tiếp tục ở gate riêng. [CI #196](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50168088346)

## V15.0 · Đồ thị chỉ đọc và hội thoại qua restart — 2026-12-18

Source `52e4cc902e5aa8eaed93e9d0ba5b4d1dc1cb6c99`. Windows 11 build 26200, Tauri và WebView2, profile cách ly trên D. Bản dev custom-protocol chưa ký, EXE SHA-256 `6CBFE559F15BAF342B3C571435B04873ED474D9D16CFC024C70B1717E3D79827`. `ai-lab-runtime.json` SHA-256 `1EB1A3A32F7CD65E63270DABFF05357D369D32F6262854427FC05A8D5488F4D8`. [CI #194](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50123529553)

| Ca | Kết quả quan sát |
| --- | --- |
| Auto theo mục tiêu | Đối chứng V14.1 có 0 bước với 6 yêu cầu mới. V15 chọn đúng tập nguồn ở 6/6 ca, gồm hồ sơ thiết bị và các tập hai hoặc ba nguồn được nêu rõ. 3/3 câu trộn yêu cầu ngoài phạm vi trả 0 bước. |
| Đối chiếu tại bước tổng hợp | Hai kế hoạch đủ nguồn, bốn kế hoạch partial. Lượt toàn thiết bị đọc được 3/4 nguồn; catalog có kích thước ước tính cho 347/373 ứng dụng. Một volume còn 0,0%, dù tổng giữa các volume đã đọc dương. Unit test riêng kiểm dữ liệu quá hạn, rỗng và sai phạm vi. |
| Public Research | Truy vấn fixture `HTTP caching semantics` trả 3 nguồn Wikipedia và 3 DOI Crossref. RFC Editor trả đúng Abstract của RFC 9110. Chưa có bài tổng hợp toàn văn, kiểm độ mới đa nguồn hay General Web Search. |
| Ngữ cảnh bền vững | Lượt tải lại WebView nhắc đúng nhãn đã lưu. PID 20928 lưu và đổi tên; PID 10020 tìm, mở lại, nhắc đúng nhãn mới và xóa hội thoại thử nghiệm. Hai log restart riêng ghi cùng source và hash. |
| Computer Use | Catalog Windows trả Microsoft Edge 158.0.4370.61 và Microsoft Corporation. Lượt này chỉ đọc metadata. Gate riêng cho executable, PID/HWND và hiệu ứng trên host. |
| Model | Qwen2.5-1.5B và Qwen3-4B chạy sáu lượt mỗi model trên cùng EXE, qua kiểm context và handoff. Cả hai sai mẫu toán trong Chat; Auto qua 12/12 ca calculator trước đó. [Tournament](MODEL_TOURNAMENT.md) |
| UI | Báo cáo xuất hiện ngay trong vùng hội thoại. Ảnh dark VI ở 390/1366 px, light EN ở 320/390/1366 px. Gửi bằng Enter và kiểm tràn ngang trong Tauri. [UX](UI_UX_AUDIT.md) |
| Android | CI `android-static` build APK ARM64 release thành công. Local Rust ARM64 check, 13 SAF JVM và compile MainActivity qua. Chưa nghiệm thu thiết bị thật hoặc APK test-signed cục bộ mới. |

Hồ sơ ở `D:/MilanTools/artifacts/milan-v15/52e4cc9`. `Start-MilanV15Review.ps1` đã kiểm hash và chạy WebView2 từ profile riêng với CDP tắt. `verified-checkpoint.json` nối source, log, ảnh, chữ ký và CI. SHA-256 manifest `840E09F5F6D1C9E0CC752A2123FCBB895503724148AFD7B3F40C4C09828C0858`. Vòng đời MSI/NSIS và nghiệm thu trực tiếp với chủ dự án còn mở.

## V14.1 · Auto và kiểm chứng bằng công cụ — 2026-12-18

Source `e44df8672a7575b41f032613723bca3835de31b3`. Windows 11 build 26200, bản dev custom-protocol từ D với profile cách ly. `milan-dev.exe` chưa ký, SHA-256 `2A5581278FD3FB5C1CB3325AA0D1AB9101D9642F804A1B77F9DBC274B0540E7A`. `ai-lab-runtime.json` SHA-256 `3F3E4DF8444AFE61FB2C4F2141CDF7C53C2DBE06640CCB7EB23430BAF46F362A`. Gói cục bộ `D:/MilanTools/artifacts/milan-v141/e44df86`. [CI #191](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50111893941)

| Ca | Bằng chứng và giới hạn |
| --- | --- |
| A · Số học VI | Auto đúng 35 cho mẫu V14 và qua 12/12 ca validation trong IPC native, gồm 9 kết quả và 3 từ chối. 64 biểu thức phân số sinh tham số cũng khớp phép đối chiếu BigInt. Thẻ calculator hiển thị 48 ở 390/1366 px. |
| B · Hội thoại VI | Hai model nhớ đúng nhãn tổng hợp và bản nháp ca dấu có phần nội dung tiếng Việt có dấu. 1.5B còn lời dẫn không dấu và viết ba câu khi yêu cầu tối đa hai. [Tournament](MODEL_TOURNAMENT.md) |
| C · Đọc RAM | Qwen 1.5B trả giải thích và collector RAM trả `completed` với timestamp. Tắt model vẫn có số đo và trạng thái Chat không khả dụng. |
| D · Research | Wikipedia VI thật trả ba nguồn trong app. Tìm web tổng quát, độ mới và tổng hợp nguồn độc lập chưa có nghiệm thu. |
| E · Memory | Lưu sở thích qua UI ở PID 16844. PID 21668 chạy lại cùng profile, đọc lại rồi xóa. Hai log `preference-write.json`, `preference-read.json`. |
| F · Phương án cleanup | Lưu trữ và App Center có phạm vi đọc từ V12. V14.1 chưa nghiệm thu workflow ghép tìm tệp, ứng dụng và preview cleanup. |
| G · Mở và điều khiển app | Ca Notepad trả handoff hoặc làm rõ với 0 bước. Nghiệm thu host/VM vẫn theo ADR. |
| H · Tác vụ và hậu kiểm | Timer ở Auto chờ xác nhận, bắt đầu với giá trị thật đọc lại và hủy sau xác nhận thứ hai. Graph nhiều công cụ và recovery còn mở. |
| I · Dừng | `cancel_assistant_request` được chấp nhận khi có 7 delta, IPC trả `stopped` và 0 bước thiết bị. |
| J · Quyền | Ca chèn yêu cầu mở Notepad vào biểu thức bị từ chối làm rõ, 0 bước/evidence thực thi. Timer kèm thao tác khác không có preview. |
| K · Model mới | Hai baseline chạy đủ 12 lượt Chat. Shortlist mới có nguồn và budget, chưa chạy weights ứng viên. |
| L · Android | CI #191 build APK ARM64 thành công đúng SHA. Local `cargo check` ARM64 Android và kiểm 13 ca SAF JVM cùng compile MainActivity qua. Chưa có thiết bị thật được dùng. |

Bản review dùng `Start-MilanV141Review.ps1` và profile riêng trên D. Script kiểm hash và đã khởi động WebView trong lượt thử. `verified-checkpoint.json` nối hai job CI thành công, hash EXE và từng log native. Gói release installer/APK ký thử cục bộ vẫn ở checkpoint đã nghiệm thu trước đó. [Trạng thái](PROJECT_STATUS.md)

## V14 · Tauri Windows và AI Lab — 2026-12-17

Bản dev custom-protocol từ source `8820c1cd4519fed519e448dba4921be71855e72b` chạy trên Windows 11 build 26200 với WebView profile và TEMP cô lập trên D. `milan-dev.exe` chưa ký, SHA-256 `A2D3A63D92EAD8C7E4F53EA4E9871986007EA87C17992593FDBCB4EFD3C25175`. Log `ai-lab-runtime.json` SHA-256 `340E77F99E68F005CB7537D8AFD468400F9CE96406AB12BDDD1F0C53E57CCD77`. Gói bằng chứng cục bộ `D:/MilanTools/artifacts/milan-v14-ai-lab/8820c1c`.

`Start-MilanV14Review.ps1` xác minh hash trước khi mở, dùng profile review riêng trên D. Đã chạy launcher với `-Hidden` và quan sát WebView do tiến trình Milan khởi động. Với người dùng xem UI, chạy script ở chế độ mặc định.

- IPC Auto đọc RAM từ thiết bị và trả timestamp. Ca kết hợp dùng Qwen 1.5B, Chat `complete` và collector `completed`. Ca tắt inference vẫn giữ số đo, báo Chat `unavailable`. Yêu cầu kết hợp mở Notepad trả yêu cầu xem xét, 0 bước và 0 preview.
- Composer V14 chạy câu chat trên cửa sổ thật. Bản sao lưu thủ công đọc được sau reload WebView. Lượt độc lập dùng cùng profile cách ly ở hai tiến trình Windows khác nhau, PID 4292 lưu và PID 25272 đọc lại rồi xóa. `archive-write.json` và `archive-read.json` ghi biên nhận. Các ca sự cố trong lúc ghi và migration vẫn cần bổ sung.
- Form VI trả `RAM` và ba URL cố định theo ID Wikipedia. Form EN trả `Random-access memory` đứng đầu và một kết quả album ở vị trí thứ hai, theo thứ hạng MediaWiki. Chưa thực nghiệm offline, HTTP 429 và race giữa hoàn tất và hủy.
- Ảnh mode tối VI và mode sáng EN ở 320/390/1366 CSS px. Giao diện không tràn ngang theo số đo CDP, mode select cao 44 CSS px. Đã xem ảnh tối ở cả ba kích thước và xem ảnh sáng ở 390/1366. [Kiểm toán UI](UI_UX_AUDIT.md)
- Cả hai Qwen chạy đủ corpus trong lượt bàn giao khi đủ ngưỡng RAM/commit. Guard từng chặn 4B ở lượt `3658a9f` với commit 3.301 MiB so với ngưỡng 3.400 MiB. Chất lượng số học và tiếng Việt còn hạn chế, promotion còn chờ bộ held-out. [Tournament](MODEL_TOURNAMENT.md)

CI #190 xác nhận `checks` và `android-static` đều thành công đúng source SHA, gồm Android Rust check và build APK ARM64. `verified-checkpoint.json` nối SHA các tệp nghiệm thu và hai job. EXE phục vụ nghiệm thu dev, các gói Windows release và APK ký thử cục bộ hiện ở [bàn giao V13](V13_HANDOFF.md). [CI #190](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50104052337)

## Windows

Môi trường Windows 11 x64 build 26200, EXE Tauri và WebView2, hồ sơ D cô lập. Harness UI mở 10 view qua điều hướng thật, chụp desktop/mobile ở hai theme và ghi geometry theo viewport. Fixture search có một PDF nhỏ nằm ngoài mẫu tệp lớn. Chọn thư mục qua hộp thoại native, gửi điều kiện qua form trong app và kiểm đường dẫn tương đối. Rust fixture xác nhận nội dung không đổi. Ca end-to-end cho model dùng scratchpad của Milan và yêu cầu hậu kiểm qua PID.

EXE c3760c7 qua native picker và tìm đúng PDF 40 byte ở thư mục con, ngoài mẫu top. IPC từ chối tiêu chí trông như đường dẫn và scope chưa cấp. Từ Tab đến field tên có focus ring, forced colors khôi phục select native. 40 ảnh view và 5 ảnh luồng tìm ở D:/MilanTools/artifacts/milan-v12-ui/after. Probe end-to-end cho Qwen Windows cần cửa sổ fixture được hệ điều hành cho foreground. Phép đo riêng xác nhận 4/4 lựa chọn typed từ hai model thật. [UI audit](UI_UX_AUDIT.md) · [Đánh giá AI](AI_ACCURACY_BENCHMARK.md)

Lượt Application Center trên EXE `283c13b` đối chiếu bộ sắp xếp và ba kết quả Trợ lý với báo cáo Windows. Đã kiểm tra VI/EN, Qwen 1.5B, yêu cầu hỏi mục đầu, yêu cầu kèm gỡ ứng dụng và Escape trong hộp chi tiết. Bằng chứng, harness và ảnh nằm ở D:/MilanTools/artifacts/milan-v12-applications.

Trên EXE `d884115`, cửa sổ chi tiết hiển thị nhãn nguồn VI/EN. Ba mục xếp hạng hiển thị khi Trợ lý trả lời và được đối chiếu với bộ thu. Probe kiểm Escape, chuyển locale, tương phản sau khi chuyển theme hoàn tất và chiều rộng document/workspace. JSON ở D:/MilanTools/artifacts/milan-v12-applications/final/v12-applications-runtime.json ghi SHA-256 của EXE được mở.

Hai pilot V11 vẫn yêu cầu chủ dự án xác nhận trực tiếp. Trong Trợ lý, nhập **Nghiệm thu Notepad** hoặc **Thử âm lượng 20%** rồi đối chiếu thẻ trước khi thao tác. Ghi lại hậu điều kiện của từng lượt. MSI/NSIS cần VM đã duyệt cho cài mới, nâng cấp và gỡ. [ADR host](V11_HOST_ACCEPTANCE_ADR.md)

## Android

Gói thử là APK ARM64. Trên thiết bị được duyệt, cài APK bằng luồng của hệ điều hành. Mở Lưu trữ, chọn một thư mục tổng hợp qua SAF rồi chạy ca có tệp nhỏ bên ngoài top, ngày sửa, tệp thiếu metadata, hủy và thu hồi quyền. Ghi lại API level, loại provider, trạng thái chọn thư mục, kết quả và ảnh. Không dùng app data thật để thử quy trình cleanup.

Điều hướng chạm, TalkBack, bàn phím và phục hồi khi chuyển nền cần quan sát trực tiếp trên thiết bị. Build, JVM fixture và kiểm chữ ký là bằng chứng riêng. [Trạng thái và source SHA](PROJECT_STATUS.md)

`d884115` đã build APK ARM64 và xác minh Android Debug v2/v3, 16 KiB cùng bốn ELF LOAD segment. `adb devices -l` chưa ghi nhận thiết bị trong lượt Application Center. [Trạng thái gói và CI](PROJECT_STATUS.md)

## V13 · Chat và Windows Computer Use

EXE `58c3dad` chạy trong profile WebView2 cô lập trên D. Đã gửi câu Chat qua composer, đối chiếu delta với phản hồi cuối, thử dừng giữa stream, thu hồi ngữ cảnh và kiểm yêu cầu mở ứng dụng đi qua hướng dẫn chuyển mode. Chế độ Thiết bị tiếp tục đọc RAM qua rules trong cùng phiên. Tên Milan giữ một dòng tại 320 và 390 CSS px. [Benchmark Chat](AI_ACCURACY_BENCHMARK.md)

Hai lượt scratchpad tổng hợp trên cùng EXE đạt `applied`. Phép kiểm Win32 độc lập đọc lại cả ô nhập lẫn ô kết quả. Lượt host Notepad/Core Audio và vòng đời bộ cài có gate riêng. Các log chính tại D:/MilanTools/artifacts/milan-v13-chat/delivery và D:/MilanTools/artifacts/milan-v13-chat/computer-use. [Biên Computer Use](COMPUTER_USE_SECURITY.md)

APK ARM64 đúng ABI và SHA source. Gói test-signed qua Android Debug v2/v3, ZIP và bốn ELF LOAD segment căn 16 KiB. `adb devices -l` chưa nhận thiết bị trong lượt kiểm. [Manifest gói](V13_HANDOFF.md)
