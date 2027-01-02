# Năng lực tự điều khiển của Milan

## Hoàn thành theo bằng chứng từ hai danh mục · 2027-01-02

`68c1cad` mở rộng trạng thái kế hoạch từ tổng ứng viên sang số ứng viên và tình trạng tra cứu của từng danh mục. Ví dụ, hai bản ghi Wikipedia đã xác minh và một bản ghi Wikipedia nữa chỉ còn là bước hợp lệ nếu người dùng chọn chế độ một danh mục bất kỳ. Khi yêu cầu cả hai, planner dành lượt cho Crossref. Lỗi nguồn có thể khiến mục tiêu còn lại bất khả thi. Khi đó UI giữ các bản ghi đã xác minh và backend không cấp mã xuất báo cáo.

Bộ chọn không dùng model ưu tiên ứng viên có sẵn, danh mục đang thiếu và độ phù hợp chủ đề. Lựa chọn model dùng cùng menu được lọc. Một mô hình sinh chỉ số hợp lệ vẫn cần adapter xác minh record trước khi bước được tính. Hai danh mục mô tả đường thu thập dữ liệu. Bằng chứng xác minh gồm bản ghi, URL, thời điểm truy xuất và sự trùng khớp chủ đề. [Adapters](../src-tauri/src/assistant/research/public_task.rs) · [Planner](../src-tauri/src/assistant/agent/public_research.rs)

