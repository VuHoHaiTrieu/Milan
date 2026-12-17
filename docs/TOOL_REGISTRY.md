# Hợp đồng tool của Milan

Danh mục hiện có dùng `ActionId` có schema ở Rust và `Tool::action()` để ánh xạ công cụ quan sát. Agent lọc tool theo nền tảng, ngữ cảnh theo hạng, nhóm quan sát và intent. Kế hoạch đi vào Rust để kiểm ID, tham số và quan sát. Hành động cần quyền dùng preview, scope và kiểm hậu điều kiện ở backend. Route Chat sinh văn bản qua parser SSE và không tải danh mục tool. [Ma trận action đã chạy](ACTION_CAPABILITY_MATRIX.md)

Mỗi adapter mở rộng cần khai báo input/output có kiểu, nền tảng, precondition, quyền, rủi ro, timeout, hủy, cách ghi receipt, trạng thái lỗi và việc có thể retry. Discovery trả các capability thật sự khả dụng trong scope. Tác vụ có hiệu lực chỉ được thử lại khi biết outcome trước và kiểm target lại. Nhận dạng đích, quyền và hậu điều kiện nằm ở backend. [Kiến trúc agent](UNIVERSAL_AGENT_ARCHITECTURE.md) · [Quyền](PERMISSION_MODEL.md)
