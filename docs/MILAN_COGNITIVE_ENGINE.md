# Milan Cognitive Engine · checkpoint V15.0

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
