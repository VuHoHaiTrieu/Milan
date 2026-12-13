# Milan V7 · Thực thi có phạm vi và nghiệm thu

Checkpoint đầu `86c7890d6dfc50eb205a57bb59c9b3f9f8db80ef`. Mã nguồn ứng viên `6955837b36b72abf9165a54f07fbf4973de9b607` trên `feat/android-foundation`. Môi trường Windows 11 Home Single Language build 26200, tài khoản thường, công cụ và đầu ra ở `D:\MilanTools`.

## Quyền theo từng hành động

| Hành động | Cần quyền hoặc môi trường | Phạm vi và bằng chứng |
| --- | --- | --- |
| Phát triển, build và thử fixture | Chỉ thị V7 cho phép. | Mã nguồn, build/dev tools hiện có và dữ liệu tổng hợp trong workspace hoặc ổ D. |
| Mở Calculator Windows | Phê duyệt riêng và máy thử có Calculator đã đăng ký. | Một lần mở AUMID `Microsoft.WindowsCalculator_8wekyb3d8bbwe!App`, tài khoản thường, xác nhận riêng trên kế hoạch và quan sát cửa sổ. Host hiện tại thiếu gói. |
| Mở Battery Saver Windows | Phê duyệt riêng và bằng chứng route ràng buộc đúng Windows Settings. | Một lần mở `ms-settings:batterysaver`, quan sát trang được mở. Host trả bằng chứng protocol một phần. Không áp dụng kết quả truy vấn chung để thay thế kiểm tra package. |
| Mở các trang Wi-Fi, Bluetooth, Storage, Display, Network và App details | Duyệt từng đích trên từng nền tảng sau khi xác minh handler. | Chỉ điều hướng. App details Android giới hạn vào package Milan. Windows chưa có đích App details cho bản Milan unpackaged. |
| Cài APK thử và mở ứng dụng trên Android | Chủ dự án chỉ định thiết bị ARM64 thử và phê duyệt cài APK. Quyền mở riêng cho `com.google.android.calculator`, `com.android.chrome` hoặc Battery Saver. | Ghi SHA APK, phiên bản OS, package/component và bằng chứng chữ ký. Ghi riêng OS nhận yêu cầu và activity quan sát. Test TalkBack, SAF cấp/hủy/thu hồi trong thư mục fixture, lifecycle và giới hạn package visibility. |
| Đọc nội dung để xác minh trùng | Chọn thư mục Windows qua native dialog, quét metadata thành công và đồng ý đọc ở hộp thoại Windows riêng. Trợ lý cần thêm quyền chủ dự án nếu thử trên dữ liệu của họ. | Tối đa 32 tệp, 2 MiB/tệp và 32 MiB đọc tại chỗ cho mỗi lượt. Đường dẫn do chủ dự án chọn và duyệt trước khi đọc dữ liệu thật. |
| Cài mới, nâng cấp và gỡ trên Windows | VM cô lập có snapshot, tài khoản thử và cho phép chạy MSI/NSIS theo từng tệp. | Cài mới, nâng cấp từ bản đã xác minh, xem lại preferences và lịch sử fixture, gỡ và hoàn nguyên snapshot. |
| Cleanup/restore | Nghiệm thu Phase 3, review độc lập Phase 4, policy và phê duyệt cụ thể từng rule/đích. | Chỉ xem xét phạm vi hẹp có bằng chứng provenance. Cần phê duyệt riêng cho mọi lần thực thi trên dữ liệu thật. |
| Công cụ audit và emulator | Phê duyệt riêng nếu cài `cargo-audit` vào ổ D. Phê duyệt riêng trước khi cài emulator/SDK và thay đổi WHPX. | Công cụ phát triển chạy bằng tài khoản thường. Việc bật Windows feature hoặc khởi động lại thuộc chủ máy. |

