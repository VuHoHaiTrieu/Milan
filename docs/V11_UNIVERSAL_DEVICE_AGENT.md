# Milan V11 · Universal Device Agent

Cập nhật 17/12/2026 giờ Việt Nam. V11 mở rộng từ phép đọc và timer app-owned sang một task Windows dùng UI Automation trên cửa sổ ghi chú riêng. Các mốc P0–P7 và Android Foundation tiếp tục chi phối nghiệm thu. [Ma trận V11](UNIVERSAL_CAPABILITY_MATRIX.md) · [Development plan](DEVELOPMENT_PLAN.md)

## Công việc có thể thử

| Yêu cầu | Hành vi |
| --- | --- |
| “Ghi chú tạm: Xin chào Milan” hoặc “Write a scratchpad note: Hello Milan” | Windows hiện đích và văn bản để xác nhận. Sau đó Milan mở cửa sổ ghi chú ở tiến trình riêng, nhập bằng UI Automation, đọc lại, bấm Xác nhận trên cửa sổ và đọc kết quả. Đóng cửa sổ kết thúc ghi chú. |
| “Kiểm tra âm lượng” hoặc “What is the volume?” | Windows đọc endpoint phát đa phương tiện mặc định, trả phần trăm và mute. Android dùng volume index/max và mute của media stream trong adapter. |
| “Kiểm tra RAM và âm lượng” | Trả hai phép đọc riêng với trạng thái và thời điểm thu thập. |
| “Nếu đọc được âm lượng, kiểm tra CPU” | Trợ lý đọc âm lượng trước. Phép đọc CPU chỉ bắt đầu khi nhận dữ liệu dùng được. Câu tiếng Anh tương đương dùng “If the volume reading is available, check CPU”. |
| “Milan có đang ở tiền cảnh không?” | Windows kiểm HWND của chính Milan, tiến trình sở hữu và foreground hiện thời. Chỉ trả kết luận về Milan. |
| “Đặt bộ đếm giờ 5 phút” hoặc “dat bo dem gio 30 giay” | Hiện xác nhận nêu thời lượng chính xác. Đồng ý bắt đầu một timer trong phiên, quan sát thời gian còn lại và trạng thái hết giờ. |
| “Hủy bộ đếm giờ” | Trợ lý chốt ID của timer hiện tại, yêu cầu xác nhận, rồi kiểm lại trước khi hủy. |

Timer dùng đồng hồ đơn điệu trong tiến trình Rust, từ 1 giây đến 24 giờ, tối đa một timer đang chạy. UI lấy mốc đọc lại từ Rust và dừng cập nhật khi Trợ lý ẩn hoặc timer hết hạn. Activity ghi kết quả thao tác theo phiên. Hiệu lực kết thúc khi đóng tiến trình Milan. Báo thức OS, lịch lặp, thông báo nền và khôi phục timer sau restart còn mở.

## Kiến trúc và ranh giới

```mermaid
flowchart LR
  U[Người dùng] --> A[Trợ lý Atlas Core]
  A --> I[Typed Tauri IPC]
  I --> P[Rules hoặc Qwen cục bộ]
  P --> O[Registry đọc và adapter nền tảng]
  O --> R[Quan sát typed và điều kiện]
  R --> O
  P --> T[Preview timer theo phiên]
  U --> C[Xác nhận trên thẻ thao tác]
  C --> E[Backend kiểm ID, TTL và đích]
  E --> V[Timer và đọc lại trạng thái]
  V --> A
  R --> A
```

- `assistant.rs` và `assistant/agent.rs` giữ rule parser, context và planner V10. V11 thêm 2 mục vào danh sách 14 tool quan sát. Planner nhận menu giới hạn. Hành động timer được parser phát dưới dạng preview qua nhánh `assistant/tasks.rs`, ngoài schema đề xuất của model.
- `assistant/evidence.rs` đọc qua `audio.rs` và `desktop_perception.rs`. `get_agent_capability_manifest` kiểm khả dụng hiện thời của bốn hành động mới. Danh sách này chưa bao phủ mọi collector hoặc output OS.
- `assistant/tasks.rs` giữ một preview đang chờ, hết hạn ở 120 giây, tiêu thụ một lần. Từ chối và xóa hội thoại thu hồi preview. Backend loại kế hoạch cũ, kiểm lại ID timer trước khi hủy và đọc lại sau thực thi.
- Điều kiện deterministic V11 đi qua `Gate::SampleAvailable` và dùng trạng thái thực tế của bước nguồn. V10 tiếp tục giữ giới hạn 6 bước, 3 lượt model, 48 giây, context TTL 120 giây, một planner đồng thời và một child llama.cpp. Chuỗi effect đa ứng dụng, quyền nhiều bước, checkpoint bền vững và recovery OS còn mở.
- Native launch V10 cho ứng dụng hoặc Settings bên ngoài Milan vẫn hiển thị preview qua adapter. Menu model tiếp tục giới hạn ở công cụ đọc. [Threat model Computer Use](COMPUTER_USE_SECURITY.md)

