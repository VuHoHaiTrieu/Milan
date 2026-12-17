# Kiểm toán Atlas Core · V12

## V16 · Chọn tệp và đọc bằng chứng

Thay nút file mặc định bằng nút Atlas đã địa phương hóa VI/EN. Ô file native vẫn nhận thao tác chọn của người dùng. Danh sách tệp và nguồn dài có wrapping. Panel có trạng thái chờ, dừng, nguồn lỗi, đoạn không khớp, mất mã lưu và read-back thất bại. Kết quả ghi nguồn và dòng, các nút lưu và ghim là hai thao tác riêng. Chế độ đọc tài liệu ẩn gợi ý Chat khi mở panel và chưa có hội thoại.

Kiểm Windows Tauri ở 320/390/1366 px trên theme VI tối và EN sáng. Đã thấy focus ring, nút 44 px và Enter ở ca tài liệu. Media reduced-motion được giả lập và kiểm khớp. Vitest kiểm IME của composer, chưa có kiểm IME/zoom toàn luồng trên Android thật. [Ảnh và runtime](RUNTIME_ACCEPTANCE.md)


## V15.0 · Báo cáo có bằng chứng trong Assistant

Quan sát build đầu `d2a3815` trên Windows Tauri cho thấy vị trí cuộn tự động làm khuất thẻ tổng hợp ở kích thước điện thoại. Bản `52e4cc9` đặt kết quả mới ở vùng nhìn thấy, thu gọn chi tiết dung lượng ứng dụng và ghi rõ số tổng là dung lượng trống trên các volume đã đọc. Từng nguồn giữ trạng thái, phần mở bằng chứng và đường đi đến màn hình thiết bị.

Ảnh trước sửa nằm ở `D:/MilanTools/artifacts/milan-v15/d2a3815/cognitive-390.png`. Thư mục `D:/MilanTools/artifacts/milan-v15/52e4cc9` chứa hai ảnh VI tối `cognitive-390.png`, `cognitive-1366.png` và ba ảnh EN sáng `cognitive-en-320.png`, `cognitive-en-390.png`, `cognitive-en-1366.png`. Đã quan sát ảnh tối và hai viewport sáng 390/1366. Harness thử phím Enter trên trường đang focus, xác nhận phần tổng hợp hiển thị và kiểm scrollWidth ở 320, 390, 1366 px. Đây là kiểm bố cục hẹp trên Windows WebView2. [Runtime](RUNTIME_ACCEPTANCE.md)

## V14.1 · Biên nhận tính toán và điều khiển sở thích

EXE `8820c1c` đưa câu `Tính (12 + 4) × 3` vào Chat và hiển thị văn bản của Qwen. EXE `e44df86` dùng thẻ kết quả với 48 và phần mở rộng **Xem phép tính**. Đã xem ảnh trước/sau ở 390 px và ảnh VI tối ở 1366 px, kiểm gửi bằng Enter trong Tauri và mode sáng EN. Không tràn ngang theo CDP ở 320/390/1366. Ảnh `calculator-legacy-*`, `calculator-*` và `calculator-en-*` ở `D:/MilanTools/artifacts/milan-v141/e44df86`.

Control sở thích ghi sau bấm lưu và đọc/xóa lại ở tiến trình mới. Một lỗi tên file component và storage chỉ phân biệt hoa/thường làm TypeScript Windows biên dịch lỗi khi thêm sở thích; đã đổi tên phần lưu trữ và lint/build lại. Các kiểm Narrator/TalkBack, IME thiết bị thật và zoom hệ thống còn cần lượt riêng. [Runtime](RUNTIME_ACCEPTANCE.md)

## V14 · Auto, bản sao hội thoại và tra cứu

WebView Windows 11 báo 320/320, 390/390 và 1366/1366 CSS px cho chiều rộng trang/viewport. Ảnh `3658a9f` cho thấy nút nhảy che gợi ý ở viewport hẹp khi phiên trống và người dùng cuộn phần Wiki. `8820c1c` ẩn nút khi chưa có lượt chat và đổi gợi ý timer thành phép đọc dung lượng. Lượt chạy lại không tràn ngang, mode select cao 44 CSS px ở cả ba kích thước. Đã xem ảnh 320 và 1366 sau sửa, phần nhập vẫn ở đáy, kết quả tra cứu cuộn trong vùng hội thoại. Ảnh sau sửa ở `D:/MilanTools/artifacts/milan-v14-ai-lab/8820c1c/assistant-v14-{320,390,1366}.png`. Ảnh baseline V13 ở `D:/MilanTools/artifacts/milan-v13-chat/delivery`.

Kiểm native đã bấm gửi, mở lại và xóa bản lưu sau reload WebView và khi chạy lại toàn ứng dụng. Lượt EN theme sáng lặp số đo 320/390/1366 và truy xuất từ Wikipedia tiếng Anh. Đã xem ảnh 390/1366 sáng tại thư mục `light-en` của gói bằng chứng. Nghiệm thu accessibility trên Narrator/TalkBack và thiết bị cảm ứng thật còn mở. [Kết quả runtime](RUNTIME_ACCEPTANCE.md)