Mỗi đích Settings dưới đây cần xác nhận riêng cho một lần mở trên một thiết bị thử, sau khi Milan xác minh handler. Tác động được xin phép là mở trang tương ứng.

| Trang | Windows | Android |
| --- | --- | --- |
| Pin | `ms-settings:batterysaver` | `ACTION_BATTERY_SAVER_SETTINGS` |
| Wi-Fi | `ms-settings:network-wifi` | `ACTION_WIFI_SETTINGS` |
| Bluetooth | `ms-settings:bluetooth` | `ACTION_BLUETOOTH_SETTINGS` |
| Lưu trữ | `ms-settings:storagesense` | `ACTION_INTERNAL_STORAGE_SETTINGS` |
| Hiển thị | `ms-settings:display` | `ACTION_DISPLAY_SETTINGS` |
| Mạng | `ms-settings:network-status` | `ACTION_WIRELESS_SETTINGS` |
| Chi tiết ứng dụng | Chưa có đích cho Milan unpackaged | `ACTION_APPLICATION_DETAILS_SETTINGS` của `com.vuhohaitrieu.milan` |

## Thiết bị thử

ADB chưa thấy thiết bị. SDK hiện tại có platform-tools, NDK, platform và build-tools. Chưa có emulator, ảnh hệ thống hoặc công cụ dòng lệnh đã giải nén. Host Intel Core i5-1340P có khoảng 16 GB RAM. Windows báo đang có hypervisor, khả năng WHPX của emulator chưa được xác nhận. Ổ C báo 0 byte trống ở thời điểm kiểm tra. Cần dung lượng hệ điều hành cho page file, cache và thành phần ảo hóa ngay cả khi đặt SDK ở D.

