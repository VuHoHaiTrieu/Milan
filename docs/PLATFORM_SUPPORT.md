# Hỗ trợ nền tảng
Mọi mức dưới đây là mục tiêu/khả năng dự kiến, chưa xác minh bằng prototype.
| OS | Storage/cleanup | Metrics | Phạm vi |
|---|---|---|---|
| Windows | User-selected local files; trash nếu hỗ trợ | CPU/RAM/disk | MVP; ưu tiên Windows 11, xác định version tối thiểu ở P0 |
| Linux | Theo quyền user, trash theo desktop | Tùy distro | Sau Windows |
| macOS | Sandbox/TCC và quyền user | Tùy API | Sau Windows; cần môi trường macOS |
| Android | SAF/MediaStore và app-owned data | Hạn chế | Prototype riêng; không đọc cache app khác tùy ý |
| iOS | App sandbox và file picker | Rất hạn chế | Không cam kết cleaner toàn hệ thống |
Không root/jailbreak, không lạm dụng Accessibility/ADB, không bypass store policy. Mobile có thể dùng Tauri UI nhưng cần adapter native Kotlin/Swift hoặc app riêng nếu ADR chứng minh. Không hứa parity. Capability flags có reason; UI ẩn/vô hiệu hóa thao tác không hỗ trợ. Remote pairing cần threat model, authentication, revocation, encryption và consent từng thiết bị; không mở command server mặc định.

Application Center coverage: Windows supports bounded read-only uninstall
metadata enumeration from HKLM 32/64-bit and HKCU. Android uses PackageManager
under normal package-visibility restrictions and is explicitly partial; Milan
does not request `QUERY_ALL_PACKAGES`. Runtime device acceptance is still a
separate gate.

Process Explorer coverage: Windows supports bounded read-only process metadata
enumeration through sysinfo, with PID/start-time identity evidence, normalized
CPU and memory when reported. Windows does not expose a trustworthy total
process universe for coverage, so inaccessible count and percentage coverage
remain unavailable. Android system-wide process enumeration is Unsupported;
installed applications are not treated as running processes. Runtime device
acceptance is still a separate gate.

## Browser
GitHub Pages hỗ trợ đọc tài liệu trên thiết bị có browser; không đồng nghĩa hỗ trợ quét/dọn thiết bị. Installer và capability theo từng OS được công bố riêng.

## Trợ lý V4

Windows và Android chia sẻ parser VI/EN, registry và UI. Windows đã chạy luồng hỏi–đọc dữ liệu và quét fixture qua Tauri. Android dùng collector JNI và cơ chế SAF hiện có với gate runtime riêng. Đọc [ma trận hành động](ACTION_CAPABILITY_MATRIX.md) để xem mức hỗ trợ và yêu cầu xác nhận theo từng thao tác.

V5 dùng chung tầng xác nhận và trạng thái Milan trên hai nền tảng. Tự động hóa chỉ đọc metrics nền tảng đang cung cấp cho phiên. Settings và activation app ngoài Milan cần phê duyệt đích, adapter chính thức và kiểm thử runtime riêng theo nền tảng.
