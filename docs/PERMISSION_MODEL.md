# Quyền, phạm vi và thu hồi

| Đối tượng | Nguồn quyền hiện tại | Hết hạn và thu hồi |
|---|---|---|
| Quan sát thiết bị | Collector local theo nền tảng | Phạm vi chỉ đọc. |
| Metadata tệp | Picker Windows hoặc SAF read grant | ID scope có hạn 10 phút để bắt đầu job. Android đối chiếu URI khi duyệt. Job có cancel. |
| Nội dung nhóm trùng | Consent riêng của nhóm ứng viên Windows | Hết sau lượt xác minh. Cancel và đối chiếu identity trước đọc. |
| Thay đổi trong Milan, timer và pilot host | Preview bất biến, task ID và xác nhận ở UI | TTL 120 giây, mã dùng một lần. Clear context thu hồi preview. Stop ngăn bước tiếp theo. Pilot giữ một marker theo profile. |
| Cleanup/restore | Quyền trong fixture và gate P3/P4 | Production cần test đối kháng, review độc lập và chấp nhận. |

Permission Center kế tiếp cần hiện grant do backend sở hữu, capability, đích, dữ liệu, thời hạn, bước đang chạy và revoke. Phân tầng theo quan sát, thao tác có thể dừng/đảo, thay đổi đáng kể, hiệu ứng nhạy cảm và hành động cấm. Thao tác nhạy cảm dùng preview riêng. Workflow nền kiểm grant còn hiệu lực trước mỗi lần chạy. [AI action policy](AI_ACTION_POLICY.md) · [ADR pilot](V11_HOST_ACCEPTANCE_ADR.md)

Trò chuyện V13 chỉ mở khi người dùng chọn mode và gửi văn bản. Route này không tạo grant, không quan sát thiết bị và không tạo preview. Model cục bộ dùng runtime offline do Milan quản lý. Khi chuyển qua Thiết bị, yêu cầu đi qua kiểm quyền của action typed. Web và đọc nội dung tài liệu cần consent theo phạm vi riêng trước khi cấp adapter. [Intelligence Core](V13_INTELLIGENCE_ARCHITECTURE.md)
