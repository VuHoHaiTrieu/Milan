# Milan V9.5 · Atlas Core

Baseline `c375fa9` và `fdd2563`. V9.5 dùng bộ SVG/tokens tham chiếu của chủ dự án ở `D:\MilanTools\design\milan-ui-kit` và các phác thảo Tổng quan, Trợ lý, icon. Logo gốc `src/assets/atlas-core.svg` giữ viewBox 512×512, đặt vào khung 34 px cùng hàng chữ Milan và căn theo lưới điều hướng. Bộ icon chức năng là SVG nội tuyến 24×24 dùng `currentColor`. Giao diện dùng font hệ thống, không có tải tài nguyên runtime.

## Bố cục và điều hướng

`src/atlas.css` là điểm chung cho màu, kiểu chữ, khoảng cách, viền, focus, chuyển tiếp, lớp hiển thị và các control HTML. `src/components/atlas.tsx` cung cấp Button, IconButton, Badge, MetricCard, EmptyState, Dialog/Drawer và phân trang. Các biểu đồ SVG dùng mẫu thật, trục thời gian, chú giải và điểm đứt ở mẫu thiếu. Shell desktop dùng sidebar 224/68 px và header 60 px. Header và sidebar nằm ngoài vùng cuộn chính; Trợ lý dùng vùng cuộn hội thoại riêng để composer cố định. Mobile có bốn mục chính và menu Thêm dạng drawer. Điều hướng lưu vị trí cuộn khi có thể, giảm chuyển động theo cấu hình hệ thống và tự cuộn hội thoại khi người dùng ở gần tin mới nhất.

| Trang | Trọng tâm |
| --- | --- |
| Tổng quan | Nhận diện gọn, cảnh báo theo ổ, CPU/RAM/pin/dung lượng, hoạt động tài nguyên, lối vào Trợ lý và chẩn đoán |
| Trợ lý | Hội thoại theo thời gian, nhập nhiều dòng, trạng thái model theo phiên, tiến độ thực thi, bằng chứng mở rộng, dừng và thẻ xác nhận riêng |
| Tài nguyên | Thẻ CPU/RAM/GPU/đĩa/mạng, biểu đồ CPU/RAM và mạng có thời điểm, bảng tiến trình tìm/sắp xếp và phân trang |
| Lưu trữ | Dung lượng từng ổ, chọn thư mục, tiến độ/hủy, kết quả một phần, bản đồ kích thước, bộ lọc gấp, trùng tệp và lịch sử phân tích |
| Ứng dụng | Bảng gọn, icon dự phòng, nhãn nguồn, bộ lọc và phân trang, dialog chi tiết |
| Pin | Mức sạc trực quan, nguồn điện, thời điểm, lịch sử theo trục thời gian và khả năng gấp gọn |
| Tối ưu hóa | Phát hiện từ thiết bị và lối vào phân tích lưu trữ, phạm vi và trạng thái, catalog ở phần nâng cao |
| Tự động hóa | Điều kiện, ngưỡng, hành động ghi sự kiện, kiểm tra một lần, cấp quyền trong phiên và mẫu gần nhất |
| Hoạt động | Dòng thời gian theo loại và trạng thái, dùng các sự kiện đã ghi trong phiên |
| Cài đặt | Giao diện, ngôn ngữ, bản cài AI, hiệu năng, thư mục dữ liệu thực, riêng tư và xác nhận xóa lịch sử |

Windows và Android chạy cùng phần trình bày. Kiểm tra WebView Windows ở viewport hẹp được ghi là kiểm tra responsive. Android runtime tiếp tục phụ thuộc thiết bị đã được chỉ định.

## Lịch sử phân tích

Luồng lưu đi từ trạng thái hoàn tất của job qua `save_storage_snapshot` tới tệp `storage-snapshots.json` app-owned. Khi launcher chọn D, thư mục thực là `D:\MilanTools\milan-data\storage`. Đường mở trực tiếp vẫn dùng hồ sơ Tauri hiện có. Rust bảo toàn schema 1/2 và không tự di chuyển lịch sử. Probe Windows trên fixture D tái hiện mã 32 với handle thư mục chỉ cho chia sẻ đọc, ngay cả khi chưa có tệp lịch sử. V9.5 tạo và flush tệp tạm dưới pin ban đầu. Đến lúc thay thế, Rust đối chiếu lại identity và chỉ cho phép chia sẻ ghi trên handle của thư mục lưu cuối, vẫn giữ chặn đổi tên/xóa thư mục và giữ pin tổ tiên. Thay thế qua handle giữ ổn định danh tính của tệp tạm. I/O lịch sử trong tiến trình được tuần tự hóa để tránh tự giữ tệp đích. UI giữ kết quả job, báo mã lỗi và cho thử lưu lại. Cùng một job lưu lại không sinh hai bản ghi. Hồ sơ `review-<32 chữ số hex thường>` trỏ tới một thư mục tạm đã tạo sẵn dưới D để kiểm bằng EXE, tách khỏi dữ liệu của chủ dự án.

## Bằng chứng

Ảnh trước và sau, JSON phép đo và chỉ mục hình ảnh được lưu dưới `D:\MilanTools\artifacts\milan-v9.5-ui`. Gate cuối dùng EXE đóng gói theo SHA, Windows CI và Android static. Nghiệm thu bằng thiết bị và VM có phạm vi riêng.
