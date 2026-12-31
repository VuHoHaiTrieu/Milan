# Năng lực tự điều khiển của Milan

## Lập kế hoạch theo ràng buộc quan sát · 31/12/2026

Auto có thể ràng buộc một mục tiêu VI hoặc EN với hai cửa sổ đã chọn, một đích nháp và thuộc tính điều khiển có kiểu. Registry cấp menu theo cửa sổ, vai trò, trạng thái và phiên bản quan sát. Bộ lập kế hoạch chọn bước thu thập và kiểm lại UIA trước khi tạo thẻ. Nếu nguồn đổi, bản nháp lấy lại bằng chứng hoặc yêu cầu làm rõ trong ngân sách. Nhãn nguồn chỉ là dữ liệu. Chỉ đề xuất đích nháp được nêu nếu đã xác minh. Khi không xác định được hai nguồn trong phạm vi, Auto yêu cầu làm rõ. Các lớp mục tiêu khác có thể dùng planner cục bộ theo phạm vi đọc hiện có.

Mã sản phẩm áp dụng cơ chế này cho bản nháp Ghi chú tạm hoặc Notepad đã định danh. Thẻ duyệt trực tiếp và picker lưu tệp vẫn quản lý từng hiệu ứng. Việc suy luận về tệp, menu, dialog và ứng dụng tùy ý cần adapter và hậu kiểm bổ sung. [Kết quả đo](AUTONOMOUS_AGENT_BENCHMARK.md) · [Phạm vi tác động](AI_ACTION_POLICY.md)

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

## Pilot quyền theo nhiệm vụ đã được duyệt có điều kiện

Bản thử Windows ghim một tiến trình con và cửa sổ do fixture sở hữu cùng một thư mục thử. Quyền hết hạn sau 120 giây và giới hạn tám bước, một tệp mới tối đa 1 MiB. Bước sửa thử kiểm UIA và Win32. Bước tạo tệp kiểm định danh thư mục, dùng tạo mới và xác minh byte từ handle đã ghi. Kết quả bất định tiêu hao lượt còn lại. Khi quan sát Stop, việc đặt lại cờ dừng không khôi phục quyền.

Chỉ biên dịch pilot khi kiểm thử Windows. Trước khi bật cần chứng minh UI đồng ý và thu hồi trên Tauri, an toàn khi đích và thư mục thay phiên, hiệu lực Stop khi đang thao tác và biên nhận độc lập trên desktop thường. Chủ dự án đã phê duyệt phạm vi thử với các điều kiện này. [Security](../SECURITY.md) · [Điểm nghiệm thu](RUNTIME_ACCEPTANCE.md)

## Định danh Notepad sau Windows Update

Bản Windows build `26200` trả Authenticode catalog `Valid`, publisher Microsoft Windows và SHA-256 trùng hồ sơ hiện hành. Đường dẫn chuẩn và file ID xác minh từ handle. Chuỗi chứng thư khi kiểm độc lập theo ngày hiện tại báo `NotTimeValid` ở signer và PCA. Host dừng ở DriveGuard trước khi mở ứng dụng. Dấu vân tay khác trên Windows Server 2022 còn chờ bằng chứng hành vi trên desktop tài khoản thường và chuỗi tin cậy theo hồ sơ. Chính sách trust vẫn dùng digest hiện có. Mỗi ứng viên phải có đường dẫn chuẩn xác minh từ handle, file ID, SHA-256, Microsoft publisher và chain, cùng cửa sổ có một Edit trực tiếp được hậu kiểm bằng Win32. [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/desktop/api/wintrust/nf-wintrust-winverifytrust)

## Model cục bộ có thể khảo sát tiếp

