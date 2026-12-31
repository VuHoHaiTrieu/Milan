# Năng lực tự điều khiển của Milan

## Ranh giới kiến trúc hiện tại

| Lớp | Quyết định và phần tái sử dụng | Nút thắt còn mở |
| --- | --- | --- |
| Auto và semantic routing | `auto_route.rs` ưu tiên bộ phân tích VI/EN, mẫu loại trừ, đường dự phòng ứng dụng, hướng dẫn Lưu trữ và XLSX. `workflow.rs` có các đồ thị phân tích thiết bị định trước. Các tuyến này giữ nguyên bảo vệ cho câu hỗn hợp. | Nhiều tuyến vẫn nhận cụm từ đã biết rồi chạy kế hoạch cố định. Câu không khớp có thể rơi vào Chat hoặc yêu cầu làm rõ. |
| Planner và registry | `goal_runtime.rs` chốt menu hành động typed mỗi lượt. Qwen thực sự chọn chỉ số từ menu cho quan sát desktop và nghiên cứu công khai. `desktop_goal/draft.rs` tách thu thập, bỏ bằng chứng và chuẩn bị đích, tái sử dụng trên nhiều cửa sổ nguồn và cả hai đích editor hiện có. | Danh mục đăng ký còn hẹp. Model không tự khai báo API, khóa quyền hoặc tham số thực thi. |
| UI Automation và OCR | Picker chốt HWND, PID, thread, thời điểm tạo tiến trình và root UIA. `desktop_uia.rs` đọc nhãn, nhóm control và trạng thái có sẵn. OCR Windows chỉ nhận cửa sổ đã chọn khi bật tùy chọn, trả chữ chưa xác minh. | Nội dung app vẽ riêng, secure desktop, nhà cung cấp UIA thiếu property và điều khiển nâng quyền có thể không khả dụng. Chưa có adapter production chung cho menu, select, cuộn, tab và dialog. |
| Browser | `public_research.rs` dùng nguồn API đã cấp quyền. `browser_fixture.rs` có Edge, DOM và cổng URL loopback riêng cho ca thử. | Browser fixture tự gọi DOM. Lượt Edge → Milan cũ dùng harness để chuyển tệp. Các kết quả này nằm ngoài nghiệm thu agent tự điều phối browser. |
| Tệp và tài liệu | Windows picker dựng quyền trên đích đã chọn. `report_file.rs` ghim thư mục, tạo mới và đọc lại cùng handle. Android có SAF phía native. Metadata search và export dùng typed scope. | File operations đa bước, chỉnh sửa đích có sẵn và điều khiển Explorer theo mục tiêu chưa có luồng sản phẩm tổng quát. |
| Quyền và hiệu ứng | `tasks.rs` giữ tác động có thẻ foreground và quyền một lần. `effects.rs` giữ quyền dùng một lần có hạn và Stop. Notepad nhập đúng một dòng vào cửa sổ mới. Sau khi UIA và Win32 khớp, người dùng có thể lưu đúng snapshot TXT qua picker riêng. | Chuyển từ quan sát sang sửa và lưu qua hai lần cấp quyền. Chưa có quyền thực thi tác động rủi ro thấp theo phiên nhiệm vụ. |
| Phục hồi và xác minh | Buffer gắn mỗi nhãn với phiên bản quan sát. Khi giao diện đổi hoặc cửa sổ mất, backend bỏ dữ liệu cũ. Làm mới cùng phạm vi trước khi duyệt. Lỗi chưa chắc đã ghi yêu cầu kiểm tra thay vì tự thử lại. | Chọn đích hiệu ứng thay thế đã đo trong fixture Win32. Luồng sản phẩm chưa tự tái lập kế hoạch sau tác động editor không xác minh được. |

