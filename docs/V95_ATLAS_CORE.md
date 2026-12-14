# Milan V9.5 · Atlas Core

Baseline `c375fa9` và `fdd2563`. V9.5 dùng bộ SVG/tokens tham chiếu của chủ dự án ở `D:\MilanTools\design\milan-ui-kit` và các phác thảo Tổng quan, Trợ lý, icon. Logo gốc `src/assets/atlas-core.svg` giữ viewBox 512×512, đặt vào khung 34 px cùng hàng chữ Milan và căn theo lưới điều hướng. Bộ icon chức năng là SVG nội tuyến 24×24 dùng `currentColor`. Giao diện dùng font hệ thống, không có tải tài nguyên runtime.

## Bố cục và điều hướng

`src/atlas.css` là điểm chung cho màu, kiểu chữ, khoảng cách, viền, focus, chuyển tiếp, lớp hiển thị và các control HTML. `src/components/atlas.tsx` cung cấp Button, IconButton, Badge, MetricCard, EmptyState, Dialog/Drawer và phân trang. Các biểu đồ SVG dùng mẫu thật, trục thời gian, chú giải và điểm đứt ở mẫu thiếu. Shell desktop dùng sidebar 224/68 px và header 60 px. Header và sidebar nằm ngoài vùng cuộn chính; Trợ lý dùng vùng cuộn hội thoại riêng để composer cố định. Mobile có bốn mục chính và menu Thêm dạng drawer. Điều hướng lưu vị trí cuộn khi có thể, giảm chuyển động theo cấu hình hệ thống và tự cuộn hội thoại khi người dùng ở gần tin mới nhất.

| Trang | Trọng tâm |
| --- | --- |
| Tổng quan | Nhận diện gọn, cảnh báo theo ổ, CPU/RAM/pin/dung lượng, hoạt động tài nguyên, lối vào Trợ lý và chẩn đoán |
| Trợ lý | Hội thoại theo thời gian, nhập nhiều dòng, trạng thái model theo phiên, tiến độ thực thi, bằng chứng mở rộng, dừng và thẻ xác nhận riêng |
| Tài nguyên | Thẻ CPU/RAM/GPU/đĩa/mạng, biểu đồ CPU/RAM và mạng có thời điểm, bảng tiến trình tìm/sắp xếp và phân trang |
| Lưu trữ | Dung lượng từng ổ, chọn thư mục, tiến độ/hủy, kết quả một phần, bản đồ kích thước, bộ lọc gấp, trùng tệp và lịch sử phân tích |
| Ứng dụng | Bảng gọn, icon dự phòng, nhãn nguồn, bộ lọc và phân trang, dialog chi tiết |
| Pin | Mức sạc trực quan, nguồn điện, thời điểm, lịch sử theo trục thời gian và khả năng gấp gọn |
| Tối ưu hóa | Phát hiện từ thiết bị và lối vào phân tích lưu trữ, phạm vi và trạng thái, catalog ở phần nâng cao |
| Tự động hóa | Điều kiện, ngưỡng, hành động ghi sự kiện, kiểm tra một lần, cấp quyền trong phiên và mẫu gần nhất |
| Hoạt động | Dòng thời gian theo loại và trạng thái, dùng các sự kiện đã ghi trong phiên |
| Cài đặt | Giao diện, ngôn ngữ, bản cài AI, hiệu năng, thư mục dữ liệu thực, riêng tư và xác nhận xóa lịch sử |

Windows và Android chạy cùng phần trình bày. Kiểm tra WebView Windows ở viewport hẹp được ghi là kiểm tra responsive. Android runtime tiếp tục phụ thuộc thiết bị đã được chỉ định.

## Lịch sử phân tích