Đã quan sát baseline 6322adc và bản c3760c7 trong WebView2 với hồ sơ D cô lập. Mỗi bản có 40 ảnh của 10 view ở 1366 × 900 và 390 × 844 CSS px, cả light/dark. Bộ thử ghi geometry thêm ở 320, 360, 412, 768, 1024, 1280, 1440 và 1920 CSS px. Trên mỗi bản, 120 phép đo không thấy tràn ngang ở document và workspace. Nội dung thiết bị trong ảnh do collector thật trả. Các ảnh trên D nằm ngoài Git.

| Vấn đề | Mức | Nguyên nhân | Thay đổi |
|---|---|---|---|
| UI Lưu trữ tìm hụt tệp nhỏ | Cao | Bộ lọc lấy đầu vào từ mẫu tệp lớn, đã tái hiện bằng picker với tệp PDF ở thư mục con | Thêm form tìm trên scope đã chọn và bảng kết quả có phân trang. Mẫu top vẫn tách riêng. |
| Checkbox/select thiếu đồng bộ | Trung bình | Kiểu tính toán baseline là appearance auto, select không có mũi tên Atlas. Một số rule dùng background shorthand | Áp style Atlas dùng chung, bỏ override và giữ fallback forced colors. |
| Kích thước app dễ hiểu như đã đo | Trung bình | UI không diễn giải nguồn EstimatedSize | Hiển thị nhãn và ký hiệu ước tính theo bằng chứng backend. |
| Tìm thất bại làm mất đường dẫn đã chọn | Trung bình | UI xóa scope sau mọi lỗi bắt đầu job | Giữ scope với lỗi tiêu chí/job để chỉnh và thử lại, bỏ khi ID không còn hiệu lực. |
| Mật độ bảng app ở 390 px | Trung bình | Cột tên, phiên bản và kích thước chia chiều rộng nhỏ. Tên dài phải xuống nhiều dòng dù trang không tràn ngang | Từ 540 CSS px trở xuống, bảng giữ tên và dung lượng, phần chi tiết vẫn hiển thị phiên bản. |

Ảnh chi tiết và log trước/sau ở D:/MilanTools/artifacts/milan-v12-ui. Bản sau có thêm ảnh form và kết quả tìm ở desktop/mobile, gồm bản English trên mobile. Tab từ summary vào trường tên có focus ring. Chế độ forced colors khôi phục select native. Nhãn ngày đã bản địa hóa, cách hiển thị bên trong date picker vẫn theo WebView/OS. Chưa có nghiệm thu TalkBack/Narrator, bàn phím ảo Android hoặc tương phản của mọi trạng thái modal. [Atlas Core](UI_UX_DESIGN_SYSTEM.md) · [Hồ sơ runtime](RUNTIME_ACCEPTANCE.md)

Ở bản `283c13b`, cột tên rộng 215 px tại 390 CSS px, so với 156 px trước đó. Tại 320 CSS px, cột rộng 145 px, trước đó là 122 px. Bảng không tràn ngang ở 320/390/1366 CSS px trong light/dark. Chi tiết có phiên bản và đóng được bằng Escape. Lượt quan sát đầu phát hiện tên nguồn Windows chưa qua bản địa hóa và danh sách xếp hạng cần mở bằng chứng. Bản `d884115` dịch ba nguồn registry sang nhãn VI/EN và mở sẵn kết quả xếp hạng trong câu trả lời.

Đã quan sát EXE `d884115`, gồm ảnh Application Center ở 390/320 CSS px, chi tiết tiếng Anh ở desktop và câu trả lời có đủ ba mục trên mobile. Các cặp chữ/nền đo trên tiêu đề cột, tên app, chú thích dung lượng, trạng thái Trợ lý, điều khiển bằng chứng và danh sách kết quả đạt từ 6,59:1 trở lên sau khi theme ổn định. Lần lấy mẫu đầu rơi trong khoảng chuyển màu và được lưu riêng. Ảnh và log tại D:/MilanTools/artifacts/milan-v12-applications/final.

## V13 · Composer và bố cục

Đã xem 40 ảnh của 10 view qua WebView2 trên EXE `58c3dad`, desktop/mobile và light/dark. 120 phép đo document/workspace ở nhiều viewport không thấy tràn ngang. Control chọn chế độ trong composer cao 44 CSS px tại 320, 390 và 1366 px. Field tìm tệp có focus ring qua bàn phím, select trở về giao diện hệ thống trong forced colors. Đã kiểm lại trình chọn thư mục native và tệp PDF nằm ngoài mẫu top. Ảnh tại D:/MilanTools/artifacts/milan-v13-ui-final.

Ảnh V13 trước sửa cho thấy tên Milan bị tách dòng cạnh tên model dài ở 390 px. Tiêu đề trả lời dùng hàng có thể xuống dòng theo từng mục và giữ nguyên tên Milan. Probe EXE bàn giao đo tên trên đúng một dòng ở 320 và 390 px. Ảnh Chat sáng/tối, log và ảnh baseline ở D:/MilanTools/artifacts/milan-v13-chat. Kiểm TalkBack/Narrator, bàn phím Android và zoom hệ thống 200% còn cần nghiệm thu riêng.