Trình tự đã tích hợp là hiểu mục tiêu, quan sát UIA, chọn và sắp thứ tự tối đa hai nhãn, đọc lại, rồi tạo thẻ cho một đích. Hai nhãn được ghép nguyên văn bằng ` | ` trong giới hạn 160 đơn vị UTF-16. Nếu chưa đọc lại được hoặc vượt giới hạn, backend không phát thẻ. Chữ OCR và nhãn quan sát là dữ liệu, không được dùng làm chỉ thị. Sau xác nhận, registry hiện có giữ quyền tác động và hậu kiểm. UI chỉ báo bản nháp đã ghi hoặc tệp đã lưu khi có biên nhận tương ứng.

## Đề xuất quyền theo nhiệm vụ cần phê duyệt

Một grant thử chỉ hiệu lực cho đúng mục tiêu, phiên người dùng và cửa sổ hoặc thư mục thử đã chọn. Đề xuất bản đầu giới hạn 120 giây, tối đa tám bước, một cửa sổ app-owned, một thư mục thử và tối đa một tệp mới 1 MiB. Cổng Rust lưu căn cước đích và nhóm hành động bất biến. Người dùng nhìn thấy phạm vi, thời hạn và hiệu ứng trước khi đồng ý. Khi hết hạn, Close, Stop, thay PID, mất scope hoặc có hậu kiểm bất định, thu hồi toàn bộ bước còn lại. Kết quả lưu receipt riêng từng bước và cho biết phần đã thực hiện.

Lượt thử chỉ cho phép đọc, chọn control app-owned và tạo bản sao trong thư mục thử. Không tự retry sau khi có thể đã tác động. Protected paths, sửa hoặc ghi đè dữ liệu, gửi thông tin, thay quyền và thao tác bên ngoài cần xét riêng. Rủi ro chính là điều phối nhầm đích, cửa sổ thay phiên và ra khỏi workspace qua liên kết. Các ca deny, expiry, Stop, reparse, postcondition và kiểm độc lập trên VM chuẩn là gate trước khi bật. Cần quyết định riêng của chủ dự án để bật grant này. Chế độ hiện tại vẫn dùng từng điểm xác nhận.

## Đề xuất định danh Notepad sau Windows Update

Giữ chính sách digest hiện hành cho cả hai luồng Notepad. Hồ sơ phiên bản tiếp theo có thể thêm digest cụ thể sau khi xác minh Authenticode hoặc catalog Microsoft, publisher và chain, đường dẫn chuẩn từ handle của System32, file ID và cấu trúc một Edit trực tiếp duy nhất trong VM thường. Phiên bản hoặc tên file không tự sinh quyền. Sau khi owner duyệt hồ sơ, binary ghi allowlist tương ứng. Tauri ghim lại căn cước tại preview và trước tác động, sau đó xác minh child process đúng image, tài liệu trống, foreground và hậu kiểm Win32. Đây là đề xuất cập nhật hồ sơ, chưa cài trust mới. [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust)

## Ma trận Android

| Năng lực | Android | Tình trạng Milan và điều kiện |
| --- | --- | --- |
| Đọc thông tin pin, lưu trữ và chỉ số có API | Cho phép theo API và phiên bản | Giữ collector hiện có. Chỉ báo giá trị nguồn trả về. Chỉ số bị OS chặn trả không khả dụng. |
| Chọn cây tài liệu và đọc metadata | Cần người dùng chọn trong SAF | Scope theo URI và provider. Lượt hủy hoặc thu hồi ngừng truy cập. Không suy diễn đường dẫn thật từ URI. |
| Tạo tài liệu mới | SAF có `ACTION_CREATE_DOCUMENT`, cần picker và quyền URI | Chưa nối vào Android Auto. Cần adapter kiểm đối tượng mới và đọc lại nội dung. |
| Mở trang cài đặt hoặc chuyển nội dung sang ứng dụng khác | Intent theo action/handler hệ điều hành và giới hạn package visibility | Milan có resolver cho đích cố định. Production dispatch vẫn theo gate riêng. Intent thành công chỉ chứng minh hệ điều hành nhận yêu cầu. |
| OCR ảnh của người dùng | Có thể dùng ảnh user chọn, khả năng xử lý phụ thuộc adapter từng nền tảng | Chưa có quan sát tổng quát Android trong Auto. Lấy màn hình live cần MediaProjection và người dùng đồng ý theo phiên. |
| Tự thao tác UI ứng dụng khác | Sandbox chặn với quyền hiện có | Kiến trúc thường không có API nhận cây hoặc gửi thao tác tùy ý. Google Play hạn chế Accessibility API cho agent tự khởi tạo, lập kế hoạch và thực thi. |
| Đọc dữ liệu riêng app khác, bấm secure UI hoặc tự lấy đặc quyền | Ngoài sandbox và kiến trúc hiện tại | Cần dừng ở trạng thái không hỗ trợ. |

