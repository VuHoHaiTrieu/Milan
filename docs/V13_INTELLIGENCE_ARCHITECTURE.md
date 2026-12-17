# Milan V13 · Intelligence Core

Baseline `d884115`, CI #184. V13 giữ modular monolith Tauri/Rust/React và reuse bộ quản lý llama.cpp từ V9–V12. IPC nhận `interactionMode` có kiểu. Route Thiết bị là mặc định tương thích với client cũ. Route Trò chuyện dùng chung worker, mã yêu cầu, deadline và Stop, rồi gọi riêng bộ sinh văn bản. Route này chỉ nhận văn bản và ngôn ngữ, không nhận app handle, tool menu, đường dẫn, nội dung thiết bị hay grant.

| Route hiện có | Nguồn | Kết quả |
|---|---|---|
| Thiết bị | Quy tắc VI/EN hoặc planner Qwen có schema | Bằng chứng đọc, yêu cầu chọn scope hoặc preview để người dùng xác nhận ngoài chat |
| Trò chuyện | Qwen cục bộ theo lựa chọn trong ô gửi | Văn bản tăng dần, kết quả đầy đủ hoặc phần đã nhận khi dừng hay chạm giới hạn |

Ngữ cảnh Chat tách khỏi hạng ứng dụng, quan sát tiến trình và các receipt của route Thiết bị. Một câu chat xin mở ứng dụng không được chuyển sang planner để tạo hiệu lực. Mỗi lời gọi tiếp tục qua policy của route đã chọn. Các bước có execution và verification tiếp tục theo giới hạn V11. [Kiến trúc hội thoại](CONVERSATION_ARCHITECTURE.md) · [Universal Agent](UNIVERSAL_AGENT_ARCHITECTURE.md) · [Ma trận quyền](PERMISSION_MODEL.md)

Các mode phối hợp nhiều nguồn cần định tuyến có kiểm chứng. Phần Web/Research phụ thuộc hợp đồng consent mạng và nguồn dẫn, còn Knowledge phụ thuộc grant đọc nội dung riêng. Cấu hình model bên ngoài, lịch sử bền vững, workflow đi qua nhiều phiên và công cụ có side effect yêu cầu thiết kế quyền riêng. [Thứ tự và điều kiện nghiệm thu](V13_DEVELOPMENT_LEDGER.md)