Continuation bổ sung `milan.scratchpad.write` vào action registry và dùng chung sổ phê duyệt với timer. Mã xác nhận tiêu thụ một lần. Văn bản được lấy trực tiếp từ yêu cầu, giới hạn một dòng và giữ nguyên trong plan. Worker chốt chính EXE đang chạy làm đích mở, khớp cửa sổ và control trước hiệu lực, rồi đọc lại trước và sau bước xác nhận. UI hiển thị phạm vi, văn bản, nút Dừng và kết quả đã kiểm chứng hoặc một phần. Route ghi chú dùng rules có kiểu. Qwen tiếp tục chỉ nhận menu quan sát. [Phạm vi nghiệm thu đã được chọn](V11_HOST_ACCEPTANCE_ADR.md)

## Drive D

Windows có tuỳ chọn `MILAN_PROFILE_ROOT` theo tiến trình hoặc một dòng đường dẫn tuyệt đối trong `%LOCALAPPDATA%\Milan\profile-root.txt`. Thư mục đó phải có hai thư mục cục bộ sẵn có `webview` và `storage`. `Start-Milan.ps1` đặt root trên D. Host có tệp `D:\MilanTools\milan-data\require-drive-d` hoặc biến `MILAN_REQUIRE_DRIVE_D=1` dùng cùng quy tắc cho EXE trực tiếp. Khi bật, Milan yêu cầu EXE và hồ sơ trên D, ưu tiên hồ sơ D trước cấu hình AppData và đặt TEMP/TMP thành `D:\MilanTools\temp`. Đường dẫn không an toàn hoặc override WebView xung đột làm startup dừng. Cài đặt Windows thông thường có thể dùng profile Tauri mặc định. Runtime ghim thư mục và truyền UDF tuyệt đối vào WebView trước khi tạo cửa sổ. Dữ liệu cũ vẫn thuộc profile cũ. [Tauri WebviewWindowBuilder](https://docs.rs/tauri/2.13.0/tauri/webview/struct.WebviewWindowBuilder.html#method.data_directory)

## Workstreams

| Nhóm | Checkpoint và gate kế tiếp |
| --- | --- |
| W01 Universal registry | 14 tool quan sát và manifest động phạm vi V11. Tiếp theo đưa input/output, scope, readback và recovery từng adapter vào hợp đồng dùng chung khi capability mới có thể thực thi. |
| W02 Delegation | Preview timer với TTL, ràng buộc cửa sổ và đích, replay/revoke tests. Chưa có grant nhiều ứng dụng hay rule durable. |
| W03–W04 Windows app/computer use | Foreground observation của Milan. Windows native app activation vẫn preview. Dùng VM có snapshot để phát triển identity được thiết bị xác nhận, một lần kích hoạt rồi semantic UIA trên app thử đã được cấp. |
| W05 System | Volume read native Windows/Android. Write âm lượng, read-back, restore, độ sáng, Wi-Fi và Bluetooth cần adapter effect, quyền và fixture phù hợp. |
| W06 Time | Timer theo phiên. Tiếp theo reminder app-owned có trường thời gian có kiểu, UI sửa/hủy và audit; scheduler nền cần platform review. |
| W07 Files | Giữ Windows/SAF scan và duplicate consent. Tiếp theo tìm metadata toàn phạm vi với quota. Tách thao tác ghi fixture khỏi gate P3/P4. |
| W08 Integrations | Browser, editor, calendar và messaging chờ API chính thức hoặc user-mediated integration phù hợp từng app. |
| W09–W10 Android | AudioManager đã thêm vào bridge. Bắt đầu bằng runtime AudioManager/SAF trên thiết bị, sau đó Intent có phạm vi và kết quả rõ. [Mobile feasibility](MOBILE_USE_FEASIBILITY.md) |
| W11–W12 Replanning và automation | Cặp đọc với điều kiện typed đã nối IPC. Giữ automation theo phiên hiện hành. Trigger theo lịch/ecosystem ngoài tiến trình cần review quyền và lifecycle. |
| W13 Assistant UX | Composer VI/EN, thẻ xác nhận, đồng hồ, kết quả, trạng thái lỗi, Activity theo phiên. Giữ Atlas Core. |
| W14 Voice | Phương án push-to-talk local và benchmark riêng trước khi xin quyền microphone hoặc tải model. |
| W15 Drive D | Điều hướng profile native có opt-in. Nghiệm thu installer và đo I/O sau khi có VM. |
| W16–W18 Security, evidence, packaging | Kiểm replay, expire, target drift, bounded condition, regression và artifacts theo SHA. Nghiệm thu các hiệu ứng OS, installer, Android vật lý và publication cần quyền riêng. |

### Đánh giá

Tập [development](../src-tauri/src/assistant/agent/v11_development.json) và [validation](../src-tauri/src/assistant/agent/v11_validation.json) dùng prompt tổng hợp VI/EN, tiếng Việt không dấu, chuỗi điều kiện, thiếu quyền, mơ hồ và injection. Chấm tool IDs theo thứ tự, trạng thái, số giây trong preview, bước phụ thuộc, và timer chưa đổi khi chưa phê duyệt. Hai tập do cùng sprint tạo. Held-out V11 độc lập cần một tập do người chấm khác khóa trước khi chạy. Không sửa corpus held-out V10.

### Evidence theo SHA

Số chấm và bằng chứng native, SHA, artifact và CI được ghi ở [Project status](PROJECT_STATUS.md).