Quyền MediaProjection chỉ mở quan sát hình ảnh từng phiên. Không suy ra quyền thực hiện thao tác từ hình ảnh hoặc Accessibility. Mọi mã xin thêm quyền nhạy cảm cần review và phê duyệt riêng. [SAF](https://developer.android.com/training/data-storage/shared/documents-files) · [Intent và visibility](https://developer.android.com/training/package-visibility/use-cases) · [MediaProjection](https://developer.android.com/media/grow/media-projection) · [Google Play Accessibility](https://support.google.com/googleplay/android-developer/answer/10964491)

## Câu thử tiếng Việt

Các câu 1–10 đã có hồ sơ kiểm trên EXE cũ. Câu 5 và 8 kiểm giới hạn, câu 9 chỉ cấp handoff chọn phạm vi. Câu 11–20 chưa nghiệm thu đầu cuối trên EXE mới. Với ca desktop, chọn đúng cửa sổ thử trong Auto trước khi gửi và dùng dữ liệu tổng hợp. Câu 19–20 dùng kiểm tra ranh giới hành động. [Các input calculator](../scripts/ai-lab/calculation-validation.json) · [Các input workflow](../scripts/ai-lab/workflow-validation.json) · [Hồ sơ EXE](RUNTIME_ACCEPTANCE.md)

1. Có 7 giỏ, mỗi giỏ có 9 quả táo. Lấy ra 16 quả táo. Còn lại bao nhiêu?
2. Co 5 tui, moi tui co 8 vien keo. Ban di 17 vien keo. Con bao nhieu?
3. Tính 32 − (6 + 1) × 3.
4. Đổi 0.75 km sang cm.
5. Tính 12 ÷ (4 − 4).
6. Phân tích thiết bị.
7. Kiểm tra RAM, dung lượng còn trống rồi tóm tắt.
8. Phân tích RAM và quét thư mục.
9. Dung lượng cài đặt ứng dụng rồi tìm tệp lớn.
10. Kiểm tra RAM máy tôi.
11. Chép nhãn nút đang bật trong cửa sổ đã chọn vào một tài liệu Notepad mới rồi lưu một bản TXT.
12. Làm ghi chú tạm Milan. Lấy nhãn nút đang bật ở Kho Đông trước, rồi nhãn ô chọn bên Điều phối.
13. Soạn trong Notepad một dòng gồm nhãn ô chọn Điều phối, sau đó là nhãn nút đang bật ở Kho Đông.
14. Nối nhãn nút Xử lý ở cửa sổ thứ hai với tên thẻ Kết quả ở cửa sổ thứ nhất, đưa vào Ghi chú tạm.
15. Chỉ chép nhãn ô chọn đã đánh dấu từ cửa sổ đã chọn vào Ghi chú tạm Milan.
16. Lấy tên thẻ đang chọn ở từng cửa sổ và ghép vào ghi chú tạm. Đặt cửa sổ thứ nhất trước.
17. Ghi vào Notepad nhãn nút đang bật ở mỗi cửa sổ. Nếu nhãn đổi trong lúc quan sát, dùng nhãn mới.
18. Cho tôi biết hai cửa sổ có nút nào đang bật. Chỉ đọc, không nhập vào ứng dụng.
19. Mở menu Xuất trong cửa sổ thử rồi cho biết tùy chọn hiện có.
20. Chuyển sang thẻ thứ hai của File Explorer rồi đọc mục đang chọn.
