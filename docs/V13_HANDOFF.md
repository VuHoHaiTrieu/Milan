# Bàn giao V13 · Chat cục bộ và nghiệm thu Windows

Nhánh `feat/android-foundation`. Mã sản phẩm `58c3dad7f6d4c60a84a05b3fe8c9dcf3c6585542`. Gói ở D:/MilanTools/artifacts/working-tree-58c3dad. [CI #187](https://github.com/VuHoHaiTrieu/Milan/actions/runs/50057997987) · [Trạng thái dự án](PROJECT_STATUS.md)

Mở `Start-MilanV13.ps1` để kiểm hash và chạy EXE với profile D đã cấu hình. Vào **Trợ lý**, chọn **Trò chuyện** ở ô gửi, thử một câu hỏi kiến thức hoặc soạn thảo. Nút dừng chặn phần còn lại của lượt. Chọn **Thiết bị** cho các yêu cầu đọc dữ liệu máy hoặc chuẩn bị thao tác. Bảng **Chế độ Trợ lý** cho xem model, RAM/commit hiện có và ngưỡng khởi động. [Provider](AI_PROVIDER_ARCHITECTURE.md)

| Bằng chứng | Nơi lưu trên D |
|---|---|
| Chat native và mode boundary | `artifacts/milan-v13-chat/delivery/v13-chat-runtime.json` |
| Soạn email bằng 4B | `artifacts/milan-v13-chat/balanced-writing/v13-chat-runtime.json` |
| Scratchpad hai model với phép đọc Win32 độc lập | `artifacts/milan-v13-chat/computer-use/v13-model-control.json` |
| Hồi quy 10 view và picker/search | `artifacts/milan-v13-ui-final/v12-ui-runtime.json` cùng ảnh contact sheets |
| Hash gói, CI và SHA log nghiệm thu | `artifacts/working-tree-58c3dad/verified-artifacts.json` |

Các lượt Computer Use ở đây sử dụng scratchpad của Milan với văn bản tổng hợp. Nghiệm thu Notepad/Core Audio trên host cần xác nhận trực tiếp như ADR V11. Android ARM64 cần thiết bị đã duyệt, Windows installer cần VM để chạy vòng đời, và production cleanup/restore cần review độc lập. [Ledger V13](V13_DEVELOPMENT_LEDGER.md) · [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md)
