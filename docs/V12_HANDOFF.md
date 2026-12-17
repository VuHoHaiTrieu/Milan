# Bàn giao V12 · Lưu trữ và Ứng dụng

## Application Center

Bản giao diện `d88411532381cc032579663239d33b485957acf9` ở D:/MilanTools/artifacts/working-tree-d884115. Mở `Start-MilanV12.ps1` trong thư mục gói để kiểm hash trước khi chạy EXE với hồ sơ D. Vào **Ứng dụng**, chọn sắp xếp theo dung lượng và mở một dòng để xem phiên bản cùng nguồn. Trong **Trợ lý**, thử **Tìm ứng dụng chiếm nhiều dung lượng nhất**. Số liệu khả dụng trên Windows là ước tính của bộ cài, số mục có thông tin hiển thị ở cả hai nơi. [CI #184](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50042820003) · [Bằng chứng theo SHA](PROJECT_STATUS.md)

Ảnh trước/sau và log kiểm nằm tại D:/MilanTools/artifacts/milan-v12-applications. Báo cáo và ảnh chứa metadata của host được giữ trên D. Hai câu rules VI/EN và Qwen 1.5B có JSON đối chiếu dưới `after`, UI cập nhật dùng `final`.

## Tìm tệp trong phạm vi

Nhánh feat/android-foundation. Mã sản phẩm c3760c76ffd8005c77e38c1a7e1df6b48fa2c3e9. [CI #182](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50025004525) · [Trạng thái và SHA-256](PROJECT_STATUS.md)

1. Mở bản Windows bằng Start-MilanV12.ps1 trong D:/MilanTools/artifacts/working-tree-c3760c7 để kiểm hash và dùng profile D đã có. Vào **Lưu trữ**, chọn thư mục rồi mở **Tìm trong toàn bộ thư mục đã chọn**. Có thể để trống một số trường, chọn loại tệp, khoảng kích thước/ngày và thứ tự.
2. Xem ảnh trước/sau, 120 phép đo bố cục mỗi bản và log runtime trong D:/MilanTools/artifacts/milan-v12-ui. Log Qwen và manifest gói nằm cùng EXE. Các fixture và ảnh có dữ liệu thiết bị được giữ cục bộ trên D.
3. Thử APK ký test trên thiết bị được chỉ định với một cây thư mục tổng hợp. Kiểm search vượt ngoài top, ngày sửa, metadata thiếu, hủy, thu hồi quyền và TalkBack. Dùng VM được duyệt cho cài mới, nâng cấp và gỡ Windows.
4. Lượt host V11 cho Notepad và âm lượng có preview riêng, cần chủ dự án bấm xác nhận trong Milan. Phạm vi theo ADR nghiệm thu đã duyệt.
5. Ưu tiên tiếp theo là đo dung lượng chiếm thật theo quyền, nhận dạng app theo nguồn và Permission Center. Cleanup production cần nghiệm thu P3/P4 và review độc lập.

[Backlog](MASTER_ROADMAP.md) · [Kiểm toán](FULL_SYSTEM_AUDIT.md) · [Bảo mật](../SECURITY.md)
