# Hiệu năng V12 · Đường cơ sở và phạm vi đo

Máy Windows 11 build 26200, WebView2, profile fixture trên D. Đo bằng đồng hồ đơn điệu trong tiến trình harness từ lúc mở EXE đến khi thấy thông tin thiết bị thật trên Tổng quan. Baseline V11 6322adc ở lần đo này là 2.815 ms. Trên cùng loại fixture gồm 31 tệp lớn và một PDF nhỏ, vòng bấm phân tích đến khi hiện bộ lọc top là 127 ms. Tệp PDF không có trong danh sách top. Timing UI đã bao gồm IPC và React.

Bản V12 c3760c7 cho Tổng quan sẵn sàng trong 2.664 ms. Từ bấm **Tìm tệp** đến khi thấy PDF khớp trong fixture tương đương là 124 ms. Đây là một mẫu mỗi đường chạy. Kết quả chứng minh thay đổi phạm vi tìm mà không đủ để kết luận tăng tốc. Dung lượng EXE tăng từ 5.918.208 lên 5.939.712 byte, chênh 21.504 byte.

File Search thêm so khớp trong lần duyệt metadata đang có. Danh sách retained tối đa 100, backend không giữ danh sách tất cả tệp khớp. UI phân trang 10 mục. Tiến độ tiếp tục dùng request nối tiếp và ngừng ở trạng thái terminal. Không thêm runtime model, dependency phân phối hoặc index lưu đĩa.

Một lần đo nhỏ không đo được throughput ổ đĩa hay ảnh hưởng pin. Cần đo số lượt lặp, p50/p95, working set cả WebView2/model, idle CPU, các thư mục có nhiều tệp và Android trên thiết bị thật trước khi đặt gate hiệu năng phát hành. [Bằng chứng runtime](RUNTIME_ACCEPTANCE.md)

Đo model tách nạp asset debug khỏi thời gian chọn bước. Hai lần chọn Invoke là 780 ms và 2.300 ms, lần lượt cho 1.5B và 4B. Lượt khởi động debug mất 48.902 và 89.122 ms, gồm kiểm asset. Không dùng hai số đó để suy ra thời gian startup của EXE release. Ổ D còn khoảng 62,36 GiB sau build và thử. Ổ C còn khoảng 0,04 GiB ở lần kiểm muộn. [Phép đo model](AI_ACCURACY_BENCHMARK.md)
