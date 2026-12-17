# Hồ sơ nghiệm thu V12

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
