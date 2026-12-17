# Kiến trúc Universal Device Agent

Milan chạy trong Tauri local. Adapter nền tảng tạo quan sát typed. Qwen nhận menu đã thu hẹp và dữ liệu tối thiểu. Rust quyết định bộ thu, kiểm tham số, đích và quyền. Timer và native UIA dùng sổ phê duyệt task. Scratchpad dùng cửa sổ mới đã kiểm PID/HWND và hậu kiểm ở worker MTA. File Search nhận tiêu chí typed ở Storage và trả kết quả theo job của picker. [Computer Use](COMPUTER_USE_SECURITY.md) · [Lưu trữ](STORAGE_AND_CLEANUP_ARCHITECTURE.md)

Registry tiếp theo cần ID ổn định, DTO, nền tảng, mức rủi ro, scope, precondition, postcondition và chính sách deadline/hủy. Receipt tách requested, dispatched, observed, verified và các trạng thái dừng/lỗi bất định. Retry chỉ khi backend biết hiệu lực trước và thao tác an toàn khi lặp.

Các module hiện tại giữ kiểm quyền riêng. Thu về registry cần giữ tương thích IPC, điều kiện theo context và trạng thái hậu kiểm. Replan chỉ đọc trong ngân sách đã cấp. Đổi đích, mở thêm dữ liệu hoặc thay đổi hệ thống cần revalidate và consent theo policy. [Permission model](PERMISSION_MODEL.md)

V13 đưa lựa chọn Chat/Thiết bị lên IPC. Route Thiết bị giữ planner hiện có và route Chat dùng chung lifecycle model, Stop và giới hạn worker. Chat không đưa văn bản sinh ra vào luồng action. Bước phối hợp Research, Knowledge và công cụ cần scope theo task và receipt đã xác minh. [Tool Registry](TOOL_REGISTRY.md) · [Intelligence Core](V13_INTELLIGENCE_ARCHITECTURE.md)