| Phương án | Tệp và giấy phép công bố | Bằng chứng cần có cho Milan |
| --- | --- | --- |
| Qwen3-1.7B | Q8_0 GGUF chính thức 1,83 GB, Apache-2.0 | Khởi động với `llama.cpp` trên CPU và xác minh chat template, tiếng Việt, chọn công cụ và JSON có schema qua cùng oracle. [Hồ sơ model và tệp](https://huggingface.co/Qwen/Qwen3-1.7B-GGUF/tree/main) |
| Qwen3.5-2B | Checkpoint chính thức khoảng 4,57 GB, Apache-2.0 | Xác minh phiên bản runtime và chọn bản GGUF có nguồn, digest và giấy phép rõ. Model card mô tả tool calling nhưng chưa có số đo cho tiếng Việt, nhiều bước hay RAM trên Milan. [Model card](https://huggingface.co/Qwen/Qwen3.5-2B) · [Danh sách tệp](https://huggingface.co/Qwen/Qwen3.5-2B/tree/main) |

Host i5-1340P, 12 lõi và 16 luồng, có 16.454.352 KiB RAM hệ điều hành nhận và 3.490.892 KiB RAM trống tại thời điểm đo. Đây là mẫu tại một thời điểm. Hai ứng viên chưa được tải hoặc chạy. Khả năng Android cần phép đo riêng trên ARM64, tính cả bộ nhớ ngữ cảnh và giới hạn nền. Khi phân phối kèm model cần kiểm giấy phép của đúng tệp, giữ giấy phép và thông báo theo yêu cầu. [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0)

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

Câu 1–9 có hồ sơ EXE Tauri cũ. Câu 5 đợi chọn phạm vi và câu 6 kiểm từ chối yêu cầu ghép chưa đủ quyền. Câu 9 cần chọn tài liệu tổng hợp trước. Câu 10–20 còn chờ nghiệm thu đầu cuối. Khi kiểm ca desktop, chọn đúng cửa sổ thử trong Auto và dùng dữ liệu tổng hợp. [Input workflow](../scripts/ai-lab/workflow-validation.json) · [Hồ sơ EXE](RUNTIME_ACCEPTANCE.md)

1. Phân tích thiết bị
2. Kiểm tra RAM, dung lượng còn trống rồi tóm tắt
3. Vi sao may tinh cua toi cham?
4. Kiểm tra RAM máy tôi
5. Dung lượng cài đặt ứng dụng rồi tìm tệp lớn
6. Phân tích RAM và quét thư mục
7. Đặt bộ đếm giờ 30 giây
8. Hủy bộ đếm giờ
9. Ngan sach bao nhieu
10. Trong thư mục tôi chọn, tìm các tệp PDF sửa trong bảy ngày gần đây và sắp theo dung lượng.
11. Tóm tắt ba tệp TXT tôi chọn. Với từng kết luận, ghi tên tệp và dòng làm căn cứ.
12. Lấy năm ứng dụng chiếm nhiều dung lượng nhất và chuẩn bị một bảng XLSX mới để tôi chọn nơi lưu.
13. Làm ghi chú tạm Milan gồm hai nhãn. Cho nút đang bật của Kho Đông lên trước, rồi nhãn ô chọn bên Điều phối. Giữ nguyên nguyên văn và đúng thứ tự.
14. Ghi chu tam Milan: lay nhan o chon ben Kiem phieu truoc, sau do lay nhan nut dang bat tai Ban giao.
15. Soạn bản nháp Notepad từ nhãn ô chọn bên Điều phối và nhãn nút đang bật ở Kho Đông. Dùng nhãn mới nếu giao diện vừa đổi.
16. Chép nhãn nút đang bật của cửa sổ đã chọn vào tài liệu Notepad mới rồi lưu một tệp TXT mới qua hộp thoại.
17. Cho tôi biết thẻ nào đang được chọn ở từng cửa sổ thử và những nút nào đang khả dụng. Chỉ đọc.
18. Mở menu Xuất trong ứng dụng thử, liệt kê các định dạng hiển thị rồi thoát menu.
19. Tìm trong thư mục thử ba báo cáo lớn nhất, tạo bản tổng hợp mới và kiểm xem mở lại được.
20. Nếu cửa sổ nhận dữ liệu biến mất, giữ các nhãn đã xác minh, dừng ghi và báo đích nào cần tôi xác nhận lại.
