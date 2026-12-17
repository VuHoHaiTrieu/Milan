# Thiết kế Voice V13

Thử push-to-talk có chỉ báo đang thu và nút hủy. Audio sống trong bộ nhớ đến khi bước nhận dạng hoặc người dùng dừng. Bản chép cho sửa trước khi gửi. Speech-to-text và text-to-speech chọn engine sau khi đối chiếu offline, tiếng Việt, license, RAM và hỗ trợ thiết bị. Đo độ trễ, tỷ lệ sai và việc trả quyền microphone khi chuyển nền. TTS cần có Stop độc lập.

Giọng nói chỉ tạo nội dung cho route người dùng chọn. Hành động thiết bị tiếp tục cần policy, preview và xác nhận có đích. Trong checkpoint Chat chưa có quyền microphone, engine STT/TTS hay background recording. [Phạm vi Android](ANDROID_AGENT_CAPABILITIES.md) · [Permission model](PERMISSION_MODEL.md)
