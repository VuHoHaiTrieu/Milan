# Milan Cognitive Engine

## V17–V19 · Ảnh được chọn, danh tính đăng ký và việc RFC

| Trụ cột | Kết quả | Gate tiếp theo |
| --- | --- | --- |
| Intelligence | Auto đọc đăng ký ứng dụng bằng tên chính xác hoặc gợi ý tên gần đúng, tách kết quả catalog khỏi danh tính gói. | Planner nhiều mục tiêu, điều phối có điều kiện ngoài tập công cụ hiện có. |
| Research | RFC đã lưu có thể tiếp tục sau restart. Bộ trích chọn ưu tiên bằng chứng khác dòng nguồn. | Provider tìm web có cấu hình thực và đánh giá tổng hợp có dẫn chứng. |
| Memory | Một checkpoint chứa câu hỏi, hai RFC và kết quả gắn timestamp ở kho cục bộ. | Bộ nhớ dự án có tìm kiếm và migration, kho workflow với scope riêng. |
| Perception | OCR WinRT đọc PNG người dùng chọn, trả chữ và truy xuất trích đoạn theo dòng. | Recognizer VI, vùng chữ và hợp nhất cây UIA với ảnh có scope. |
| Computer Use | AppsFolder và AppInfo cung cấp bằng chứng đăng ký gói Windows. | Xác minh executable Win32, mở, quan sát, thao tác và hậu kiểm qua VM hoặc grant phù hợp. |
| Mobile Use | Shared IPC trả unsupported cho OCR WinRT ngoài Windows. | Thiết bị Android, voice, resolver Android và perception bản địa. |
| Autonomous Agent | Phục hồi việc RFC chỉ đọc và mở kết quả đã lưu qua nhiều tiến trình. | Task graph tổng quát, scheduling, Teach/Replay và tiếp tục đa ứng dụng. |
| AI Lab | Đối chứng 176 câu SQuAD, giữ tách regression và holdout. | Holdout VI, benchmark model ứng viên, training dry-run và promotion. |

[Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [AI Lab](AI_LAB_ARCHITECTURE.md)

## V16.1 · Đánh giá lưu trữ có phạm vi

| Trụ cột | Phần bổ sung | Gate tiếp theo |
| --- | --- | --- |
| Intelligence | Auto lập chuỗi đọc tình trạng thiết bị, dung lượng ổ, ước tính dung lượng ứng dụng và đánh giá thư mục do người dùng chọn. | Thử mục tiêu mở với nhiều loại tham số và kế hoạch ngoài lưu trữ. |
| Research | Xếp hạng từ khóa theo độ hiếm trong nguồn và giữ từ nguyên vẹn quanh điểm cắt dòng dài. Trích đoạn vẫn có số dòng. | Đo tiếng Việt bên ngoài và kiểm tổng hợp nhiều nguồn có trích dẫn. |
| Memory | Tóm tắt dung lượng có thể lưu vào lịch sử cục bộ sau khi người dùng chọn lưu. | Trí nhớ dự án và tiếp tục một lượt quét đang chạy sau khi app đóng. |
| Perception | Dùng hộp thoại chọn thư mục native của Windows để lấy phạm vi. | OCR và nhận diện control theo quyền người dùng. |
| Computer Use | Nối picker Windows với scanner đã giới hạn scope. | Mở và điều khiển ứng dụng bên ngoài theo ADR và xác nhận theo đích. |
| Mobile Use | Giữ schema đọc tương thích với nhánh Android và đường SAF riêng. | Chọn phạm vi, lifecycle, inference và tương tác trên điện thoại thật. |
| Autonomous Agent | Công việc tiếp tục qua picker, quét, phân nhóm và đối chiếu cleanup policy trong Assistant. Có hủy quét, đọc lại tiến độ và thử lại chính sách. ID chờ chọn thư mục hết hạn và dùng một lần. | Lịch bền vững, Teach/Replay và phục hồi task đa ứng dụng. |
| AI Lab | So sánh hai EXE cùng ca trên SQuAD dev và 64 bài từ split khác. | Bộ độc lập VI, model mới, training và đo peak RAM. |

[Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [AI Lab](AI_LAB_ARCHITECTURE.md)

## V16 · Research, Knowledge và kết quả có thể đọc lại

Assistant dùng chung cổng worker và hủy cho câu hỏi về tệp người dùng chọn và đối chiếu tài liệu RFC. Bộ truy xuất dùng từ khóa VI/EN để tìm tối đa hai đoạn cho mỗi nguồn. Kết quả chứa số dòng, tiêu đề, địa chỉ và thời điểm truy xuất nếu có. Báo cáo ghi đúng đoạn đã tìm và hiển thị nguồn lỗi riêng. Đây là đối chiếu ở mức đoạn văn bản; kết luận suy luận đa nguồn bằng model còn mở. Auto Storage có thể đọc số đo ứng dụng, sau đó trả yêu cầu chọn thư mục cho bước tệp lớn.

| Trụ cột | Bằng chứng của phiên triển khai | Phần còn mở |
| --- | --- | --- |
| Intelligence | Hỏi tệp local bằng VI không dấu, đối chiếu theo từ khóa, 12 lượt calculator và 9 lượt workflow cũ qua trên EXE cuối. | Hiểu mục tiêu mở và tổng hợp bằng model, suy luận điều kiện phức tạp. |
| Research | Đọc và kiểm 4 trích đoạn từ RFC 9110/9111, giữ kết quả partial, Windows lưu báo cáo Markdown có read-back. Brave có adapter thật và fixture, gói truy cập thật chưa được cung cấp. | Kiểm provider có cấu hình thật, retrieval URL linh hoạt và tổng hợp bằng chứng đáng tin cậy. |
| Memory | Ghim báo cáo theo thao tác riêng và mở lại qua hai tiến trình, không lưu mã export. | Bộ nhớ dự án có tìm kiếm rộng, phục hồi sau crash, dữ liệu đa định dạng. |
| Perception | Scratchpad dùng UIA với đọc lại trong cửa sổ native do Milan sở hữu. | OCR VI/EN, ảnh và phân tích màn hình có quyền. |
| Computer Use | Fixture ghi chú tạm thành công, lượt từ chối và replay chặn. | Resolver xác minh executable tổng quát, điều khiển ứng dụng bên ngoài, hai pilot host cần chủ xác nhận. |
| Mobile Use | Shared local-document IPC qua ARM64 static, SAF và MainActivity compile. | Android thật, AI runtime, picker ảnh/tài liệu và voice trên điện thoại. |
| Autonomous Agent | Phần đọc và yêu cầu picker được điều phối cùng lượt. Kết quả RFC có lịch sử chỉ đọc và tách khỏi quyền lưu. | Runtime bền vững, scheduling, revoke/phục hồi đa ứng dụng, scan liên hoàn và cleanup P3/P4. |
| AI Lab | 126 ca tổng hợp, retrieval nội bộ 100/100, SQuAD độc lập 38/48 có đoạn chứa đáp án tham chiếu. | Benchmark VI độc lập, model-only mới, training dry-run, promotion và kiểm 95% task completion. |

[Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [AI Lab](AI_LAB_ARCHITECTURE.md)

## V15.1 · Planner động trong phạm vi chẩn đoán

Auto hiểu thêm nhóm yêu cầu mô tả máy chậm hoặc gần đầy. Bộ quy tắc VI/EN ở Rust xác định phạm vi trước khi gọi Qwen. Với yêu cầu ghép thêm hiệu ứng hay loại trừ mà parser chưa diễn giải chắc chắn, Milan trả yêu cầu làm rõ. Kế hoạch đọc đã nhận diện rõ tiếp tục theo parser. Model dùng schema và executor hiện có để chọn thứ tự và nhóm đọc từ nguồn đã duyệt. Backend kiểm danh mục, nền tảng, tham số, replay và ngân sách trước khi gọi collector. Mỗi lượt có tối đa ba lần đề xuất trong 48 giây và tối đa sáu bước. Phiên này chưa có đồ thị bền vững hay truyền tham số bất kỳ giữa tool.

Lượt đọc có một ngân sách khôi phục chung. Bước lỗi đọc, thiếu bằng chứng hoặc quá hạn có thể làm mới collector một lần trong deadline. Một batch đề xuất sai có thể yêu cầu model đề xuất lại một lần. Bước còn thiếu xuất hiện trong báo cáo, dữ liệu một phần được giữ và hủy chặn bước tiếp theo. Cảnh báo dung lượng lấy cặp số hợp lệ trên volume có tỷ lệ trống thấp nhất. Một mẫu chỉ cho biết trạng thái lúc đo. Catalog dùng dung lượng do nguồn cài đặt báo và ghi rõ phần ước tính. [Runtime và fault-injection](RUNTIME_ACCEPTANCE.md)

| Trụ cột | Bằng chứng V15.1 | Phần còn mở |
| --- | --- | --- |
| Intelligence | Qwen lập batch đọc thực cho yêu cầu triệu chứng mới. Chat dùng evaluator chung có biên nhận. | Goal động ngoài chẩn đoán, biểu thức từ bài toán nhiều điều kiện, tập đánh giá độc lập. |
| Research | Kiểm lại Wikipedia, Crossref và Abstract RFC trong Tauri bản cuối. | General Web Search, tổng hợp toàn văn, citation mapping và xuất sản phẩm. |
| Memory | Chat nhớ kết quả số trong lịch sử phiên. Hội thoại bền vững đã kiểm ở V15.0. | Trích hồi ngữ cảnh theo mục tiêu, memory dự án, tạo và xuất tài liệu. |
| Perception | Giữ cơ sở UIA và hậu kiểm scratchpad đã có. | OCR, quan sát cửa sổ ngoài fixture và quyền màn hình. |
| Computer Use | Lookup catalog từ V15.0, vạch đường nghiệm thu hai pilot đã duyệt. | Generic resolver định danh executable và hiệu ứng có xác nhận trên host/VM. |
| Mobile Use | Rust ARM64 Android, SAF và compile MainActivity. | Runtime trên thiết bị, inference và quyền perception. |
| Autonomous Agent | Kế hoạch đọc theo scope, giới hạn retry, recovery và hủy. | Grant theo task, kế hoạch bền vững, storage scan liên hoàn và P4. |
| AI Lab | Corpus 26 ca, smoke ba câu mới, sáu lượt model-only và fixture tiêm bằng chứng cũ với Qwen thật. | Đánh giá độc lập, ứng viên mới, training dry-run và tiêu chí promotion. |

### Đo tài nguyên chỉ đọc ngày 2026-12-18

C có tổng 159.894.204.416 byte và mẫu đầu/cuối còn 0 byte. Chỉ đếm các file trực tiếp, bỏ reparse point. Windows Update Download có 5 file với tổng 225.922.142 byte logic. Windows Temp có 19 file với tổng 2.504.280 byte logic. Kích thước logic trong mẫu không cho biết dung lượng Windows có thể thu hồi. Không quét cây dữ liệu cá nhân, không sửa pagefile hoặc dừng ứng dụng. Chủ máy có thể mở **Settings → System → Storage → Cleanup recommendations** và xem riêng từng nhóm Windows báo. [Microsoft Support](https://support.microsoft.com/en-us/windows/experience/storage-filemanagement/free-up-drive-space-in-windows)

Máy Windows build 26200, Intel i5-1340P và Iris Xe. Mẫu trước build có RAM khả dụng 3.534 MiB, commit còn khoảng 3.963 MiB, CPU 21,5% và GPU shared đang dùng khoảng 649 MiB. Đây là mẫu host, chưa có peak theo tiến trình. Một lượt chạy lại bản cuối chỉ còn khoảng 1.908 MiB commit trong mẫu đối chiếu và báo lowMemory theo ngưỡng 2.700 MiB của 1.5B. D dùng cho cache, model, profile và bản dev. Gói cài, tải GGUF và training giữ nguyên gate tài nguyên. [Model-only](MODEL_TOURNAMENT.md)

Ví dụ có thể thử trong Auto là **Máy tôi chạy chậm và gần hết dung lượng, kiểm tra giúp tôi**, **My PC feels sluggish whenever I switch programs. Please investigate.** hoặc **Phân tích CPU và RAM**. Trong Chat thử **8 × 6 − 13** và **Đổi 2.5 km sang m**.

Ngày 2026-12-18. Điểm đối chứng `e44df8672a7575b41f032613723bca3835de31b3` trên Windows. V15.0 kết nối mục tiêu đọc nhiều nguồn với collector, đồ thị phụ thuộc, đối chiếu bằng chứng và kết quả tổng hợp trong Auto. Công việc đưa vào checkpoint theo năng lực đã kiểm thử. [Roadmap](MILAN_AI_MASTER_ROADMAP.md)

## Mục tiêu và đồ thị đọc

`workflow::plan` chia hai kiểu yêu cầu. Các câu như **Phân tích thiết bị** chọn hồ sơ CPU, RAM, dung lượng và kích thước ứng dụng đã cài. Câu chỉ rõ các nguồn như **Phân tích CPU và RAM** hoặc **Kiểm tra RAM, dung lượng còn trống rồi tóm tắt** dùng parser VI/EN hiện có để giới hạn tập adapter. Registry chỉ nhận collector CPU/RAM/ổ đĩa/ứng dụng, pin, mạng hoặc tiến trình. Câu kèm thao tác mở ứng dụng, dọn, xóa hoặc quét thư mục không cấp quyền vào đồ thị.

Đồ thị có một tập bước đọc chung và một bước tổng hợp phụ thuộc kết quả đọc. Các bộ thu chạy tuần tự qua executor hiện tại. Snapshot dùng lại trong cùng lượt cho CPU, RAM và ổ đĩa. Mỗi bằng chứng có số thứ tự trong `taskId`, ID nguồn typed, scope local, timestamp và kết quả đối chiếu. Rust kiểm đúng nguồn, tuổi tối đa 60 giây, payload các dòng có nội dung và biên chỉ đọc. Các bước thất bại hoặc quá cũ vẫn có thể được hiển thị để kiểm tra, nhưng không sinh kết luận. Kết quả partial giữ dữ liệu hợp lệ. Dừng có hiệu lực giữa các bước.

Khi số đo hợp lệ, Auto dùng tín hiệu CPU/RAM 90% và ngưỡng sàng lọc dung lượng trống tối đa 10% cho một volume. Mỗi cảnh báo trỏ lại bước làm bằng chứng. Một mẫu đọc chỉ mô tả thời điểm đó. Kích thước app đọc từ catalog có thể là ước tính do bộ cài báo. Giao diện hiển thị số nguồn đã đối chiếu và các mục cần xem tiếp. Chưa có hàng đợi bền vững, đồ thị hiệu ứng tổng quát, hay suy luận nguyên nhân chậm máy từ một ảnh chụp.

## Nguồn tri thức và ngữ cảnh

Panel Công khai cho chọn Wikipedia, Crossref, hai nguồn cùng lúc hoặc đọc phần tóm tắt RFC từ URL văn bản theo mẫu RFC Editor. Query gửi chỉ theo thao tác bấm nút công khai. Crossref trả metadata, mốc công bố nếu có và DOI chuẩn. RFC Editor được đối chiếu số RFC trong nội dung. Đường truyền WinHTTP chỉ đi tới ba nhóm origin đã cấu hình, không cấp mạng cho model và không đánh giá HTML/JS trong WebView. [Research và giới hạn](WEB_SEARCH_ARCHITECTURE.md)

Hội thoại đã lưu có ID, đổi tên, tìm kiếm, lưu cập nhật, mở lại và xóa. Khi bấm Tiếp tục, Rust đặt lại context đang chạy rồi nạp phần văn bản theo ngân sách cũ. Copy lưu bền vững trong localStorage cùng schema version 2 có đọc schema 1. Vẫn lưu theo ý người dùng. Không khôi phục preview, bằng chứng thiết bị hay receipt khi tiếp tục một hội thoại. [Lưu trữ và quyền riêng tư](MEMORY_AND_PRIVACY.md)

## Computer Use và AI Lab

Auto nhận **Xác minh ứng dụng ...**, đối chiếu tên chính xác với catalog cài đặt, trả phiên bản và nhà phát hành khi có. Tên trùng và metadata thiếu là trạng thái riêng. Đây là bước xác định mục trong catalog. Verified launch, foreground, PID/HWND, UIA và hậu kiểm sau hiệu ứng vẫn dùng gate V11/VM. [Biên Computer Use](COMPUTER_USE_SECURITY.md)

Corpus AI Lab bổ sung 9 ca workflow có danh sách adapter kỳ vọng và negative cases. Validator chuẩn hóa Unicode, dấu, khoảng trắng và dấu toán tử. Ca khác split có shingles gần trùng được đưa vào danh sách review. Đây là tập do cùng nhóm phát triển, phân biệt với dữ liệu độc lập. [AI Lab](AI_LAB_ARCHITECTURE.md)

## Ma trận tám trụ cột

| Trụ cột | Nghiệm thu của checkpoint | Phần cần triển khai và kiểm chứng |
| --- | --- | --- |
| Intelligence | Auto hiểu mục tiêu phân tích thiết bị và chọn các nhóm đọc được nêu rõ. Kiểm trước khi tổng hợp; giữ calculator V14.1. | Mục tiêu mở, suy luận nhân quả, xác minh yêu cầu phức tạp và replan dựa trên lỗi tool. |
| Research | Hai provider cho truy vấn riêng, trích dẫn DOI và đọc Abstract RFC thực. | Tìm web tổng quát có provider được cấu hình, đọc nhiều nguồn toàn văn, tổng hợp và xuất báo cáo. |
| Memory | Kho hội thoại resume, tìm, đổi tên và xóa; lịch sử Chat có ngân sách. | Tùy chọn lưu tự động theo hội thoại, export, kiểm phục hồi sau sự cố, project/task memory. |
| Perception | Giữ bằng chứng UIA của scratchpad V13. | OCR, scope ảnh, grounding và quyền camera/screen phù hợp. |
| Computer Use | Lookup catalog theo tên đã thử với Microsoft Edge. | Xác minh executable, runtime liên ứng dụng và nghiệm thu Notepad/Core Audio theo ADR riêng. |
| Mobile Use | Cùng contract Rust trên ARM64 Android, kiểm static và SAF. | Android vật lý, inference AI, perception và primitive kiểm hậu điều kiện. |
| Autonomous Agent | Bước đọc độc lập và bước tổng hợp phụ thuộc, thu đủ phần có dữ liệu, có trạng thái lỗi và dừng. | Scheduler nhiều loại tool, quyền ủy nhiệm, task durable, replan, cleanup có gate và rollback. |
| AI Lab | Corpus 26 ca với 27 lượt chuẩn hóa; hai Qwen hiện có và đối chứng V14.1/V15. | Tập độc lập, runner ứng viên có ngân sách và pipeline huấn luyện. |

## Tài nguyên và điều kiện nghiệm thu

Windows 11 build 26200, Intel i5-1340P, Iris Xe tích hợp. Mẫu đầu RAM khả dụng 4.397 MiB, commit 4.264 MiB. Mẫu sau 4.751 MiB và 4.317 MiB. Counter GPU Adapter Memory có hai mẫu, usage shared lớn nhất 683,4 MiB ở thời điểm đo. Giá trị này là bộ nhớ dùng chung đang sử dụng; trường AdapterRAM của WMI không làm căn cứ xác định VRAM riêng. Model, runtime, TEMP/TMP, cache build và profile nghiệm thu dùng cấu hình D. Khi làm phép đo sau đã không có tiến trình Milan hay llama-server chạy nền. D còn gần 55,1 GiB, C dao động từ 0 đến khoảng 2,4 MiB. Không có chứng cứ thay đổi cấu hình hệ thống hoặc attribution mới về nguyên nhân đầy C. [Điều tra V14.1](V141_INTELLIGENCE_CHECKPOINT.md)

Hai model đối chứng đã có tài sản trên D. Qwen3.5-2B Q4_K_M khoảng 1,29 GB vẫn là ứng viên cần ưu tiên kiểm tra sau khi được cấp ngân sách và ổ C ổn định, sau đó mới cân nhắc SmolLM3 và Gemma theo mẫu VI/EN. Chưa có dữ liệu để promote ứng viên nào. Training dry-run mức huấn luyện và fine-tuning chưa thực hiện. [Nghiên cứu ứng viên](AI_MODEL_RESEARCH.md) · [Tournament](MODEL_TOURNAMENT.md)

Chủ dự án có thể thử **Phân tích thiết bị**, **Kiểm tra RAM, dung lượng còn trống rồi tóm tắt**, **Xác minh ứng dụng Microsoft Edge**, và mở **Tra cứu nguồn công khai** để chọn mục truy vấn. Muốn thử hiệu ứng thực trên host, dùng gate Notepad/Core Audio hiện có với profile đã được chỉ định, xem đúng đích rồi chủ dự án xác nhận trực tiếp. [ADR host](V11_HOST_ACCEPTANCE_ADR.md)
