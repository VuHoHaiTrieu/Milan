# Khả năng thực thi của Milan Assistant V4

Ngày kiểm tra 2026-12-13. Thứ tự tier trong tài liệu V4 độc lập với Phase chính thức trong `DEVELOPMENT_PLAN.md`.

| Action ID | Tier | Windows | Android | Quyền và xác nhận | Bằng chứng hoặc gate |
| --- | --- | --- | --- | --- | --- |
| `system.health.read`, `system.cpu.read`, `system.memory.read` | 0 | Bộ thu snapshot local | Bộ thu snapshot và metric theo capability | Chỉ đọc, gửi yêu cầu trong Milan | Windows Tauri trả CPU/RAM theo bước. Android cần nghiệm thu thiết bị. |
| `system.battery.read`, `system.storage.read` | 0 | Pin nếu hệ thống báo, tổng dung lượng quan sát được | Pin qua bridge, chỉ dung lượng nền tảng quan sát được | Chỉ đọc, không cấp quyền truy cập thư mục | Windows Tauri trả RAM/pin/dung lượng. Pin có thể thiếu nhiệt độ. Tổng dung lượng cần dữ liệu đầy đủ. |
| `system.network.read` | 0 | Đếm giao diện từ API cục bộ | Giới hạn theo bộ thu nền tảng | Chỉ đọc, không dò máy chủ | Adapter hiện có. Kiểm thử runtime riêng cho yêu cầu mạng còn mở. |
| `system.processes.read` | 0 | Tối đa ba tiến trình dùng nhiều RAM trong tập quan sát | Không hỗ trợ liệt kê toàn hệ thống | Chỉ đọc, không có process control | Windows Tauri trả bước có dữ liệu một phần. Android được chặn trước bộ thu. |
| `system.applications.read` | 0 | Metadata uninstall registry, chỉ đọc | PackageManager theo app visibility | Chỉ metadata trong quyền OS | Bộ thu theo nền tảng. Android cần đối chiếu partial coverage trên thiết bị. |
| `diagnostic.report.read`, `automation.evaluate` | 0 | Tạo tóm tắt và đánh giá tín hiệu theo yêu cầu | Adapter báo cáo hiện có với coverage theo nền tảng | Chỉ đọc. Mở báo cáo trong Milan bằng nút riêng. | Windows Tauri trả kết quả thật. Xuất báo cáo và chỉnh cấu hình quy tắc còn mở. |
| `storage.scan`, `storage.large_files`, `storage.duplicate_candidates` | 0 | Trợ lý mở Lưu trữ. Người dùng chọn thư mục và bấm quét. | Cùng luồng, bắt buộc SAF read grant | Scope backend hoặc SAF read grant. Nút hủy của công việc quét. | Fixture Windows có 2 ứng viên cùng kích thước và nội dung khác. Android SAF tương tác còn mở. |
| `cleanup.preview` | 0 | Trợ lý dẫn đến luồng quét và Tối ưu hóa | Cùng luồng UI theo capability quét | Backend đọc lại job và resolve ID ứng viên. Catalog hiện tắt toàn bộ. | Tauri Windows xác nhận không có ứng viên được phép. Preview có ứng viên thực cần quy tắc provenance được duyệt. |
| Điều hướng nội bộ bằng nút kết quả | 1 | Hoạt động | Dùng chung UI | Người dùng bấm đến màn hình cố định | Tauri Windows đã xác minh luồng Trợ lý → Lưu trữ. |
| `applications.launch`, mở cài đặt OS | 1 | API nền tảng có thể hỗ trợ, adapter Milan chưa triển khai | Tùy Intent/package visibility, adapter Milan chưa triển khai | Danh sách đích được duyệt, định danh OS và xác minh mở ứng dụng. Rà soát quyền và threat model P6. | Trợ lý trả bị chặn cho yêu cầu mở app. Cần chứng minh định danh và kiểm thử native hai nền tảng. |
| `cleanup.execute`, `recovery.restore` | 2 | Khóa. Có mô phỏng Rust thuần. | Khóa. SAF chưa được nghiệm thu. | Phase 3 được chấp thuận, review độc lập, VM, xác nhận riêng gắn kế hoạch và mục tiêu | Gate còn mở gồm provenance, journal bền vững, khôi phục crash, TOCTOU, link, no-overwrite và kiểm tra lại quyền. |
| Đóng app, quản lý app, cập nhật cài đặt thiết bị, power control | 2 | Chưa triển khai | Chưa triển khai | Threat model và approval riêng, scope hẹp và xác minh mục tiêu | Không có adapter thực thi trong Trợ lý. |
| `automation.schedule` | 2 | Chưa triển khai | Chưa triển khai | Phase 7, phê duyệt quy tắc có thể thu hồi, xác thực lifecycle và mức pin | Trợ lý trả bị chặn. Đánh giá một lần có sẵn qua `automation.evaluate`. |
| `shell.execute`, leo quyền, bypass bảo mật, xóa không thể phục hồi | 3 | Từ chối | Từ chối | Không đăng ký executable action | IPC chỉ nhận query và ngôn ngữ. Test từ chối yêu cầu shell và params do client chèn. |

Ảnh desktop và viewport di động lấy từ cùng WebView Windows. Các ảnh này hỗ trợ kiểm tra layout. Nghiệm thu Android cần thiết bị ARM64 hoặc emulator được chủ dự án cấp phép.
