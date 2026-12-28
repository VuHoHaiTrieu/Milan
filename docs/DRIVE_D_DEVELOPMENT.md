# Phát triển Milan trên ổ D

Máy Windows của dự án dùng checkout `D:\io\TroLyThietBi\Milan` và môi trường `D:\MilanTools`. Mở terminal phát triển bằng `. D:\MilanTools\scripts\Enter-MilanDev.ps1` hoặc dot-source `scripts\Use-MilanDevEnvironment.ps1`. Khởi động ứng dụng bằng `Start-Milan.ps1` hoặc lối tắt Milan trên D. Khi chạy build và test cục bộ, dùng `scripts\Invoke-MilanDevTask.ps1` để kiểm vị trí và ghi biên nhận dung lượng.

```powershell
.\scripts\Test-MilanDriveGuard.ps1
.\scripts\Invoke-MilanDevTask.ps1 -Task FrontendBuild
.\scripts\Invoke-MilanDevTask.ps1 -Task FrontendTest
.\scripts\Invoke-MilanDevTask.ps1 -Task RustTest
.\scripts\Invoke-MilanDevTask.ps1 -Task WindowsDebug
.\scripts\Invoke-MilanDevTask.ps1 -Task AndroidBuild
```

Loader đặt cache Rust, Cargo target, npm cache và prefix, cache biên dịch Node, Corepack, pnpm, Yarn, Python, pip, uv, Gradle, Maven, Android SDK/NDK/AVD, Hugging Face, Torch và Playwright trên D theo tiến trình. Python dùng môi trường ảo trên D khi cài bằng pip. Gradle dùng `GRADLE_USER_HOME` và thư mục `.gradle` trong checkout Android trên D. Lập trình viên chạy công cụ mới cần kiểm cơ chế đặt cache của công cụ, phiên bản thực tế và vị trí được công cụ báo trước khi tải gói. Git trên máy chủ dùng cấu hình và kho credential của người dùng cho thao tác xác thực. Clone, worktree và output của dự án nằm trên D. [Gradle directory layout](https://docs.gradle.org/current/userguide/directory_layout.html) · [uv environment variables](https://docs.astral.sh/uv/configuration/environment/) · [Playwright browsers](https://playwright.dev/docs/browsers)

Guard chặn đường dẫn ngoài D, junction, SDK override không xác minh được, cấu hình TEMP sai và công cụ Rust đi qua wrapper thừa kế mà chưa xác minh. Kiểm đường dẫn checkout, cache, artifact, profile và temp trước khi khởi tạo tác vụ. Tác vụ có kiểm mức dự trữ D ít nhất 5 GiB, hoặc 10 GiB khi đóng gói. Tác vụ cần Windows còn ít nhất 64 MiB, hoặc 128 MiB khi đóng gói. Biên nhận, stdout và stderr vào `D:\MilanTools\artifacts\drive-guard`. Các số đo C/D lấy trước, mỗi 5 giây khi chạy và sau khi kết thúc. Tụt C ít nhất 128 MiB hoặc vượt mức dự trữ tạo biên nhận áp lực và mã 73 sau khi child kết thúc. Dùng mã này để dừng chuỗi tác vụ, xác định nguồn ghi và đối chiếu kế tiếp. Guard giữ trạng thái build đang ghi dở an toàn.

Runner gọi trực tiếp CLI Tauri trong dependency đã cài. Cấu hình dự án dùng `bundle.useLocalToolsDir=true` để WiX và NSIS nằm tại `D:\MilanTools\cargo-target\.tauri`. Guard kiểm cấu hình này và từ chối override thừa kế hoặc cache target dạng junction. Build debug ghi các đối số vào biên nhận và báo lỗi nếu nhật ký cho thấy đã tạo bộ cài. [Vị trí cache bundler](https://v2.tauri.app/reference/config/#uselocaltoolsdir)

Guard xác minh cấu hình và đo hai volume. Xác định tiến trình nào ghi C cần thêm bằng chứng về đường dẫn, tuổi tệp hoặc công cụ theo dõi Windows phù hợp. Các trình cập nhật Windows và trình duyệt có thể ghi C ngoài tiến trình Milan. Các lệnh công cụ gọi trực tiếp ngoài launcher và CI GitHub-hosted có môi trường riêng. Giữ `USERPROFILE`, `APPDATA` và `LOCALAPPDATA` của người dùng. Fixture Tauri có hồ sơ và cache WebView riêng trên D. APK, EXE và kết quả nghiệm thu được giữ theo SHA. Chỉ loại bỏ hậu kiểm hoặc artifact đã xác minh tái tạo khi không còn cần cho nghiệm thu hay phục hồi.
