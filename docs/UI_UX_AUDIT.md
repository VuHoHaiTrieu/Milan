# Kiểm toán Atlas Core · V12

Đã quan sát baseline 6322adc và bản c3760c7 trong WebView2 với hồ sơ D cô lập. Mỗi bản có 40 ảnh của 10 view ở 1366 × 900 và 390 × 844 CSS px, cả light/dark. Bộ thử ghi geometry thêm ở 320, 360, 412, 768, 1024, 1280, 1440 và 1920 CSS px. Trên mỗi bản, 120 phép đo không thấy tràn ngang ở document và workspace. Nội dung thiết bị trong ảnh do collector thật trả. Các ảnh trên D nằm ngoài Git.

| Vấn đề | Mức | Nguyên nhân | Thay đổi |
|---|---|---|---|
| UI Lưu trữ tìm hụt tệp nhỏ | Cao | Bộ lọc lấy đầu vào từ mẫu tệp lớn, đã tái hiện bằng picker với tệp PDF ở thư mục con | Thêm form tìm trên scope đã chọn và bảng kết quả có phân trang. Mẫu top vẫn tách riêng. |
| Checkbox/select thiếu đồng bộ | Trung bình | Kiểu tính toán baseline là appearance auto, select không có mũi tên Atlas. Một số rule dùng background shorthand | Áp style Atlas dùng chung, bỏ override và giữ fallback forced colors. |
| Kích thước app dễ hiểu như đã đo | Trung bình | UI không diễn giải nguồn EstimatedSize | Hiển thị nhãn và ký hiệu ước tính theo bằng chứng backend. |
| Tìm thất bại làm mất đường dẫn đã chọn | Trung bình | UI xóa scope sau mọi lỗi bắt đầu job | Giữ scope với lỗi tiêu chí/job để chỉnh và thử lại, bỏ khi ID không còn hiệu lực. |
| Mật độ bảng app ở 390 px | Còn mở | Cột tên, version và kích thước chia chiều rộng nhỏ. Tên dài phải xuống nhiều dòng dù trang không tràn ngang | Cần thử layout danh sách app mobile riêng, vẫn giữ phiên bản ở phần chi tiết. |

Ảnh chi tiết và log trước/sau ở D:/MilanTools/artifacts/milan-v12-ui. Bản sau có thêm ảnh form và kết quả tìm ở desktop/mobile, gồm bản English trên mobile. Tab từ summary vào trường tên có focus ring. Chế độ forced colors khôi phục select native. Nhãn ngày đã bản địa hóa, cách hiển thị bên trong date picker vẫn theo WebView/OS. Chưa có nghiệm thu TalkBack/Narrator, bàn phím ảo Android hoặc tương phản của mọi trạng thái modal. [Atlas Core](UI_UX_DESIGN_SYSTEM.md) · [Hồ sơ runtime](RUNTIME_ACCEPTANCE.md)
