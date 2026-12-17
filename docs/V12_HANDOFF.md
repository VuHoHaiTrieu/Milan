# Bàn giao V12 · Tìm tệp trong phạm vi

Nhánh feat/android-foundation. Mã sản phẩm c3760c76ffd8005c77e38c1a7e1df6b48fa2c3e9. [CI #182](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50025004525) · [Trạng thái và SHA-256](PROJECT_STATUS.md)

1. Mở bản Windows bằng Start-MilanV12.ps1 trong D:/MilanTools/artifacts/working-tree-c3760c7 để kiểm hash và dùng profile D đã có. Vào **Lưu trữ**, chọn thư mục rồi mở **Tìm trong toàn bộ thư mục đã chọn**. Có thể để trống một số trường, chọn loại tệp, khoảng kích thước/ngày và thứ tự.
2. Xem ảnh trước/sau, 120 phép đo bố cục mỗi bản và log runtime trong D:/MilanTools/artifacts/milan-v12-ui. Log Qwen và manifest gói nằm cùng EXE. Các fixture và ảnh có dữ liệu thiết bị được giữ cục bộ trên D.
3. Thử APK ký test trên thiết bị được chỉ định với một cây thư mục tổng hợp. Kiểm search vượt ngoài top, ngày sửa, metadata thiếu, hủy, thu hồi quyền và TalkBack. Dùng VM được duyệt cho cài mới, nâng cấp và gỡ Windows.
4. Lượt host V11 cho Notepad và âm lượng có preview riêng, cần chủ dự án bấm xác nhận trong Milan. Phạm vi theo ADR nghiệm thu đã duyệt.
5. Ưu tiên tiếp theo là số liệu dung lượng chiếm thật/coverage, nhận dạng app theo nguồn, và Permission Center. Cần nghiệm thu P3/P4 và review độc lập trước khi cho cleanup chạy production.

[Backlog](MASTER_ROADMAP.md) · [Kiểm toán](FULL_SYSTEM_AUDIT.md) · [Bảo mật](../SECURITY.md)
