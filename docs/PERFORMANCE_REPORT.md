# Hiệu năng V12 · Đường cơ sở và phạm vi đo

Chi phí xác minh GGUF ở dev build, thời gian tới delta đầu và quan sát RAM/commit của hai Qwen trên `8820c1c` được ghi ở [Tournament V14](MODEL_TOURNAMENT.md). Độ trễ đó bao gồm cold start và IPC, số delta không quy đổi thành token/giây.

Máy Windows 11 build 26200, WebView2, profile fixture trên D. Đo bằng đồng hồ đơn điệu trong tiến trình harness từ lúc mở EXE đến khi thấy thông tin thiết bị thật trên Tổng quan. Baseline V11 6322adc ở lần đo này là 2.815 ms. Trên cùng loại fixture gồm 31 tệp lớn và một PDF nhỏ, vòng bấm phân tích đến khi hiện bộ lọc top là 127 ms. Tệp PDF không có trong danh sách top. Timing UI đã bao gồm IPC và React.

Bản V12 c3760c7 cho Tổng quan sẵn sàng trong 2.664 ms. Từ bấm **Tìm tệp** đến khi thấy PDF khớp trong fixture tương đương là 124 ms. Đây là một mẫu mỗi đường chạy. Kết quả chứng minh thay đổi phạm vi tìm mà không đủ để kết luận tăng tốc. Dung lượng EXE tăng từ 5.918.208 lên 5.939.712 byte, chênh 21.504 byte.

File Search thêm so khớp trong lần duyệt metadata đang có. Danh sách retained tối đa 100, backend không giữ danh sách tất cả tệp khớp. UI phân trang 10 mục. Tiến độ tiếp tục dùng request nối tiếp và ngừng ở trạng thái terminal. Không thêm runtime model, dependency phân phối hoặc index lưu đĩa.

Một lần đo nhỏ không đo được throughput ổ đĩa hay ảnh hưởng pin. Cần đo số lượt lặp, p50/p95, working set cả WebView2/model, idle CPU, các thư mục có nhiều tệp và Android trên thiết bị thật trước khi đặt gate hiệu năng phát hành. [Bằng chứng runtime](RUNTIME_ACCEPTANCE.md)

Đo model tách nạp asset debug khỏi thời gian chọn bước. Hai lần chọn Invoke là 780 ms và 2.300 ms, lần lượt cho 1.5B và 4B. Lượt khởi động debug mất 48.902 và 89.122 ms, gồm kiểm asset. Không dùng hai số đó để suy ra thời gian startup của EXE release. Ổ D còn khoảng 62,36 GiB sau build và thử. Ổ C còn khoảng 0,04 GiB ở lần kiểm muộn. [Phép đo model](AI_ACCURACY_BENCHMARK.md)

## V13 · Admission và Chat streaming

Probe Windows từ EXE baseline `d884115` lấy mẫu trong lúc môi trường đang build. Overview lên sau 1.987 ms. Host báo 2.324 MiB RAM khả dụng và 3.578 MiB commit còn lại. Cả hai model trả `lowMemory`, phù hợp với ngưỡng RAM 2.700/3.400 MiB. Các số là một mẫu môi trường, không dùng để suy ra tốc độ model hoặc kết quả trên máy khác. JSON ở D:/MilanTools/artifacts/milan-v13-chat/baseline/v13-chat-runtime.json. [Provider và resource guard](AI_PROVIDER_ARCHITECTURE.md)

EXE `58c3dad` trong profile test có Overview sau 1.775 ms và mẫu host 4.598 MiB RAM khả dụng, 5.069 MiB commit còn lại. Cả hai model qua kiểm đầu vào. Hỏi đáp VI với 1.5B đến delta đầu sau 3.526 ms và hoàn tất sau 4.579 ms. Ca VI khác với 4B đến delta đầu sau 9.713 ms và hoàn tất sau 12.169 ms. Mỗi phép đo gồm khởi động theo trạng thái model lúc thử, và hai câu hỏi khác nhau. Số delta là số gói văn bản nhận được. Cần đo thêm token, p50/p95, peak memory và idle CPU trên nhiều cấu hình. [Kết quả Chat](AI_ACCURACY_BENCHMARK.md)