| Thành phần xem xét | Quyết định trong lượt này |
| --- | --- |
| LangGraph, MIT | Dùng mô hình chuyển trạng thái và điểm tiếp tục để so với planner hiện có. Milan giữ Rust và checkpoint trạng thái phiên để tránh thêm runtime Python cùng bộ lưu trạng thái tác vụ. [Mã và giấy phép](https://github.com/langchain-ai/langgraph) |
| Semantic Kernel, MIT | Kiểm function calling và khai báo tool. Milan tiếp tục dùng Rust IPC typed vì vẫn cần adapter Windows, scope và hậu kiểm riêng. [Mã](https://github.com/microsoft/semantic-kernel) · [Giấy phép](https://github.com/microsoft/semantic-kernel/blob/main/LICENSE) |
| pywinauto, BSD-3-Clause | Đối chiếu Win32/UIA hai lớp. Chưa thêm pywin32, comtypes hoặc Python. Giữ lớp Rust UIA hiện có ở đường desktop Windows. [Mã và dependency](https://github.com/pywinauto/pywinauto/blob/master/Readme.txt) |
| Tesseract, Apache-2.0 | Có hướng chạy OCR CPU và bộ dữ liệu tiếng Việt ngoại tuyến. Host hiện chỉ công bố `en-US` qua `Windows.Media.Ocr`. Cần bộ ảnh VI có đáp án và phép đo độ chính xác trước khi thay adapter. [Tesseract](https://github.com/tesseract-ocr/tesseract) · [Dữ liệu `vie`](https://github.com/tesseract-ocr/tessdata_fast/blob/main/vie.traineddata) · [Recognizer trên host](D:/MilanTools/artifacts/critical-recovery/d0468ea-verified/windows-ocr-availability.json) |
| Open Interpreter và OpenHands | Xem luồng dùng công cụ trong ứng dụng và thực thi mã. Những luồng thực thi mã do model sinh nằm ngoài phạm vi Milan. Chưa tích hợp runtime hay dịch vụ của hai dự án. [Open Interpreter](https://github.com/openinterpreter/openinterpreter) · [OpenHands](https://github.com/OpenHands/OpenHands) |
| SmolLM3-3B, Apache-2.0 | Đối chứng GGUF Q4_K_M chạy CPU bằng llama.cpp đã ghim. Tệp 1.915.305.792 byte và chỉ có trong cấu hình Windows fixture. Tiếng Việt không được nêu trong nhóm sáu ngôn ngữ hỗ trợ gốc của model. [Model card](https://huggingface.co/HuggingFaceTB/SmolLM3-3B) · [GGUF](https://huggingface.co/bartowski/HuggingFaceTB_SmolLM3-3B-GGUF) |

## Kiểm toán giải nghĩa mục tiêu và điều phối · 2027-01-02

| Điểm lỗi | Bằng chứng trong mã và phép đo | Thay đổi |
| --- | --- | --- |
| Chọn sớm bước cuối | Menu `WorkingText::menu` có preview trực tiếp khi chưa thu nhãn và có preview dùng bộ đệm ngay sau nhãn đầu tiên. Chỉ số hợp lệ theo JSON schema vẫn có thể chọn hai bước đó. Lượt #15 ghi nhiều bản nháp một nguồn. | Route ghép nguồn nhận một mục tiêu typed trước. Bộ lập kế hoạch kiểm chính xác bộ nhãn có thứ tự và đọc lại trước khi phát hành preview. Menu đọc chung chỉ có bản nháp một nhãn cho đích được nêu. |
| Sai nguồn và sai thứ tự | Parser cũ đặt vai trò điều khiển trước tên cửa sổ, lấy thứ tự xuất hiện của tên làm thứ tự đầu ra. Menu model cũ trộn tên nguồn, nhãn, thao tác đọc, ghi nháp và dừng. | Tách vai trò và trạng thái, tên cửa sổ đã chọn, đích và thứ tự thành cấu trúc. Với nhóm yêu cầu hai nguồn đủ ràng buộc mà parser chưa xác định được quan hệ, Qwen chọn một trong tối đa bốn cách hiểu hoặc yêu cầu làm rõ. Bộ giải nghĩa chỉ nhận tên hai cửa sổ và mục tiêu. Adapter UIA tự gắn từng vai trò vào một control duy nhất đã xác minh. |
| Dừng giữa chừng | Desktop có thể chuyển quan sát đọc lại thành trạng thái verified dù model chưa chuẩn bị bản nháp. Tra cứu công khai yêu cầu model chọn kết thúc ngay cả khi đủ ba bản ghi. | Desktop trả cần làm rõ nếu đích nháp đã nêu mà không có nháp. Tra cứu chốt theo số bản ghi đã hậu kiểm, tự thực hiện bước duy nhất còn khả thi và chỉ hỏi model để xếp hạng nếu có nhiều bước. |
| Hết khả năng phục hồi | Một thao tác đọc thất bại tiêu hao lượt. Menu tra cứu cũ tiếp tục chào thao tác mà sau khi chọn có thể không đủ lượt để hoàn thành. | Dự đoán giới hạn tốt nhất từ ngân sách, ứng viên còn lại và nguồn chưa tra. Chỉ cho bước có đường đạt đích trong giới hạn. Dự đoán không thể tự tạo bản ghi đã xác minh. Sau mỗi kết quả thật, planner tính lại. |
| Phạm vi tổng quát | Hai cửa sổ, loại control có UIA, bộ đệm tối đa hai nhãn, một đích nháp đã biết. Tập model cũ đo lựa chọn trong fixture và hai hiệu ứng Win32 trên tiến trình thử. | Thêm phép đối chứng ba phương án trên cùng oracle. Quyết định hiệu ứng và danh tính tiếp tục do adapter, policy và thẻ xác nhận kiểm. Quyền theo nhiệm vụ vẫn ở fixture do chưa qua gate Tauri tài khoản thường. |

Mô hình có hai trách nhiệm ở các luồng này. Trong desktop có thể đề xuất cách gắn vai trò với các cửa sổ và thứ tự nguồn. Trong tra cứu có thể xếp hạng các bước khả thi. Rust quyết định khả năng thực hiện, khớp control, trạng thái sống, điều kiện hoàn thành và dừng. Bộ nhớ trong phiên gồm nhãn kèm phiên bản quan sát, bản ghi đã thử và biên nhận trả về. Hiện chưa có kho kỹ năng tự học, quyền bền vững hoặc khả năng dựng một hợp đồng hoàn thành cho mọi yêu cầu.

Mã `44845bc` giải quan hệ trước và sau giữa hai nguồn bằng ràng buộc có kiểu. Câu tiếng Việt “đặt nhãn A sau nhãn B” và câu tiếng Anh tương đương cho thứ tự B rồi A. Khi cần model phân giải vai trò, menu giữ thứ tự đã suy ra từ ràng buộc. Quan hệ mâu thuẫn khiến Milan yêu cầu làm rõ trước khi khởi động model để diễn giải.

| Công nghệ được xem xét | Cách áp dụng |
| --- | --- |
| Agent S2, Apache-2.0 | Áp dụng việc tách quyết định cấp mục tiêu khỏi thao tác cấp UI và cập nhật kế hoạch sau quan sát mới. Không cần runtime Python và các client model của Agent S cho thiết kế này. [Công trình](https://arxiv.org/abs/2504.00906) · [Giấy phép](https://github.com/simular-ai/Agent-S/blob/main/LICENSE) |
| SeeAct và Windows UI Automation | Tái dùng nguyên tắc tách ý định khỏi định vị. Dùng UIA control type và state trên Windows cho đề xuất có cấu trúc. Hành vi menu, tab và hộp thoại phổ quát vẫn cần scoped adapter và biên nhận riêng. [SeeAct](https://arxiv.org/abs/2401.01614) · [Microsoft UIA](https://learn.microsoft.com/en-us/dotnet/framework/ui-automation/ui-automation-control-patterns-overview) |
| Goal-oriented action planning | Tái dùng tìm kiếm hữu hạn của Milan. Trạng thái nguồn và giới hạn bước xác định đường đi. Adapter là nơi xác minh tác động thực tế. Cách này không thêm dependency hay trọng số. [GOAP](https://www.gamedevs.org/uploads/three-states-plan-ai-of-fear.pdf) |
| OSWorld | Tham khảo cách dùng môi trường ứng dụng và oracle phát hiện đầu ra độc lập. Tiếp tục chấm tập 150 đã ghim của Milan bằng biên nhận cùng SHA. [OSWorld](https://arxiv.org/abs/2404.07972) |
| Reflexion và Voyager | Khảo sát kinh nghiệm theo phiên và truy xuất kỹ năng. Milan giữ dữ kiện và biên nhận đã xác minh trong phiên thay vì chép các kết luận tự sinh vào bộ cấp quyền. Kỹ năng cấu trúc có phiên bản vẫn ở mức thiết kế. Voyager lưu kỹ năng dưới dạng mã thực thi nên cách lưu đó nằm ngoài policy của Milan. [Reflexion](https://arxiv.org/abs/2303.11366) · [Voyager](https://arxiv.org/abs/2305.16291) |
| OmniParser và UI-TARS | Hai hướng phân tích ảnh hoặc grounding bằng vision model. Chưa tải hay đo runtime. OmniParser có điều kiện giấy phép theo tệp trọng số. Việc chọn model cần đo RAM, CPU, ảnh theo phiên và chính sách phân phối riêng. [OmniParser](https://huggingface.co/microsoft/OmniParser-v2.0) · [UI-TARS 2B](https://huggingface.co/ByteDance-Seed/UI-TARS-2B-SFT) |
| SAF, Intents và MediaProjection | Android tiếp tục tái dùng planner và adapter đã được phép. SAF cấp quyền tài liệu theo picker. MediaProjection có consent quan sát riêng. Google Play giới hạn dùng AccessibilityService cho tác vụ tự khởi tạo, tự lập kế hoạch và tự thực thi đối với ứng dụng thông thường. [SAF](https://developer.android.com/training/data-storage/shared/documents-files) · [MediaProjection](https://developer.android.com/media/grow/media-projection) · [Chính sách Google Play](https://support.google.com/googleplay/android-developer/answer/10964491) |

Kho UI-TARS 2B SFT công bố Apache-2.0 và khoảng 9,79 GB dữ liệu. OmniParser có detector cũ AGPL-3.0, detector v3 và captioner MIT theo hồ sơ trọng số. Host i5-1340P có 12 lõi, 16 luồng, xấp xỉ 16 GiB RAM nhận được, khoảng 3 GiB RAM trống tại lúc kiểm và khoảng 42 GiB trống trên D. RAM cho giải mã ảnh và độ trễ CPU chưa được đo trên host. Model vision chưa được tải, do native runtime đang bị DriveGuard chặn. Qwen đang đo chỉ dùng dữ liệu có cấu trúc. [Tệp UI-TARS](https://huggingface.co/ByteDance-Seed/UI-TARS-2B-SFT/tree/main) · [Giấy phép trọng số OmniParser](https://huggingface.co/microsoft/OmniParser-v2.0#license)

## Kiểm toán năng lực sản phẩm · 31/12/2026

| Thành phần | Đã có bằng chứng | Giới hạn còn mở |
| --- | --- | --- |
| Quản lý thiết bị | Các EXE cũ đọc chỉ số, xếp hạng dung lượng ứng dụng, phân tích thiết bị và xử lý nguồn trả một phần. | Chẩn đoán nguyên nhân và hậu kiểm hiệu quả sau biện pháp sửa còn giới hạn theo collector và tác vụ đã cấp. |
| Hiểu mục tiêu và planner | Auto tái dùng bộ lập kế hoạch chỉ đọc, registry typed, lựa chọn model cục bộ và nhánh suy luận xác định. Tìm tệp có thể kết hợp nhiều điều kiện độc lập trước khi cấp scope. | Ngữ pháp tìm tệp chỉ bao phủ các điều kiện đã khai báo. Planner ứng dụng, tài liệu, trình duyệt và thiết bị vẫn có quy trình riêng. Chưa có kế hoạch động chung để ghép tùy ý giữa các adapter. |
| Bộ nhớ | Hội thoại cục bộ, lưu và chạy lại thứ tự đọc, khôi phục báo cáo RFC và snapshot có giới hạn, áp dụng cho các luồng đã triển khai. | Chưa học kỹ năng mới, chưa tự nạp quyền cũ và chưa có checkpoint phổ quát cho hiệu ứng. |
| Quan sát | UIA Windows đọc có phạm vi và kiểm danh tính từng cửa sổ. OCR Windows theo tài nguyên chọn. Windows và Android có siêu dữ liệu tệp qua picker riêng. | UI tùy biến, secure desktop, giá trị nhạy cảm, điều khiển không công bố trạng thái và quan sát ứng dụng Android khác còn ngoài phạm vi. |
| Điều khiển và phục hồi | Lượt cũ kiểm Scratchpad app-owned, các bước sau lỗi và đọc độc lập Win32. Edge loopback và điều phối thử có bằng chứng fixture. Fixture mới kiểm bảo vệ hard link của pilot. | Notepad Tauri `DOC-04`, thao tác trong ứng dụng chưa đăng ký, truyền dữ liệu qua ứng dụng tùy ý và browser sản phẩm còn thiếu nghiệm thu. |
| Tài liệu | EXE cũ đã kiểm tra cứu tài liệu đã chọn, RFC, xuất Word/Markdown và bảng tính dung lượng ứng dụng theo từng luồng. | Các loại định dạng, chế độ xuất và quy trình nhiều nguồn còn phụ thuộc adapter. Chưa tự tìm, đọc, tổng hợp và lưu kết quả trong một luồng duy nhất. |
| An toàn | Quyền đọc theo picker, kiểm định danh, xác nhận từng hiệu ứng, chống replay, tạo mới và hậu kiểm độc lập. Cổng quyền theo nhiệm vụ chỉ dùng cho fixture. | Còn kiểm race/thu hồi thực tế trong Tauri và nghiệm thu độc lập trên tài khoản thường trước khi bật pilot. |
| Windows | Có build hiện hành, CI và gói cùng SHA theo checkpoint. Windows native runtime cũ có hồ sơ riêng. | Host hiện chưa qua DriveGuard. Runner cài gói có quyền khác chuẩn desktop nghiệm thu. |
| Android | APK ARM64 signed test, SAF đọc siêu dữ liệu và bộ lọc scanner dùng chung hợp đồng Rust. | Emulator trước có ANR, lần mới static. Physical hoãn. Điều khiển UI ứng dụng khác cần phương án tương thích hệ điều hành và kênh phân phối. |
| UI/UX và hiệu năng | Thẻ xác nhận, luồng chọn thư mục, trạng thái partial và Stop của scanner đã có. Bản mới hiển thị bộ lọc Auto trước khi chạy. Có log model theo pha trên runner. | Trải nghiệm runtime mới, độ trễ host, UI desktop/mobile tương tác và khả năng tự chủ toàn hệ thống chưa có mẫu nghiệm thu đủ. |
| Phân phối | Có chuẩn đóng gói EXE/MSI/NSIS và APK ARM64 ký thử, archive và biên nhận checksum. | Gói test dùng cho checkpoint. Phân phối chính thức và ký phát hành cần quy trình của chủ dự án. |

Tiến độ tổng thể `UNKNOWN`. Benchmark cố định dùng 90 development và 60 acceptance. Bằng chứng fixture, runtime sản phẩm và nghiệm thu theo catalog có hồ sơ riêng. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [Ma trận](COMPLETION_MATRIX.md)

## Luồng Auto tìm tệp có phạm vi

Auto biên dịch tên chứa một cụm có dấu ngoặc kép, loại tệp, phần mở rộng, ngưỡng byte, khoảng sửa gần đây và thứ tự thành một `Query`. Thứ tự các điều kiện có thể thay đổi. Điều kiện mâu thuẫn hoặc yêu cầu ghép hiệu ứng sẽ cần làm rõ. Chuỗi nhập chỉ tạo bộ lọc, thư mục phải đến từ picker của hệ điều hành. Màn hình Lưu trữ hiện phạm vi mới và bộ lọc trước khi chạy. Windows và Android đọc siêu dữ liệu qua scanner hiện có, giữ trạng thái hủy và partial. Khi dùng đường này, tìm tệp không tự ghi bản tóm tắt vào lịch sử.

### Android và luồng đồng ý khi mở rộng

SAF cho phép truy cập cây thư mục do người dùng chọn, có thể từ chối hoặc thu hồi. Truy cập UI của ứng dụng khác là năng lực riêng. MediaProjection cần chấp thuận theo phiên, cho phép lấy hình ảnh trong giới hạn hệ điều hành và phải dừng khi phiên bị thu hồi. Ảnh có thể chứa nội dung cá nhân nên phương án chỉ xem xét xử lý cục bộ, có chỉ báo, giới hạn phiên và ẩn vùng được bảo vệ. AccessibilityService cần khai báo, đồng ý rõ ràng và review theo kênh phát hành. Google Play cấm dùng Accessibility để ứng dụng tự khởi tạo, lập kế hoạch và thực thi hành động. Hai cơ chế này chưa được bật cho Milan. [SAF](https://developer.android.com/training/data-storage/shared/documents-files) · [MediaProjection](https://developer.android.com/media/grow/media-projection) · [Google Play](https://support.google.com/googleplay/android-developer/answer/10964491)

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

Host i5-1340P, 12 lõi và 16 luồng, có 16.454.352 KiB RAM hệ điều hành nhận và 3.490.892 KiB RAM trống trong mẫu ban đầu. Hai ứng viên đã chạy riêng trên Windows hosted ngày 02/01/2027. Khả năng Android cần phép đo riêng trên ARM64, tính cả bộ nhớ ngữ cảnh và giới hạn nền. Khi phân phối kèm model cần kiểm giấy phép của đúng tệp, giữ giấy phép và thông báo theo yêu cầu. [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md) · [Apache-2.0](https://www.apache.org/licenses/LICENSE-2.0)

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

**Đã nghiệm thu trên EXE cũ.** Câu 7 dùng ô Tài liệu và tệp tổng hợp đã chọn. Các kết quả này thuộc từng luồng được dẫn nguồn. [Input workflow](../scripts/ai-lab/workflow-validation.json) · [Hồ sơ EXE](RUNTIME_ACCEPTANCE.md)

1. Phân tích thiết bị.
2. Kiểm tra RAM, dung lượng còn trống rồi tóm tắt.
3. Vi sao may tinh cua toi cham?
4. Kiểm tra RAM máy tôi.
5. Đặt bộ đếm giờ 30 giây.
6. Hủy bộ đếm giờ.
7. Ngan sach bao nhieu?

**Có thể thử, còn chờ nghiệm thu đầu cuối ở checkpoint hiện tại.** Với nhóm tìm tệp, mở Lưu trữ từ thẻ Trợ lý, chọn thư mục và bấm chạy. Với nhóm tài liệu, chọn tệp trong phần Tài liệu.

8. Trong thư mục tôi chọn, tìm các tệp PDF sửa trong bảy ngày gần đây và sắp theo dung lượng.
9. Tìm tệp XLSX tên chứa “Doanh số” lớn hơn 2 MB dưới 50 MB rồi sắp theo tên.
10. Tìm tệp video lớn hơn 500 MB trong thư mục tôi chọn.
11. Tìm tệp nén nhỏ hơn 10 MB và sắp theo tên.
12. Tìm tệp TXT tên chứa “biên bản” trong thư mục đã chọn.
13. Tìm tệp hình ảnh dưới 5 MB và sửa trong 7 ngày gần đây.
14. Tìm tệp PDF ít nhất 1 MB tối đa 10 MB rồi sắp theo ngày sửa.
15. Tìm tài liệu sửa trong ba ngày gần đây trong thư mục đã chọn.
16. Tìm tệp DOCX tên chứa “hợp đồng” và sắp theo tên.
17. Tìm tệp bộ cài lớn hơn 100 MB trong thư mục tôi chọn.
18. Tìm tệp âm thanh sửa trong hai ngày gần đây.
19. Dung lượng cài đặt ứng dụng rồi tìm tệp lớn.
20. Trong ba tài liệu đã chọn, ngân sách thiết bị được ghi ở những dòng nào?
21. Đối chiếu RFC 9110 và RFC 9111 về cache HTTP.
22. Xem dung lượng các ứng dụng rồi chuẩn bị bảng Excel.

**Chưa hỗ trợ đầu cuối.** Dùng thư mục thử và dữ liệu tổng hợp khi kiểm phản hồi giới hạn.

23. Tìm mọi báo cáo liên quan đến ngân sách dựa vào nội dung trong thư mục đã chọn rồi xuất Word mới.
24. Gộp dữ liệu từ ba bảng Excel, đối chiếu theo mã sản phẩm và tạo bảng kết quả mới.
25. Mở trình duyệt, chọn nguồn độc lập về chủ đề tôi nêu rồi tạo báo cáo có trích dẫn.
26. Phân loại các tệp theo nội dung rồi di chuyển vào thư mục phù hợp sau khi tôi duyệt.
27. Mở ứng dụng tôi đang dùng, chọn menu Xuất, đi qua hộp thoại và xác minh tệp đã tạo.
28. Lấy bảng từ cửa sổ trình duyệt, điền vào ứng dụng kế toán rồi kiểm từng dòng.
29. Tự tìm ứng dụng khác để làm tiếp nếu ứng dụng đang dùng biến mất giữa chừng.
30. Trên Android, chuyển sang ứng dụng khác và đi qua các tab để kiểm một mục trong ứng dụng đó.
## Khôi phục lập kế hoạch và kiểm chứng nguồn · 2027-01-02

`goal_plan::next` tìm đường trên trạng thái hữu hạn do adapter khai báo, tối đa 192 trạng thái và tám bước. Mỗi lượt chỉ trả bước tiếp theo. Nhánh desktop dùng thứ tự nguồn đã ràng buộc với hai cửa sổ người dùng chọn. Khi thu thập xong phải đọc lại UIA, đối chiếu đích và các nhãn trước khi tạo preview. Policy cùng registry hiện hành giữ quyền tác động. Nhánh tài liệu dùng cùng planner để duyệt độc lập tối đa ba tệp TXT, MD hoặc CSV đã chọn. Một nguồn lỗi vẫn có biên nhận riêng và các nguồn còn đọc được vẫn có đoạn trích cùng số dòng. Người dùng chọn đích tệp Word mới trên Windows bằng hộp thoại lưu hiện hành. [Planner](../src-tauri/src/assistant/goal_plan.rs) · [Desktop](../src-tauri/src/assistant/agent/desktop_goal/draft/goal.rs) · [Tài liệu](../src-tauri/src/assistant/knowledge.rs)

Nguồn và đích của luồng desktop hiện được hiểu cho nhóm mục tiêu nhãn UIA đã ràng buộc. Luồng tài liệu nhận nhóm câu VI/EN nêu rõ chủ đề, tài liệu sẽ chọn và yêu cầu báo cáo Word. Kết quả là các đoạn liên quan, có dẫn nguồn. Công việc tìm toàn bộ nội dung một thư mục, nối bảng theo khóa, trình duyệt tổng quát và di chuyển dữ liệu qua ứng dụng bất kỳ còn mở. Pilot quyền theo nhiệm vụ tiếp tục chỉ biên dịch trong fixture. Android dùng chung luồng đọc và preview, lưu DOCX qua SAF chưa triển khai.

### Câu thử luồng tài liệu mới

Chọn Auto trong Trợ lý, dùng tệp tổng hợp UTF-8. Mỗi câu yêu cầu chọn tối đa ba tệp. Mục lưu Word cần Windows. Cả tám câu còn chờ nghiệm thu Tauri tương tác.

1. Tìm thông tin về ngân sách thiết bị trong các tài liệu tôi chọn rồi tạo báo cáo Word.
2. Tìm thời hạn giao hàng trong tài liệu tôi chọn và tạo báo cáo Word.
3. Trích xuất lịch bảo trì trong ba tài liệu tôi chọn rồi xuất Word.
4. Đối chiếu kết quả kiểm kê trong các tài liệu tôi chọn rồi tạo báo cáo Word.
5. Tìm thông tin về lịch nghiệm thu trong các tài liệu đã chọn và tạo một báo cáo Word.
6. Trích xuất khối lượng vật tư trong các tài liệu tôi chọn và tạo báo cáo Word.
7. Tìm hạn mức lưu trữ trong tài liệu tôi chọn rồi xuất Word.
8. Đối chiếu thời hạn bảo hành trong ba tài liệu tôi chọn rồi tạo báo cáo Word.