Phương án trên ổ D dùng bản command-line tools đã lưu trong `D:\MilanTools\downloads`, thành phần `emulator` và `system-images;android-36;google_apis;x86_64`. Metadata chính thức báo emulator Windows nén khoảng 452–457 MB và ảnh nén 1,90 GB. Dự trù 16–25 GiB trên D cho giải nén, userdata, cache và ảnh chụp trạng thái. SDK ở `D:\MilanTools\android\sdk`, `ANDROID_AVD_HOME=D:\MilanTools\android-avd`, dữ liệu/tệp tạm ở D. Cần kiểm tra tăng tốc WHPX, VT-x/EPT và driver đồ họa. Emulator x86_64 cần APK x86_64 phù hợp và bằng chứng runtime ARM64 vẫn cần thiết bị ARM64 được duyệt. [Yêu cầu Android Studio và Emulator](https://developer.android.com/studio/install) · [WHPX](https://developer.android.com/studio/run/emulator-acceleration) · [Đường dẫn Android SDK/AVD](https://developer.android.com/tools/variables)

## Xác minh tệp trùng và hồ sơ review Phase 3/4

Luồng V7 trên Windows sử dụng metadata từ job quét thông thường, giữ identity/kích thước/thời gian ghi của ứng viên trong Rust, lấy quyết định từ hộp thoại native và kiểm tra lại scope sau quyết định. IPC không nhận đường dẫn hoặc cờ đồng ý. Worker mở file bằng handle giới hạn chia sẻ, giữ thư mục cha được pin, loại reparse, placeholder, file đổi identity và file có nhiều hard link. Hash mẫu và hash toàn file chỉ lọc. Kết luận nhóm dùng so byte, giữ kết quả đã chứng minh khi lượt đọc bị giới hạn. Báo cáo được giữ trong job phiên, không xuất nội dung hoặc hash. Android hiện có metadata và SAF. Luồng đọc nội dung Android cần adapter và nghiệm thu riêng. [Windows sharing semantics](https://learn.microsoft.com/en-us/windows/win32/fileio/creating-and-opening-files)

Reviewer bắt đầu ở `src-tauri/src/storage.rs`, `duplicates.rs`, `duplicate_bytes.rs`, `scan_windows.rs`, `fixture_verification.rs`, `policy.rs` và `transaction.rs`. Phase 3 còn thiếu rule production có nguồn gốc kiểm chứng, nghiệm thu người dùng cho phạm vi/preview và duyệt luật trong catalog. Category nên đánh giá đầu tiên là scratch do Milan cấp phát cho job đã kết thúc, có manifest nội bộ, root dành riêng, identity ghi lúc tạo, hạn giữ và journal. Loại snapshot, log, journal, dữ liệu riêng tư, file đang hoạt động và path chưa chứng minh được ownership.

Phase 4 có đổi tên bằng handle và no-overwrite trong fixture, pin thư mục, test reparse/hard link, ghi journal trước rename, journal thất bại, xung đột restore, replay và đối chiếu khi tiến trình thử thoát. V7 bổ sung trường hợp journal đã tạo nhưng rename chưa chạy, cùng trạng thái thiếu cả hai slot. Cần độc lập xác nhận cross-volume trên thiết bị thử, ACL bị thu hồi, disk-full thật hoặc fault injection VM, mất điện, và thao tác production trong phạm vi được duyệt. Tự kiểm tra của nhóm triển khai chưa thay cho review độc lập. [Hồ sơ V6](ASSISTANT_V6_ACCEPTANCE.md)

| Kiểm tra review | Bằng chứng trong repo | Gate |
| --- | --- | --- |
| Provenance, phạm vi, đích bất biến, consent | `policy.rs` từ chối rule tắt, path escape, thay cặp candidate–identity, preview hết hạn và replay. `fixture_provenance_passes_read_only_preview_without_enabling_a_production_rule` cho preview thành công trong fixture. | Duyệt provenance/rule cụ thể, kiểm tra preview với người dùng, kiểm tra file được bảo vệ theo phạm vi production. |
| Identity nguồn, scope đích, pin thư mục, no-overwrite, reparse, hard link và concurrent change | `rename_pins_source_and_scope_and_rejects_a_late_destination`, `rename_rejects_reparse_sources_without_following_the_link` và `quarantine_and_restore_move_only_the_fixture_and_never_overwrite`. | Xác nhận trên filesystem và VM mục tiêu, gồm thay quyền ACL giữa các bước. |
| Journal bền, crash, khởi động lại, restore conflict và partial | `journal_write_failure_prevents_the_move`, `recovery_after_child_interruption_is_idempotent_and_rechecks_identity`, `recovery_classifies_a_prepared_but_unexecuted_move_without_retrying` và `recovery_simulation_covers_faults_without_filesystem_access`. | Nghiệm thu cross-volume trên hai ổ thử, crash/power-loss và disk-full có fault injection. Chốt hành vi khi journal hoặc cả hai slot không thể xác minh. |

## Điều hướng native, trí tuệ và tự động hóa

Windows Calculator dùng AppInfo/AUMID đóng gói. Chrome desktop cần cơ chế định danh và kích hoạt đáng tin cậy. Windows Settings dùng allowlist URI và vẫn phân biệt protocol với package đã xác minh. Android gắn thêm SHA-256 của tập chứng chỉ cài đặt hiện tại vào evidence đích, cùng package, activity và thời gian cài. Việc đối chiếu này giúp phát hiện thay gói giữa hai lần đọc. Nhà phát hành tin cậy và runtime vẫn cần xác nhận trước khi bật dispatch. [Windows activation](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-iapplicationactivationmanager-activateapplication) · [Windows Settings](https://learn.microsoft.com/windows/apps/develop/launch/launch-settings-app) · [Android SigningInfo](https://developer.android.com/reference/android/content/pm/SigningInfo)

Trên host, `Get-StartApps` thấy Chrome và Windows Settings. Calculator chưa được đăng ký. `Get-AppxPackageManifest` cho thấy Settings hệ thống được ký với `SignatureKind=System` và không khai báo protocol `ms-settings` trong package đó. Điều này phù hợp với truy vấn WinRT của V6, kết quả protocol chung có thể dùng nhưng truy vấn theo package trả `NotSupported`. Chưa có quan sát cửa sổ Calculator, Chrome hoặc trang Settings trong V7. Android có kiểm tra biên dịch và package, còn cần thiết bị để quan sát activity và hành vi SAF. [Hồ sơ V6](ASSISTANT_V6_ACCEPTANCE.md)

| Tập | Kế hoạch và trạng thái | Đích | Đề xuất sai |
| --- | ---: | ---: | ---: |
| V6 với parser V6 | 37/50 | 11/14 | 0 |
| V6 với parser V7 | 49/50 | 13/14 | 0 |
| Phát triển V7 với parser V7 | 50/50 | 11/11 | 0 |
| Tập đánh giá V7 đóng băng sau khi viết parser | 31/40 | 7/10 | 0 |

Chạy lại parser V6 ở bản sao tạm của `86c7890` có in từng ca lệch. Cả 13 ca đều trả hỏi lại. Parser V7 xử lý 12 ca trong số này trên cùng corpus.

| Câu V6 chưa khớp | Phân tích và kết quả V7 |
| --- | --- |
| Pin của máy còn bao nhiêu nhỉ? | Câu hỏi tự nhiên về pin. V7 nhận mẫu và xử lý từ đệm cuối câu. |
| Show me the battery level, please | Câu đọc pin có lời lịch sự. V7 nhận mẫu và bỏ phần đệm “please”. |
| What is eating RAM right now? | Cụm “eating RAM” hỏi về tiến trình. V7 nhận intent tiến trình. |
| Bộ nhớ chính còn dư bao nhiêu? | “Bộ nhớ chính” chỉ RAM trong mẫu này. V7 nhận intent đọc RAM. |
| Could you bring up Google Chrome for me? | Mở Chrome bằng cụm “bring up” và câu lịch sự. V7 nhận đúng Chrome. |
| launch the calculator | Mở Calculator có mạo từ. V7 nhận đúng Calculator. |
| open calcualtor | Lỗi gõ tên app. V7 vẫn hỏi lại để người dùng xác định đích. |
| list my apps and show Wi-Fi status | Yêu cầu hai bước. V7 khớp cả danh sách ứng dụng lẫn trạng thái mạng. |
| Kiểm tra tệp giống nhau trong thư mục tôi chọn | Yêu cầu xem ứng viên trùng trong luồng chọn thư mục. V7 chỉ điều hướng tới luồng này. |
| ứng dụng nào đang ngốn RAM | “Ngốn RAM” hỏi về tiến trình. V7 nhận intent tiến trình. |
| Chuyển Milan về chủ đề sáng | Cụm thay giao diện app-owned. V7 tạo plan giao diện sáng, có xác nhận. |
| show device report | V7 nhận cách hỏi ngắn để đọc báo cáo thiết bị. |
| Hãy sử dụng tiếng Việt | V7 nhận thay đổi ngôn ngữ Milan có xác nhận. |

Tập đánh giá riêng có 23/40 ca từ chối hoặc hỏi lại. Độ chính xác chưa đạt 90%. Chín ca chưa khớp đều hỏi lại. Tập cùng nhóm soạn, chưa có đánh giá độc lập. Jaccard đạt 11/40 trên tập đó. Hybrid mô phỏng dùng Jaccard chỉ khi parser cần làm rõ và không đề xuất thêm ca nào. Parser chỉ đính kèm đích preset. Tham chiếu app mơ hồ như “mở máy tính” và metadata có URI, đường dẫn hoặc chuỗi câu lệnh không tạo kế hoạch mở app.

| Câu chưa khớp trong tập riêng | Ý định mong đợi và lý do hỏi lại |
| --- | --- |
| Cho tôi xem mức dùng RAM hiện tại | Đọc RAM. Cụm “mức dùng RAM hiện tại” nằm ngoài các mẫu chấp nhận. |
| Xem phòng trống của ổ đĩa | Đọc dung lượng. Cách nói “phòng trống” không khớp cụm dung lượng. |
| Mức pin hiện tại là bao nhiêu? | Đọc pin. Parser thiếu dạng câu hỏi có chủ ngữ “mức pin”. |
| Cho xem trạng thái Wi-Fi | Đọc mạng. “Trạng thái Wi-Fi” không khớp mẫu đọc mạng và không có động từ mở Settings. |
| Xin mở Chrome rồi đến cài đặt màn hình | Mở Chrome và đến Display. Vế “đến cài đặt màn hình” không tạo đích, nên cả kế hoạch cần làm rõ. |
| Show me possible duplicates | Xem ứng viên trùng. Cách hỏi “possible duplicates” thiếu mẫu tương ứng. |
| Check my compuuter health | Đọc sức khỏe thiết bị. Lỗi gõ ở danh từ ngoài danh sách sửa chính tả. |
| Go to storage settings, then open Bluetooth settings | Đến Storage và Bluetooth. Mẫu điều hướng “go to” và ngắt vế bằng dấu phẩy chưa được bao phủ trong câu này. |
| Could you start the calcualtor? | Mở Calculator. Tên sai chính tả không được ánh xạ sang đích mở ứng dụng. |

Benchmark tốc độ release chạy riêng trên 46 câu V5 cho parser xác định 46/46, p50 khoảng 2,1 µs và p95 2,5 µs. Jaccard đạt 13/46, có sáu đề xuất sai, p50 khoảng 5,3 µs và p95 5,7 µs. Phép đo chỉ tính parser trên host Windows thử.

Nhắc khi mở Milan lưu lựa chọn kiểm tra thiết bị hoặc tạo báo cáo. Mỗi phiên bắt đầu ở trạng thái cần xác nhận. Lượt chạy một lần có timeout UI, giới hạn một worker đọc cùng lúc và ghi trạng thái vào Hoạt động. Quy tắc RAM, pin và dung lượng trong màn Tự động vẫn có pause, resume, thu hồi và cooldown. Các lựa chọn đã lưu là bản nháp, không phải quyền chạy nền.

## Audit dependency

Đối chiếu 422 gói crates.io đã khóa bằng OSV QueryBatch. Kết quả duy nhất là `chrono 0.4.45`, `RUSTSEC-2026-0543`, cảnh báo ngừng bảo trì và chưa có bản sửa. `Cargo.lock` ghi qua `serde_with`, còn cây dependency thực tế với cấu hình hiện tại không bật `chrono`. `npm audit` báo 0. Máy chưa có `cargo audit`. [OSV QueryBatch](https://google.github.io/osv.dev/post-v1-querybatch/) · [RustSec chrono](https://rustsec.org/advisories/RUSTSEC-2026-0543.html)

## Runtime đã quan sát và kiểm thử

- Bản `milan.exe` đóng gói chạy với profile WebView riêng. Đi qua các nút Lưu trữ và native picker để chọn thư mục chứa sáu tệp tổng hợp. Bấm **Skip** trên hộp thoại quyền đọc trả `declined`, 0 byte và 0 nhóm. Bấm **Allow reading** trong lượt mới trả `completed`, 108 byte tính vào ngân sách và một nhóm đã xác minh gồm `a.bin`, `b.bin`. Kết quả loại một tệp bị thay identity, hai mục hard link và một tệp có cùng kích thước nhưng khác nội dung. Probe hủy qua IPC trong lúc hộp thoại đang chờ trả `cancelled` và 0 byte kể cả khi nút đồng ý được bấm sau đó. Lượt thử đầu gửi thông điệp lệnh tổng hợp vào dialog nên đã lấy kết quả mặc định. Lượt xác minh lại bấm đúng nút native. Probe UI phát hiện mức sử dụng bị làm tròn thành `0 MiB`. Bản cuối hiển thị `108 B / 32 MiB` và có bằng chứng `duplicate-verification.png`, `duplicate-ui-evidence.json` cùng JSON kết quả IPC.
- Lưu tùy chọn nhắc tạo báo cáo, đóng cửa sổ, mở EXE với cùng profile. Milan yêu cầu xác nhận lại. Sau khi bấm **Run once**, UI hiển thị coverage 100% trên host thử. **View report** mở báo cáo vừa tạo. Hoạt động ghi một mục **Startup check** hoàn tất. File `runtime-evidence.json` và ảnh `startup-report-verified.png` nằm cùng thư mục artifacts.
- Frontend lint, typecheck, build và 66 test trong 17 file. Rust `fmt --check`, `clippy --all-targets --all-features -- -D warnings` và `cargo test` có 80 library test đạt, 2 ignore theo thiết kế. Test benchmark thời gian chạy riêng. Test tiến trình con dùng trong crash fixture do test cha kích hoạt.
- Launcher PowerShell và tám test Windows confinement đạt. Ca junction chạy qua fixture riêng và đạt. Android Rust `check`, `clippy` ARM64, compile `MainActivity`, 11 SAF JVM test và build APK ARM64 tại ổ D đạt.

## Artifact cục bộ theo SHA

Thư mục `D:\MilanTools\artifacts\working-tree-6955837`. Windows version 0.2.0. EXE và MSI dùng x64. NSIS dùng bootstrapper x86 cho ứng dụng x64. Cả ba có Authenticode `NotSigned`. Android package `com.vuhohaitrieu.milan`, bản 0.2.0/2000, ABI `arm64-v8a`, target SDK 37. Hai APK đạt `zipalign -c -P 16 4`. Kiểm tra trực tiếp thư viện nằm trong APK ký thử cho thấy bốn LOAD segment đều căn `0x4000`. APK thử qua v2/v3 với chứng chỉ Android Debug SHA-256 `9615ac2a80c02136ba5249884c949986525819735df766ed495326f13adc51af`. [Android 16 KB](https://developer.android.com/guide/practices/page-sizes)

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.470.720 | `2DAECDDB8FC7A1CDE97666F9514A62147A40B159A6F7DAD05734B5FBF8897315` |
| `Milan_0.2.0_x64_en-US.msi` | 2.600.960 | `4ADBB7886B514B1531B67682BFAD7F17258AEC5486368AD55F725F9F055E12EB` |
| `Milan_0.2.0_x64-setup.exe` | 1.797.227 | `7F473F2B98E3D365A82E0E37CFABA1D1AED04DC0523CCA54CC9DCFCAEDC48490` |
| `milan-arm64-release-unsigned.apk` | 9.753.221 | `4D8941A922D48EFEF5F3D05F413F338D1D350484425F91E8A292410C72DD457E` |
| `milan-arm64-release-debug-signed.apk` | 9.817.488 | `51F92FB5329E8FC96B68256EAB9395A80811C7B1C243F8B755B23D4FB9EB4A0C` |

## Xác minh CI

[CI #157](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49139992205) ở source `24c309f` có job Windows đạt và Android thất bại lần đầu tại bước tải dependency Kotlin `2.4.21` qua Maven Central, HTTP 429, trong cả hai lượt build nội bộ. Chạy lại riêng job thất bại trên cùng SHA đã hoàn tất `success`.

[CI #158](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49141631272) chạy đúng SHA `6955837b36b72abf9165a54f07fbf4973de9b607`. Lượt đầu có Windows đạt và Android gặp lại HTTP 429 khi tải Kotlin. Lượt 2 chạy riêng job Android thất bại và kết thúc `success`, gồm bước build APK ARM64. Trạng thái cuối của cả hai job `checks` và `android-static` là `success`.
