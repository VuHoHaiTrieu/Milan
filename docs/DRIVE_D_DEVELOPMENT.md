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

Guard kiểm đường dẫn checkout, cache, log npm, artifact, profile và temp trước khi khởi tạo tác vụ. Thư mục D qua junction, SDK override, TEMP sai và wrapper Rust hoặc tùy chọn Node/WebView thừa kế chưa xác minh đều bị từ chối. Dưới 2 GiB trống trên C, dùng host để kiểm kê hoặc chỉnh mã nguồn trên D. Từ 2 GiB, runner cho phép `FrontendLint`. Build, kiểm thử, đóng gói, browser fixture, dev runtime và Lab cần ít nhất 5 GiB trên C. D cần ít nhất 5 GiB, hoặc 10 GiB cho WindowsPackage và AndroidBuild. Mục tiêu vận hành là 15–20 GiB trên C.

Runner kiểm lại cấu hình và dung lượng trước khi gửi lệnh cho worker. Worker kiểm môi trường kế thừa rồi mới mở công cụ. Windows Job Object giữ các tiến trình do worker khởi chạy. Runner lấy mẫu dung lượng mỗi 500 ms và kiểm lại scope cấu hình mỗi 5 giây khi job còn tiến trình. Khi mẫu chạm dưới ngưỡng, runner đóng job riêng, ghi mẫu làm dừng tác vụ và trả mã 73. Build bị hủy có thể để lại output dở trên D. Chỉ dùng artifact đã xác minh bằng manifest. Khi C giảm ít nhất 128 MiB nhưng vẫn đủ dự trữ, runner ghi sự kiện và trả mã 73 sau khi tác vụ kết thúc để người vận hành kiểm tra trước lượt kế tiếp. Mẫu, stdout, stderr và biên nhận từ chối preflight được lưu trong `D:\MilanTools\artifacts\drive-guard`. [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)

Runner gọi trực tiếp CLI Tauri trong dependency đã cài. Cấu hình dự án dùng `bundle.useLocalToolsDir=true` để WiX và NSIS nằm tại `D:\MilanTools\cargo-target\.tauri`. Guard kiểm cấu hình này và từ chối override thừa kế hoặc cache target dạng junction. Build debug ghi các đối số vào biên nhận và báo lỗi nếu nhật ký cho thấy đã tạo bộ cài. [Vị trí cache bundler](https://v2.tauri.app/reference/config/#uselocaltoolsdir)

Guard xác minh cấu hình và đo hai volume. Xác định tiến trình nào ghi C cần thêm bằng chứng về đường dẫn, tuổi tệp hoặc công cụ theo dõi Windows phù hợp. Các trình cập nhật Windows và trình duyệt có thể ghi C ngoài tiến trình Milan. Các lệnh công cụ gọi trực tiếp ngoài launcher và CI GitHub-hosted có môi trường riêng. Giữ `USERPROFILE`, `APPDATA` và `LOCALAPPDATA` của người dùng. Fixture Tauri có hồ sơ và cache WebView riêng trên D. APK, EXE và kết quả nghiệm thu được giữ theo SHA. Chỉ loại bỏ hậu kiểm hoặc artifact đã xác minh tái tạo khi không còn cần cho nghiệm thu hay phục hồi.
