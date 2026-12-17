# Milan V12 · Kiểm toán từ V11 Advanced

Baseline 9424e0e, mã sản phẩm 6322adc. Mức dưới đây dựa trên source, hồ sơ runtime và CI của baseline. [Project status](PROJECT_STATUS.md) · [CI baseline](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49993030500)

| Năng lực | Mức ở baseline | Bằng chứng và khoảng trống |
|---|---|---|
| Shell Atlas và IPC | Đã chạy Windows | React gọi IPC Tauri cục bộ. Không thấy route telemetry trong các entry point đã kiểm. Chưa đo lưu lượng toàn ứng dụng trên từng nền tảng. |
| Form, điều hướng và accessibility | Một phần, lỗi style | atlas.css để checkbox/select theo hình thức browser. Rule nền ở App.css có thể ghi đè mũi tên select dùng chung. Cần kiểm runtime desktop/mobile và hai theme. |
| Diagnostics, resource, pin, process | Một phần theo nền tảng | Collector thật và metric thiếu có trạng thái riêng. Windows có runtime. Android Process Explorer hệ thống không được hỗ trợ. |
| Chọn và phân tích thư mục | Windows đã chạy, Android static | Windows ghim root, pin tổ tiên và đọc metadata. SAF dùng grant đọc từ picker và quota. Android runtime còn mở. |
| Tìm tệp theo điều kiện | Khiếm khuyết sản phẩm | UI chỉ lọc mẫu thường gồm 20 tệp lớn nhất. Tệp nhỏ có thể vắng mặt dù walker đã đọc metadata. |
| Phân tích dung lượng | Một phần | Windows có top tệp/thư mục, nhóm extension và ngày sửa. Thống kê logic có thể đếm nhiều hard link. Allocated và reclaimable thiếu chứng cứ. Bảng tổng theo thư mục phụ thuộc quota số mục, cần đo chi phí trước khi thêm index. |
| Duplicate | Windows runtime giới hạn, Android một phần | Có nhóm theo kích thước, consent đọc riêng và so byte trên Windows fixture. Thiếu xác minh nội dung SAF và nghiệm thu dữ liệu thật. |
| Cleanup và restore | Policy-locked, fixture-only | Catalog mặc định deny. Có preview bất biến và kiểm replay. Fixture Windows có journal trước rename và recovery. Còn thiếu nghiệm thu disk-full, ACL và review độc lập. |
| Quản lý file | Thiếu đường sản phẩm | Kết quả metadata không cấp quyền file action. Open/reveal, copy/move/rename và trash cần target identity, registry và gate riêng. |
| Application Center | Một phần, lỗi diễn giải | Windows lấy EstimatedSize trong registry nhưng UI chỉ ghi kích thước. Android inventory có giới hạn visibility và thiếu số đo per-app. Chưa liên kết PID với app đáng tin cậy. |
| App activation và resolver | Một phần, gated | Adapter enum và preview cho một số đích mẫu. Resolver tổng quát xác thực publisher/image, activation đã nghiệm thu và uninstall còn thiếu. |
| Qwen, context và planner | Windows runtime giới hạn | Hai model CPU, guard RAM, localhost có xác thực, tự thoát idle. Planner đọc và UIA có schema riêng. 4B V11 chọn Stop sau bước đọc lại text. |
| Approval và Permission Center | Hạ tầng một phần | Approval app-owned, task book và marker pilot có TTL/replay/Stop. Chưa có trung tâm grant theo thời hạn, revoke chung hoặc journal durable cho hiệu ứng sản phẩm. |
| Computer Use | Fixture verified, pilot host chưa nghiệm thu | Win32 PID/HWND, UIA worker MTA và hậu kiểm scratchpad đã chạy. Notepad và âm lượng có thẻ xác nhận. Menu, focus, selection và scroll tổng quát còn thiếu. |
| Visual Intelligence | Thiếu runtime | Có đánh giá picker/capture/OCR. Consent lifecycle, grounding, DPI và fixture runtime chưa có. |
| Automation và Activity | Theo phiên | Timer, điều kiện tài nguyên và tín hiệu theo phiên. Thiếu scheduler durable, notification, resume và audit kiểm tra toàn vẹn. |
| Packaging | Windows EXE đã chạy, APK ARM64 static | Artifact có SHA. Chưa có vòng đời MSI/NSIS trong VM hoặc nghiệm thu Android thật. |

PROJECT_REQUIREMENTS và SYSTEM_ARCHITECTURE chứa các đề xuất ban đầu. ADR mobile-first và ma trận hiện hành mô tả các lựa chọn đã áp dụng. Không xóa adapter native chưa nối dispatch khi còn dùng để thử và xem trước. Các gate và thứ tự ở [Master roadmap](MASTER_ROADMAP.md).