Luồng lưu đi từ trạng thái hoàn tất của job qua `save_storage_snapshot` tới tệp `storage-snapshots.json` app-owned. Khi launcher chọn D, thư mục thực là `D:\MilanTools\milan-data\storage`. Đường mở trực tiếp vẫn dùng hồ sơ Tauri hiện có. Rust bảo toàn schema 1/2 và không tự di chuyển lịch sử. Probe Windows trên fixture D tái hiện mã 32 với handle thư mục chỉ cho chia sẻ đọc, ngay cả khi chưa có tệp lịch sử. V9.5 tạo và flush tệp tạm dưới pin ban đầu. Đến lúc thay thế, Rust đối chiếu lại identity và chỉ cho phép chia sẻ ghi trên handle của thư mục lưu cuối, vẫn giữ chặn đổi tên/xóa thư mục và giữ pin tổ tiên. Thay thế qua handle giữ ổn định danh tính của tệp tạm. I/O lịch sử trong tiến trình được tuần tự hóa để tránh tự giữ tệp đích. UI giữ kết quả job, báo mã lỗi và cho thử lưu lại. Cùng một job lưu lại không sinh hai bản ghi. Hồ sơ `review-<32 chữ số hex thường>` trỏ tới một thư mục tạm đã tạo sẵn dưới D để kiểm bằng EXE, tách khỏi dữ liệu của chủ dự án.

## Bằng chứng

Windows EXE baseline `c375fa9` và EXE V9.5 `050328311a818d3af9b348cbbfe6f2899ec1031a` chạy cùng WebView2 trên Windows host. Chỉ mục `D:\MilanTools\artifacts\milan-v9.5-ui\index.html` chứa 16 ảnh trước và 33 ảnh sau. `before\runtime.json` và `after\runtime.json` lưu phép đo. Ảnh Lưu trữ có dữ liệu tổng hợp gắn nhãn fixture. Các màn máy và Trợ lý dùng bộ thu và Qwen thật.

- Tổng quan qua kiểm tra tràn ngang ở 1024×768, 1280×720, 1440×900, 1920×1080, 768 px, 360 px, 390 px và 412 px. Toàn bộ 10 trang qua kiểm tra ở 390 px. Kiểm chữ 200% trên Trợ lý ở 390 px không ghi nhận tràn ngang trong phép thử. Nút Thêm cao 54 CSS px và đã mở bằng sự kiện touch trong WebView Windows.
- Dark, Light, System, VI/EN và reduced motion đã chạy trong Tauri. Tám cặp token chữ, viền và focus được đo từ CSS thực. Cặp chữ thấp nhất là 6,59:1 ở Light và 8,92:1 ở Dark. Viền control đo 3,51:1 và 3,91:1. Dialog chi tiết nhận focus, xuất hiện trong cây accessibility với tên và vai trò dialog, đóng bằng Escape và trả focus. Đã kiểm Tab tới công tắc model và nút về tin mới nhất. Phép thử không thay cho nghiệm thu screen reader và touchpad vật lý. [Ngưỡng tương phản văn bản](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) · [Ngưỡng tương phản control](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html)
- Trên EXE exact SHA, người thử chọn hai tệp tổng hợp ở D qua hộp thoại native và lưu được bản phân tích đầu tiên. Giữ một handle đọc thật làm lần thay thế tiếp theo trả mã Windows 5. UI giữ kết quả hai tệp, bản ghi cũ nguyên byte, và thử lưu thành công sau khi bỏ khóa. Tệp JSON có hai bản ghi schema 2. Lượt đầu bỏ qua quyền đọc nội dung. Sau lượt cấp quyền riêng, hai tên trùng xuất hiện trong nhóm đã xác minh. `20-storage-fixture-write-error.png` ghi trạng thái lỗi thực.
- Qwen thật chọn đọc mức pin 100%. Giao diện hiện trạng thái làm việc, kết quả và bằng chứng. Xác nhận đổi giao diện được bỏ qua, yêu cầu shell bị chặn và nút dừng model đã được gọi. Phép thử riêng `after\ai-lifecycle.json` đo hủy yêu cầu 9 ms, thu hồi khi rảnh 39,8 giây, xác thực loopback, nạp lại sau hủy và thu hồi tiến trình khi đóng Milan. `after\ai-context.json` xác nhận câu hỏi tiếp nối đối chiếu đúng PID và thời điểm bắt đầu. Một lần chạy thử quy tắc ghi sự kiện thật vào Hoạt động. Tập chất lượng mô hình V9 tiếp tục là giới hạn cho chế độ mặc định.

