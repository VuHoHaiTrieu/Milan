# Đề xuất ADR · Nghiệm thu Windows trên host

**Quyết định ngày 17/12/2026. Chủ dự án chọn tiếp tục với fixture và VM hiện hành.** Hai phạm vi dưới đây vẫn là phương án đề xuất cho lần nghiệm thu sau. Mỗi lượt cần adapter đã qua fixture tests, preview đúng đích và xác nhận trực tiếp trong Milan bằng tài khoản Windows chuẩn.

| Phạm vi có thể duyệt | Hiệu lực và điều kiện dừng |
| --- | --- |
| Một lần mở Notepad và nhập `Milan V11 acceptance` | Xác minh định danh Microsoft của ứng dụng, cửa sổ mới và tài liệu trống. Chỉ nhập chuỗi tổng hợp rồi đọc lại. Nếu Windows mở lại phiên hoặc tài liệu cũ, người dùng đổi foreground, hoặc control là trường bảo mật, dừng. Người dùng quyết định đóng tài liệu thử. |
| Một lần thử âm lượng đầu ra mặc định | Đọc và chốt định danh thiết bị cùng giá trị trước, ghi 20%, đọc lại và khôi phục giá trị trước nếu cùng đầu ra vẫn ở mức vừa xác minh. Nếu người dùng chỉnh âm lượng, đổi thiết bị, hoặc trạng thái hậu kiểm bất định, dừng và báo trạng thái. |

Mỗi phạm vi dùng preview bất biến, hạn và xác nhận ngoài chat. Người dùng có thể chỉ phê duyệt một mục. Bản xác nhận có hiệu lực cho lần nghiệm thu đã mô tả. Bộ cài, thao tác có thể mất dữ liệu và thử nghiệm ngoài hai mục tiếp tục qua VM hoặc gate riêng theo chính sách hiện hành. Production cleanup và restore tiếp tục có gate P3/P4. [Threat model](COMPUTER_USE_SECURITY.md) · [Core Audio](https://learn.microsoft.com/en-us/windows/win32/coreaudio/endpoint-volume-controls)
