# Dung lượng môi trường phát triển

Ngày 22/12/2026, Windows AppX báo `SQLITE_IOERR_TRUNCATE` khi ổ C về 0 byte. Đã cách ly một tệp tải Gradle 9.9.2 dở dang đã 10 ngày, kiểm SHA-256 bản sao trên D và kiểm định danh cùng khóa tải trước khi bỏ bản nguồn. Công cụ ghi 33.226.752 byte cấp phát được thu hồi, quan sát 11.390.976 byte trống trên C ngay sau đó. AppX trả lại gói Cài đặt trạng thái `Ok` và cùng EXE chạy lại ca tạo thẻ quyền thành công. Biên nhận và bản có thể phục hồi ở `D:/MilanTools/handoff/storage-recovery-2026-12-22/gradle-partial-quarantine-78a4193062a24c59977e13bb904f7f05`.

Ngày 22/12/2026, ổ C lại về 0 byte trong lúc build. Đã chép nhóm cache `firebase-tools` `ba4f1959e38407b5` sang D và đối chiếu SHA-256 của đủ 19.581 tệp, rồi kiểm định danh trước khi bỏ bản nguồn. Đo 225.787.912 byte cấp phát được thu hồi và 272.179.200 byte trống trên C ngay sau lượt đó. Biên nhận và bản cách ly ở `D:/MilanTools/handoff/storage-recovery-2026-12-22/npx-quarantine-7305b181c8f946db8170fbb54a114e74`.

Ổ C báo 0 byte trong lượt đóng gói ngày 21/12/2026. Đã xác định một nhóm `firebase-tools` trong cache tạm `npm-cache/_npx` từ tháng 9, có manifest npm và không có tiến trình đang dùng. Tạo bản cách ly trên D, đọc và đối chiếu SHA-256 của 17.921 tệp, rồi kiểm lại định danh NTFS trước khi bỏ bản nguồn. Số byte cấp phát đã thu hồi là 172.511.216. Dung lượng trống quan sát tăng lên 169.701.376 byte. Hệ điều hành, repo và profile người dùng giữ ngoài phạm vi này.

Biên nhận và bảng hash ở `D:/MilanTools/handoff/storage-recovery-2026-12-21/npx-quarantine-f9623665e61d4bff8aed9f2f81cdcab7`. Có thể phục hồi bằng cách đối chiếu biên nhận rồi chép thư mục cache vào vị trí gốc nếu đích còn trống. Các lượt build tiếp tục dùng D.

Build, cache, profile nghiệm thu và báo cáo dùng `D:/MilanTools`. `Use-MilanDevEnvironment.ps1` kiểm cấu hình và dung lượng tối thiểu trước khi dùng bộ công cụ. Đo lại sau build Windows, Android hoặc khi có build dài.

```powershell
. .\scripts\Use-MilanDevEnvironment.ps1
.\scripts\Get-MilanStorageReport.ps1 -Roots 'C:\','D:\' -GroupDepth 1 -MinimumFreeGiB 5
.\scripts\Get-MilanStorageReport.ps1 -Roots 'D:\MilanTools\cargo-target\debug' -GroupDepth 3 -AllocationBudgetGiB 20 -MinimumFreeGiB 20
.\scripts\Get-MilanStorageReport.ps1 -Roots 'D:\MilanTools' -GroupDepth 2 -Largest 20
```

Ngưỡng trên phục vụ rà soát dung lượng. Báo cáo đọc metadata thư mục NTFS và đếm mỗi file ID một lần trong phạm vi đã quét. Một báo cáo có giới hạn, lỗi truy cập hoặc reparse point chỉ phản ánh phần đọc được. Bật danh sách tệp lớn cho thư mục build và công cụ đã biết. Lưu kết quả dưới dạng JSON trên D khi cần so sánh.

Khi đóng gói MSI/NSIS, dùng cấu hình Tauri sau để cache WiX và NSIS trong `CARGO_TARGET_DIR/.tauri`. Phép thử dùng `tauri bundle` trên EXE đã build, giữ nguyên SHA-256 của EXE và tránh build lại Rust. [Cấu hình cache của Tauri](https://v2.tauri.app/reference/config/#uselocaltoolsdir)

```powershell
. .\scripts\Use-MilanDevEnvironment.ps1
$config = Join-Path $env:TEMP 'milan-windows-bundle.json'
'{"bundle":{"useLocalToolsDir":true}}' | Set-Content -LiteralPath $config -Encoding ascii
npm.cmd run tauri bundle -- --config $config --bundles msi,nsis --ci --no-sign
```

Khi cần biên dịch trước khi đóng gói, chạy `tauri build` với cùng override. Tauri mặc định dùng thư mục cache theo nền tảng và có thể tạo lại cache trên C trong lần đóng gói tiếp theo.

| Nhóm | Cách giữ và rà soát |
| --- | --- |
| Build và cache | Dùng incremental build, giữ output debug hiện hành và dependency, rà soát khi vượt ngân sách. Cache có thể tải lại cần biết chi phí tải và cài trước khi dọn. |
| Gói nghiệm thu | Giữ bản mới nhất đã xác minh và ít nhất một bản rollback. Giữ manifest, SHA, kết quả và ảnh quan trọng khi một bản đóng gói dư thừa có thể được thay thế. Đối chiếu SHA-256 trên đúng các bản sao của artifact trước khi xác định bản giữ. |
| Profile và fixture | Mỗi suite có profile riêng. Fixture còn được bằng chứng hoặc lần chạy tiếp theo tham chiếu cần được giữ. Dọn phần công cụ sinh dư thừa sau khi suite kết thúc và tiến trình của suite đã dừng. |
| Log | Giữ log và ảnh của checkpoint cùng biên nhận, rà lại log lặp sau khi sao lưu bằng chứng cần thiết vào checkpoint. Phân biệt profile thật với profile fixture. |
| Mô hình | Giữ mô hình và runtime hiện hành theo path, size và SHA-256 trong `assistant/agent/runtime.rs`. Kiểm hash sau khi thay đổi vùng lưu trữ. |

Rà soát dọn dung lượng cần quyền chủ dự án, phạm vi cụ thể, danh sách đã kiểm tra và số đo dung lượng trước/sau. Vùng hệ thống, dữ liệu thật và đường dẫn chưa rõ nguồn gốc nằm ngoài các nhóm build trên. Báo cáo này chỉ đọc và nằm ngoài IPC của Milan.
