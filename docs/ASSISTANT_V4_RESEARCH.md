# Nghiên cứu Trợ lý Milan V4

Rà soát tài liệu ngày 2026-12-13. Lựa chọn hiện tại là bộ quy tắc VI/EN trong Rust. Interface `IntentProvider` chỉ trả danh sách action IDs đã định kiểu. Registry, policy và bộ thu thực thi độc lập với parser.

| Phương án | Khả năng và chi phí | Quyết định |
| --- | --- | --- |
| Quy tắc xác định | Đọc toàn cụm tiếng Việt/Anh, chấp nhận biến thể không dấu cho các alias đã liệt kê. Offline trên Windows và Android. Không có file model hay bước nạp inference. Độ bao phủ bị giới hạn bởi alias và có thể kiểm thử trực tiếp. | Chọn cho luồng mặc định. |
| Classifier nhỏ hoặc hybrid | Một classifier trên câu tiếng Việt có thể tăng độ bao phủ. Cần tập đánh giá VI/EN có mẫu mơ hồ, sai chính tả và yêu cầu rủi ro. Dùng score để hỏi lại. Ánh xạ kết quả về enum, kiểm tra độc lập bằng policy. | Ứng viên thử nghiệm khi có corpus và benchmark được duyệt. |
| ONNX Runtime | Runtime hỗ trợ triển khai đa nền tảng. Hiệu năng tùy model, execution provider và thiết bị. Bản build tối giản và quantization có thể giảm kích thước. Phải kiểm tra license của runtime và từng model độc lập, đo AAR, RAM, latency và năng lượng. | Chưa thêm runtime. [Tài liệu ONNX Runtime Mobile](https://onnxruntime.ai/docs/tutorials/mobile/) |
| llama.cpp | Inference cục bộ với các backend phần cứng và nhiều mức lượng tử hóa. RAM thực phụ thuộc trọng số, context và backend. Cần benchmark VI/EN, xác nhận giấy phép từng checkpoint và chi phí nạp model trên Windows/Android. | Chưa tải model. [llama.cpp](https://github.com/ggml-org/llama.cpp) |
| Gemini Nano qua Android AICore | Suy luận trên thiết bị thích hợp. Tính khả dụng phụ thuộc thiết bị và API. Cần kiểm chứng ma trận model và ngôn ngữ trên máy mục tiêu, cụ thể là độ chính xác tiếng Việt và mức tiêu hao pin khi chạy ngoại tuyến. | Chưa tích hợp. [Android Developers](https://developer.android.com/ai/gemini-nano) |

Chưa chạy benchmark inference. Hồ sơ đánh giá tiếp theo cần version và license cụ thể, bytes của model và runtime, latency cold/warm, peak RAM, CPU/GPU, điện năng và độ chính xác theo nhóm intent. Hành động có hiệu lực luôn cần đối chiếu registry kể cả khi thay provider.

## Nguyên tắc sản phẩm và adapter

- Task Manager và Process Explorer nhóm bằng chứng theo loại tài nguyên và cho phép đi sâu tới tiến trình. Milan áp dụng cách chuyển từ quan sát top RAM tới Resources, giữ tập quan sát có giới hạn. [Microsoft Support](https://support.microsoft.com/en-us/windows/experience/system-configuration-tools-in-windows) · [Sysinternals Process Explorer](https://learn.microsoft.com/sysinternals/downloads/process-explorer)
- Microsoft PC Manager và Samsung Device Care gom trạng thái và công cụ vào một điểm vào. Milan giữ Overview là bản tóm tắt và bổ sung Trợ lý cho các yêu cầu nhiều bước. [Microsoft PC Manager](https://pcmanager.microsoft.com/en-us) · [Samsung Device Care](https://www.samsung.com/ae/support/mobile-devices/what-is-the-device-care-feature-in-galaxy-smartphones/)
- Files by Google phân tách đề xuất theo loại dữ liệu. SD Maid SE ghi rõ công cụ có phạm vi riêng. Milan hiển thị nhóm trùng metadata sau quét được cấp scope và giữ nguyên gate xác minh nội dung. [Files by Google](https://support.google.com/files/answer/9764075) · [SD Maid SE](https://github.com/d4rken-org/sdmaid-se)
- Windows có API mở URI cài đặt và API khởi chạy hợp lệ. Trước tích hợp cần danh sách đích cố định và quy tắc định danh ứng dụng rõ ràng. Android Intent có thể cần Activity xử lý và package visibility giới hạn inventory. SAF yêu cầu chọn scope qua UI và xác minh grant khi dùng. [Windows Settings](https://learn.microsoft.com/en-us/windows/apps/develop/launch/launch-settings) · [Windows app launch](https://learn.microsoft.com/en-us/windows/win32/shell/launch) · [Android common intents](https://developer.android.com/guide/components/intents-common) · [Package visibility](https://developer.android.com/training/package-visibility) · [SAF](https://developer.android.com/training/data-storage/shared/documents-files)
- WorkManager có thể lưu lịch qua khởi động lại. Milan hiện đánh giá tín hiệu khi người dùng yêu cầu. Lịch chạy bền vững cần approval Phase 7 và kiểm tra pin/lifecycle riêng. [Android task scheduling](https://developer.android.com/develop/background-work/background-tasks/persistent)

## Nghiệm thu cần môi trường cô lập

- Windows 11 VM có snapshot sạch. Ghi build OS, SHA của MSI/NSIS và kiểu cài đặt. Test từng bộ cài trong snapshot riêng. Cài mới, khởi chạy file đã cài, đổi VI/EN và theme, tạo một lịch sử aggregate từ fixture. Nâng cấp từ bản đã xác minh, kiểm tra giữ dữ liệu và phiên bản. Gỡ app, so lại dữ liệu fixture và dữ liệu ngoài phạm vi. Hoàn nguyên snapshot giữa các lượt.
- Android ARM64 được phép. Xác minh SHA, chứng chỉ, package và ABI của APK trước cài. Chạy VI/EN, đổi theme, đưa app nền/tiền cảnh, kiểm tra process unsupported và application visibility partial. Tạo thư mục fixture. Mở SAF, hủy picker, cấp read grant, quét và hủy, thu hồi quyền bằng cơ chế hệ thống và yêu cầu đọc lại. Kiểm tra safe area và TalkBack trên thiết bị thử.
- Phase 4. Reviewer độc lập kiểm tra rule provenance, scope và handle identity, hard link, thay target, ghi journal trước thao tác, khả năng hồi phục sau crash, cross-volume, no-overwrite, disk full và thu hồi quyền. Chỉ đánh giá mô phỏng hoặc fixture VM cho đến khi có phê duyệt riêng.
