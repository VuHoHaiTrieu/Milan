# Chính sách trợ lý
AI chỉ đề xuất intent; backend policy là thẩm quyền. V1 rule-based VI/EN, offline; Ollama tùy chọn sau benchmark, kiểm tra license model. Codex không phải runtime API.
| Action ID đề xuất | Risk | Quyền |
|---|---|---|
| system.snapshot | read | scope đã cấp |
| storage.scan | read | thư mục được chọn |
| storage.large_files | read | scope đã cấp |
| cleanup.preview | read | rule allowlist |
| cleanup.execute | mutation | xác nhận riêng plan |
| recovery.restore | mutation | xác nhận đích, không overwrite |
| process.stop | high | ngoài MVP, review riêng |
| shell.execute | forbidden | không đăng ký |
Schema action_id + typed params, reject unknown fields/actions, giới hạn kích thước và số bước. Không tự suy ra quyền từ lời chat. File names/content/model output là dữ liệu không tin cậy. Hỏi lại khi mơ hồ; không tự retry mutation hoặc tự mở rộng scope. Hiển thị target, risk, bytes estimate, exclusions, restore limits; confirmation UI độc lập chat. Audit kết quả thực tế. Không gửi nội dung tệp tới model mặc định. Không remote AI mặc định.


## Website boundary
Không expose Action Registry, IPC hoặc local AI endpoint ra GitHub Pages. Website không có chức năng thực thi lệnh thiết bị.
