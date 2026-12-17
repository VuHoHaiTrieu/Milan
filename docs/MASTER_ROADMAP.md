# Milan V12+ · Roadmap theo bằng chứng

Định hướng AI First từ V14 và các mốc V15–V20 nằm ở [Roadmap tám trụ cột](MILAN_AI_MASTER_ROADMAP.md). Bảng dưới tiếp tục theo dõi các gate thiết bị và checkpoint lịch sử.

V13 bắt đầu với diagnostic RAM/commit, vòng đời model và hội thoại local. Thứ tự Web/Research, agent, Computer Use, Knowledge, Android, automation và release readiness nằm trong [Ledger V13](V13_DEVELOPMENT_LEDGER.md). Các gate mutation, cleanup và thiết bị thật theo pha tiếp tục áp dụng.

| Thứ tự | Checkpoint | Nghiệm thu và phụ thuộc |
|---|---|---|
| 1 | Tìm tệp trong scope, sửa form chung và nhãn dung lượng app | Windows native picker tìm được tệp ngoài top. Android SAF JVM và APK. Form VI/EN có kiểm ảnh theo theme và viewport. |
| 1a | Application Center và câu hỏi về dung lượng cài đặt | Thêm coverage, bố cục bảng hẹp và xếp hạng VI/EN theo số liệu bộ cài. Đo dung lượng thật còn phụ thuộc quyền và nguồn dữ liệu. |
| 2 | Storage Insights và resolver danh tính | Đo thời gian/bộ nhớ theo kích thước scope. Chốt logical/allocated, coverage thiếu và hard link. Resolver phân biệt trùng tên, source và identity chưa đạt. |
| 3 | Registry và Permission Center | Capability metadata dùng chung, scope backend, receipt dispatch/observe/verify. Kiểm hết hạn, revoke giữa task và replay. |
| 4 | File management và cleanup readiness | Chọn rule có provenance. Kiểm xung đột, disk-full, journal dở dang, crash, restore không overwrite và hủy ở VM. Cần review độc lập và chấp nhận trước khi mở production. |
| 5 | AI reliability và Computer Use | So model trên cùng corpus, ràng buộc intent/đích/tham số và có read-back. Mỗi capability mới có phạm vi nghiệm thu riêng. |
| 6 | Visual Use và automation durable | Capture có consent, dữ liệu trong RAM, OCR VI/EN, đo DPI/độ trễ. Scheduler tách trigger và effect, revalidate grant mỗi lần chạy. |
| 7 | Android runtime và release readiness | Thiết bị cho SAF, audio, app inventory và UI. VM Windows cho MSI/NSIS. Đo idle, startup, tải lớn, pin và review độc lập. |

Checkpoint chốt source SHA, test, runtime quan sát được, artifact, hash và gate. Dùng ổ D cho toolchain, fixture, model và bằng chứng. Việc nghiệm thu host cần chủ dự án trực tiếp xác nhận từng hiệu ứng trong Milan. [Kiểm toán hệ thống](FULL_SYSTEM_AUDIT.md) · [Phase gates](DEVELOPMENT_PLAN.md)
