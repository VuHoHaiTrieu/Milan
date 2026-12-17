# Roadmap AI First V14–V20

V15.0 tiếp tục theo đồ thị read-only và biên nhận. Tra cứu hai provider công khai, đọc RFC, quản lý và tiếp tục hội thoại đã được nối với UI. General Web Search, tool orchestration có hiệu ứng và model ứng viên được theo dõi riêng ở [Cognitive Engine V15](MILAN_COGNITIVE_ENGINE.md).

Checkpoint mã `8820c1cd4519fed519e448dba4921be71855e72b`. Trạng thái triển khai, kiểm định và gate cho tám trụ cột được nối với bằng chứng bên dưới. [Trạng thái dự án](PROJECT_STATUS.md)

| Trụ cột | Bằng chứng hiện có | Cổng nghiệm thu kế tiếp |
| --- | --- | --- |
| Intelligence | Chat streaming, provider contract, Auto VI/EN, kết quả đọc có mốc đo, benchmark 2 model | Đánh giá ứng viên 2B/4B, ca held-out, chất lượng suy luận, nhiều lượt và stop/retry |
| Research | Tra cứu Wikipedia Windows với query công khai gửi riêng, nguồn theo ID | Provider tìm web tổng quát, retrieval và citation verification, tổng hợp đa nguồn, Knowledge/RAG |
| Memory | Ngữ cảnh Chat giới hạn trong phiên, bản text local chỉ lưu thủ công | Tên/pin/tìm/xuất/khôi phục hội thoại, migration, retention thực, memory theo scope và provenance |
| Perception | UIA và read-back app-owned V13 | Ảnh/tài liệu/âm thanh có phạm vi, model đa phương thức, benchmark grounding |
| Computer Use | Hai Qwen chọn bước và hậu kiểm scratchpad Windows V13 | Đích bên thứ ba trong VM có phê duyệt, kiểm quyền và hậu kiểm độc lập, vòng đời bộ cài |
| Mobile Use | Tauri Android arm64 static, SAF fixture, adapters phạm vi hẹp | Thiết bị thật, gác cửa hệ điều hành, permission-grant/deny và local AI mobile |
| Autonomous Agent | Typed planner Device, policy/preview, core receipts và trạng thái cancel; Auto trả bằng chứng cho read | Task lifecycle chung, recovery, kiểm mục tiêu thật và phê duyệt từng thao tác |
| AI Lab | Corpus phát triển, validator CI, runner Windows đối chiếu bằng EXE ghim SHA | Held-out độc lập, thêm bộ tool/perception/mobile, đo hiệu năng, promotion, training thử khi đủ tài nguyên |

Trình tự các mốc theo chỉ thị. V14 làm nền hội thoại và đo kiểm. V15 phát triển Research/Memory. V16 ưu tiên lifecycle Agent và verification. V17 mở rộng Perception/Computer Use sau gate. V18 ưu tiên nghiệm thu Android và Voice. V19 bổ sung training/promotion. V20 chỉ xét khi mỗi trụ cột có tác vụ thực tế được xác minh. [Benchmark](MODEL_TOURNAMENT.md) · [Kiểm toán AI](AI_TECHNICAL_AUDIT.md) · [Nghiệm thu V13](V13_HANDOFF.md)
