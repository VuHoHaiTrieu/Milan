# Lưu trữ và dọn dẹp

Picker native cấp ID scope cho một thư mục. Backend giữ đường dẫn và identity Windows hoặc URI SAF. Tìm kiếm nhận tiêu chí typed, dùng cùng vòng duyệt metadata, progress, cancel và quota. Tìm tên theo chuỗi trong tên tệp. Loại tệp dựa vào phần mở rộng. Khoảng dung lượng dùng kích thước logic. Ngày dùng lần sửa theo metadata, lấy cả hai đầu mút theo múi giờ máy.

Windows giữ root và pin tổ tiên khi duyệt. Android kiểm grant đọc trước khi lấy mục con. Cả hai đếm các tệp khớp trên phần đã duyệt và giữ tối đa 100 kết quả theo thứ tự chọn. Mục thiếu giá trị cần thiết có bộ đếm riêng. Hủy hoặc lỗi traversal công bố trạng thái một phần. Mẫu tệp lớn giữ riêng. Search report ở job trong phiên. Snapshot trên đĩa chỉ có số liệu tổng hợp. [Android SAF](https://developer.android.com/training/data-storage/shared/documents-files) · [Metadata lần sửa](https://developer.android.com/reference/android/provider/DocumentsContract.Document#COLUMN_LAST_MODIFIED)

Hủy Android được kiểm tra giữa mục và thao tác provider. Lời gọi provider đang chờ có thể trì hoãn trạng thái terminal. Độ bao phủ phụ thuộc grant, provider và các quota traversal. Thử với provider chậm hoặc báo thiếu metadata thuộc nghiệm thu Android thật.

Nhóm trùng dùng kích thước để chọn ứng viên. Đọc byte cần consent riêng và đối chiếu identity. Kích thước logic không xác định byte thu hồi khi có hard link, nén hoặc sparse file.

File mutation cần target/destination đã pin, plan bất biến, no-overwrite, xác nhận và journal durable trước thao tác. Worker cần hậu kiểm nguồn, đích hoặc quarantine. Giữ nguồn khi bản sao chưa được xác minh. VM cần test disk-full, ACL, xung đột, reparse, crash trước/sau journal, revoke và rollback. Giữ gate production P3/P4. [Security](../SECURITY.md)