| Phép đo | EXE V9 | EXE V9.5 |
| --- | ---: | ---: |
| Từ lúc launch tới thấy WebView | 915 ms | 484 ms |
| Từ lúc launch tới nhận diện Tổng quan | 2.647 ms | 1.349 ms |
| Working set tiến trình Milan | 37,1 MiB | 40,7 MiB |
| Tổng working set WebView lúc lấy mẫu đầu | 389,7 MiB | 368,3 MiB |
| CPU Milan tăng trong khoảng 2,2 giây chờ | 0 CPU-s | 0 CPU-s |
| CPU WebView tăng trong khoảng lấy mẫu | 0,078 CPU-s | 0,109 CPU-s |
| Thời gian quan sát dịch chuyển bằng wheel | 71 ms | 98 ms |
| Số dòng Ứng dụng render | 373 | 16 |
| Số dòng Tiến trình render | 200 | 15 |
| JavaScript build | 337.576 byte | 356.439 byte |
| CSS build | 28.988 byte | 35.836 byte |

Đây là số đo từng lượt với CDP và profile mới. Lượt trước có build đang chạy trên host. Số đo khởi động và cuộn ghi lại điều kiện thử, chưa đủ kết luận bản mới nhanh hơn. Số dòng trong DOM giảm nhờ phân trang. Nghiệm thu Android bằng thiết bị thật và nghiệm thu MSI/NSIS trong VM vẫn có phạm vi riêng.

## Bản dựng và kiểm tra

Source `050328311a818d3af9b348cbbfe6f2899ec1031a`. Lint, typecheck, 69 frontend test, production build, npm audit (0 lỗ hổng), Rust fmt/check/clippy và 94 test thư viện đạt. Windows confinement đạt tám ca và junction chạy riêng. Launcher đạt sáu ca, SAF JVM đạt 11 ca. Android ARM64 check, clippy và build đạt. Windows và Android static đều đạt trên cùng SHA ở lần chạy đầu. [CI #167](https://github.com/VuHoHaiTrieu/Milan/actions/runs/49217231760)

Artifacts ở `D:\MilanTools\artifacts\working-tree-0503283`. Windows x64 EXE/MSI và NSIS đóng gói ứng dụng x64 đều chưa ký. APK ARM64 có bản chưa ký và bản test-signed v2/v3. APK căn chỉnh 16 KiB, không đóng gói GGUF hay llama.cpp.

| Tệp | Byte | SHA-256 |
| --- | ---: | --- |
| `milan.exe` | 5.676.544 | `4399C5311F9644D424A912EDD7470A2921B2B4F3957202C8426A941FB16F895C` |
| `Milan_0.2.0_x64_en-US.msi` | 2.699.264 | `0D03FBEDEEEBE24C62801B4501246BAF97598A31876CB75D86CBE8C5CBBB174E` |
| `Milan_0.2.0_x64-setup.exe` | 1.871.039 | `4F6E2B95FCC78FBFB480B787A98CAA6E5FFBAF60425ACC346950DA5CB0DBEA4D` |
| `milan-arm64-release-unsigned.apk` | 9.865.021 | `48C67ED8480907B9FB86312E83891AA54FAD331FD9D5A459722255BAA7C14F39` |
| `milan-arm64-release-debug-signed.apk` | 9.928.080 | `74EC37AA50B12632D77E476679C122D23EE2B71D4E76CA9C0691A53D95976A23` |

Mở EXE thử qua launcher để dùng thư mục dữ liệu D.

```powershell
.\Start-Milan.ps1 -PackagedExe 'D:\MilanTools\artifacts\working-tree-0503283\milan.exe'
```
