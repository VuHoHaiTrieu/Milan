# Nhật ký quyết định (ADR)

### Dùng chung lõi agent giữa Tauri và runtime độc lập

`milan-agent-core` chứa planner giới hạn, bảng năng lực dữ liệu, đọc tài liệu, đối soát XLSX và mã hóa Office. Windows Tauri gọi lõi trong worker hiện có. Binary `milan-agent` nhận một hợp đồng JSON phiên bản 1 qua stdin và trả quan sát, biên nhận, artifact trong bộ nhớ qua stdout. Linux biên dịch package này riêng. Quyền chọn và tạo tệp mới thuộc Tauri, dùng lại báo cáo có hạn, hộp thoại hệ điều hành và bộ ghi có đọc lại. Mỗi nhiệm vụ dùng các nguồn và cột người dùng đã đưa vào phạm vi. [Hồ sơ nghiệm thu](RUNTIME_ACCEPTANCE.md)

### Tách tiến trình kiểm thử khỏi token chạy Milan

Runner giữ Node cho oracle hiện có. Broker tạo EXE trong trạng thái tạm dừng bằng token giới hạn, xác minh token của chính tiến trình và cùng session trước khi cho EXE chạy. Oracle tiếp tục kiểm tiến trình WebView sở hữu listener loopback, trang `tauri.localhost` và IPC. Broker giữ handle của EXE thử để dừng đúng tiến trình. [Thiết kế và kết quả](RUNTIME_ACCEPTANCE.md)

### Đối soát bảng tính theo hợp đồng cột

Hai hoặc ba XLSX do người dùng chọn được đọc cục bộ theo cột khóa và cột giá trị. Bộ đối soát duyệt hợp khóa, phân biệt thiếu hàng, thiếu giá trị và sai khác, rồi chuẩn bị workbook. Calamine đọc worksheet theo dòng. XLSX dùng chung bộ đóng gói Office, phiên xem trước có hạn và cổng tạo tệp mới đã hậu kiểm. Nội dung nguồn giữ kiểu khi so sánh. Tệp xuất ghi giá trị và kiểu dưới dạng inline text. [Mã đối soát](../src-tauri/src/workbook_reconciliation.rs)

### Tra cứu · Điều kiện hoàn thành theo danh mục

Tra cứu có thể yêu cầu ba bản ghi chứa kết quả từ cả Wikipedia và Crossref. Điều kiện này đi từ giao diện đến backend qua một giá trị typed. Planner duyệt ngân sách và trạng thái từng danh mục, rồi loại các bước không còn đường đạt mục tiêu. Backend xác minh từng bản ghi trước khi tính vào kết quả và chỉ chuẩn bị xuất Markdown khi đủ điều kiện. Bộ chọn theo tiêu chí tác vụ dùng cùng menu khả thi, quyền gửi mạng và giới hạn như model. Giao diện mặc định dùng bộ chọn này để chạy khi máy thiếu RAM cho model. [Thiết kế](GENERAL_COMPUTER_INTELLIGENCE.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

### Phân tầng giải nghĩa và xác minh đích

Giữ cấu trúc Auto hiện tại. Windows chỉ đưa tên hai cửa sổ đã chọn và các diễn giải typed có thể có vào bước model, rồi dùng cùng bộ lập kế hoạch để gắn nguồn vào quan sát đã xác minh. Tra cứu công khai dùng planner để loại đường không khả thi trong ngân sách hiện hành. Model xếp hạng các bước còn lại. Không thêm adapter hệ điều hành hay quyền cho model. [Kiểm toán và nghiên cứu](GENERAL_COMPUTER_INTELLIGENCE.md)

### Auto · Nối bộ lọc typed với scanner hiện có

Biên dịch các điều kiện tìm tệp độc lập thành `Query` dùng chung. Khi không đọc được một điều kiện, yêu cầu làm rõ cả mục tiêu. UI chỉ chuyển thông số lọc trong phiên để người dùng chọn thư mục rồi chạy; scanner vẫn kiểm phạm vi và giữ bằng chứng tìm kiếm. Prompt desktop rút gọn được giữ ở fixture A/B vì độ chính xác của model giảm. Bản sản phẩm dùng prompt đã qua đối chiếu. [Kiến trúc](GENERAL_COMPUTER_INTELLIGENCE.md) · [Benchmark](AUTONOMOUS_AGENT_BENCHMARK.md)


### Auto · Suy luận từ trạng thái và registry hiện hành

Mục tiêu hai nguồn VI/EN chuyển thành hai ràng buộc cửa sổ có thứ tự cùng vai trò, trạng thái UIA và đích nháp. Suy luận xác định đi trước khởi động model khi mục tiêu phân giải được. Mỗi bước lấy menu mới từ registry và loại nguồn khi không còn khớp. Backend dùng cùng cổng đọc lại, thẻ xác nhận và hậu kiểm. Đây là quyết định áp dụng trong lớp nhiệm vụ hiện có. Chủ dự án đã duyệt phạm vi pilot quyền theo nhiệm vụ với gate trước khi bật. Pilot chỉ được biên dịch trong bộ test Windows. [Kiểm toán](GENERAL_COMPUTER_INTELLIGENCE.md)

### Auto · Ghép bằng chứng từ nhiều cửa sổ

Registry soạn nháp dùng chung cho đích Milan và Notepad. Model chọn một nhãn đã đọc hoặc thu thập tối đa hai nhãn trước khi chọn đích. Rust tự nối dữ liệu nguyên văn, kiểm giới hạn và lưu phiên bản của UIA. Khi phiên bản thay đổi, toàn bộ nhãn của phiên cũ bị loại. Task Registry hiện giữ quyền ghi. Thiết kế quyền theo nhiệm vụ và hồ sơ Notepad bổ sung ở trạng thái đề xuất. [Kiểm toán năng lực](GENERAL_COMPUTER_INTELLIGENCE.md)

### Auto · Chuyển nhãn UIA sang tài liệu mới

Mở rộng menu theo quan sát và Task Registry bằng lựa chọn đích Notepad đã có hồ sơ định danh. Dùng chung readback `WM_GETTEXT` có kiểm PID và HWND con cho Notepad và Scratchpad. Adapter xác minh một dòng trong bộ nhớ. Lưu TXT dùng lại quyền hộp thoại native, tạo mới và hậu kiểm báo cáo. Luồng giữ hai thời điểm consent và không gửi đường dẫn tệp vào planner. [Chính sách](AI_ACTION_POLICY.md) · [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

### Agent desktop · Danh mục công cụ từ quan sát và biên nhận

Vòng desktop và ca ứng dụng thử dùng cùng `Runtime::select_tool` để đóng menu theo trạng thái trước khi gọi planner. UIA giữ thông tin đích và adapter giữ tiền/hậu điều kiện. Trong sản phẩm, model có thể chuyển một nhãn đã xác minh sang bước duyệt Ghi chú tạm với Task Registry hiện có. Trong phép đo Win32 cô lập, runtime dùng hai GGUF đã ghim và bộ chọn xác định trên cùng nhiệm vụ, luôn chấm đầu ra bằng Win32 và byte tệp ngoài câu trả lời của model. [Biên quyền](AI_ACTION_POLICY.md) · [Hồ sơ đo](AUTONOMOUS_AGENT_BENCHMARK.md)

### Trợ lý · Bản nháp và hiệu ứng lưu có hậu kiểm

Trạng thái bản nháp tách khỏi quyền tác động. Hộp thoại OS là điểm chọn đích tin cậy cho adapter tạo tệp mới. Quyền dùng một lần nối đích đó với bản nháp duy nhất và adapter kiểm Stop, thời hạn và hậu điều kiện trước khi trả biên nhận. Desktop đọc dự phòng dùng cửa sổ đã chọn và dữ liệu UIA, còn phép đổi trạng thái trên cửa sổ của tiến trình thử chỉ tham gia bộ kiểm contract và tích hợp. [Phạm vi](AI_ACTION_POLICY.md)

### Windows · Dự trữ dung lượng và hủy cây tiến trình phát triển

Runner kiểm ngưỡng C/D theo loại tác vụ, đưa worker chờ vào Windows Job Object riêng rồi mới chuyển lệnh, và để worker xác minh môi trường thừa kế. Khi phát hiện dưới mức dự trữ, runner đóng job của chính tác vụ. Cơ chế này chỉ áp dụng cho runner phát triển trên D. Việc kiểm cấu hình D và lấy mẫu volume cung cấp bảo vệ trước và trong tác vụ. Nguồn ghi Windows ở ngoài job cần bằng chứng hệ thống riêng. [Quy trình trên D](DRIVE_D_DEVELOPMENT.md)

### Windows · Guard dung lượng phát triển và vòng quan sát khi đích biến mất

Môi trường phát triển dưới D được xác minh trước khi gọi package manager hoặc compiler. Runner giữ cấu hình theo tiến trình, thu số đo trước, giữa và sau tác vụ, và giữ biên nhận trên D. Loại cảnh báo dung lượng ảnh hưởng bước kế tiếp trong chuỗi kiểm. Trong Agent desktop, mất một HWND trong scope làm hủy bằng chứng của đúng số thứ tự cửa sổ. Model tiếp tục với menu cửa sổ khả dụng. Luồng hậu kiểm chỉ phát hành báo cáo đã xác minh khi scope đầy đủ. [Drive D](DRIVE_D_DEVELOPMENT.md) · [Trạng thái G0–G9](PROJECT_STATUS.md)

### Auto · Menu công cụ theo phạm vi do người dùng cấp

Giữ `9ee05c6` làm checkpoint. Tái sử dụng llama.cpp và native UIA. Runtime kiểm deadline, Stop và chỉ số tool, còn adapter kiểm quyền đích và hậu điều kiện. Auto có thể đề xuất scope cửa sổ ngay trong hội thoại. Việc gửi mục tiêu cùng lựa chọn cửa sổ mở scope UIA chỉ đọc một lần. [Kiến trúc và đối chiếu công nghệ](UNIVERSAL_AGENT_ARCHITECTURE.md)

### Research · Vòng lặp dùng phạm vi mạng đã duyệt

Tái sử dụng worker, lease của model local, nguồn HTTPS và bộ xuất tệp mới của Research. Agent nhận kết quả sau từng truy vấn và lựa chọn một bước typed. Backend kiểm nguồn, giới hạn thời gian, số lượt và revocation. Phase của lượt còn trong profile khi khởi động lại. Phạm vi mạng và quyền ghi tệp đều cần thao tác riêng của người dùng. [Chính sách bảo mật](../SECURITY.md)

### Windows · Bằng chứng nhận diện và snapshot thực thi

`PinnedExecutable` mở tệp qua đường dẫn cục bộ đã ghim, đọc đường dẫn chuẩn và file ID từ handle. App Paths có thể bổ sung phiên bản và kết quả Authenticode cục bộ. Luồng khám phá trả bằng chứng, không cấp quyền mở ứng dụng. Snapshot dùng lúc thực thi gắn với đường dẫn chuẩn, ID thư mục, ID tệp và SHA-256 của toàn bộ ảnh thực thi. Pilot Notepad giữ đúng digest do chủ dự án duyệt. Explorer vẫn kiểm tiến trình desktop shell và cửa sổ tệp tiền cảnh. [ADR host](V11_HOST_ACCEPTANCE_ADR.md) · [WinVerifyTrust](https://learn.microsoft.com/en-us/windows/win32/api/wintrust/nf-wintrust-winverifytrust)

### Auto · Lập kế hoạch đọc khi quy tắc chưa xác định được intent

Auto có thể đưa yêu cầu chưa khớp quy tắc qua `ModelRun` hiện có. Backend giới hạn danh mục suy luận mới vào CPU, RAM, pin và dung lượng được đề cập. Model chọn giải thích, làm rõ hoặc đề xuất một phép đọc đã được chào. Bằng chứng từ phép đọc trở lại vòng lập kế hoạch. Các đường có quyền riêng tiếp tục dùng registry và xác nhận hiện có.

### Research · Xuất Word từ báo cáo đã chuẩn bị

DOCX dùng WordprocessingML tối thiểu bên trong gói ZIP lưu nguyên văn. Windows dùng `zip` MIT ở phiên bản ghim, tắt tính năng mặc định, với ba tên phần cố định. Dùng lại quyền chọn tệp, giới hạn dữ liệu và hậu kiểm của luồng Markdown. Định dạng là một tham số có kiểu và không yêu cầu ứng dụng Office. [Open XML](https://learn.microsoft.com/en-us/office/open-xml/general/how-to-create-a-package) · [zip 9.10.0](https://docs.rs/crate/zip/9.10.0)

### Computer Intelligence · Finder UIA dùng chung

Scratchpad và pilot Notepad dùng cây Control View đã gắn với HWND và PID, selector kiểu control cùng định danh ngữ nghĩa. Giữ độ sâu cũ cho hai adapter. Fixture riêng kiểm nhóm lồng và ngữ cảnh sai. Marker quyền và giới hạn hiệu ứng giữ theo các ADR host đã duyệt. [Nghiên cứu công nghệ](COMPUTER_INTELLIGENCE_TECH.md) · [Bảo mật](../SECURITY.md)

### Computer Agent · Định danh File Explorer

Adapter Explorer tái dùng thẻ quyền một lần và receipt điều hướng của Windows. Định danh Win32 dựa vào đường dẫn hệ điều hành, desktop shell và file ID. Explorer có thể chuyển tiếp yêu cầu sang tiến trình đang chạy, nên hậu kiểm dùng cửa sổ file tiền cảnh cùng image. Thư mục đích và thao tác bên trong ứng dụng thuộc các phạm vi tách biệt. [Chính sách bảo mật](../SECURITY.md)

### Computer Agent · Adapter điều hướng Windows

Ghi chú triển khai trong kiến trúc typed IPC và policy hiện có. Auto và Device chia sẻ policy cho điều hướng và tái dùng task preview dùng một lần. Backend giữ định danh đích, hủy trước dispatch nếu mất foreground hoặc scope hết hiệu lực, rồi xác minh cửa sổ tách khỏi kết quả yêu cầu Windows. Kế hoạch fixture được kiểm độc lập với Đăng ký ứng dụng, UIA và các gate nghiệm thu hiệu ứng host. Phạm vi session grant và chuỗi đa ứng dụng vẫn cần thiết kế và duyệt riêng. [Nghiệm thu](RUNTIME_ACCEPTANCE.md) · [ADR host](V11_HOST_ACCEPTANCE_ADR.md)

### V17–V19. Đọc đăng ký Windows, nhận dạng ảnh và tiếp tục đối chiếu RFC

Thực hiện trong phạm vi đọc đã giao cho V17–V20+. AppsFolder cung cấp tên quan sát và định danh đăng ký. AppInfo đối chiếu danh tính gói theo AUMID. Mục Win32 trong danh mục cài đặt được đánh dấu theo nguồn và mức xác minh. OCR dùng WinRT với pixel xám từ PNG được chọn, giữ cùng worker hủy của Assistant và dùng bộ truy xuất trích đoạn hiện có. Checkpoint RFC gồm một câu hỏi và hai URL thuộc allowlist. Người dùng chọn lưu trên thiết bị và tự tiếp tục sau khi mở Milan. Kết quả lưu giữ bằng chứng, thời điểm đọc và loại mã quyền xuất báo cáo. [Chính sách bảo mật](../SECURITY.md)

### V16. Đọc tài liệu trong phạm vi chọn và xuất báo cáo đã xác minh

Assistant dùng chung worker có hủy cho RFC và tệp TXT/Markdown được chọn. Bộ truy xuất lexical gắn trích đoạn với số dòng và nguồn. Backend lưu một snapshot Markdown tạm, rồi yêu cầu hộp thoại đích để tạo file mới và xác minh trên handle. Kho ghim local chỉ giữ bản đọc và bỏ quyền xuất. Auto đưa lựa chọn thư mục vào kết quả Storage mà không tạo scope. [Nghiệm thu](RUNTIME_ACCEPTANCE.md)

Tất cả mục dưới đây là đề xuất chờ chủ dự án duyệt.
| ID | Quyết định | Lý do / đánh đổi |
|---|---|---|
| ADR-001 | Tauri 2/Rust/React | Native hiệu năng tốt; Rust khó hơn, cần MSVC/WebView2 |
| ADR-002 | Modular monolith | Ít vận hành; cần kỷ luật module |
| ADR-003 | Windows-first | Khả năng hệ thống tốt; mobile không parity |
| ADR-004 | Local-first, SQLite khi cần | Không server; không đồng bộ mặc định |
| ADR-005 | Typed actions + policy | Giảm quyền AI; hạn chế lệnh tự do |
| ADR-006 | Recoverable cleanup | An toàn hơn; không luôn giải phóng dung lượng |
| ADR-007 | Apache-2.0 đề xuất | Permissive; cần duyệt license và notices |
Mỗi ADR mới: ID, date, status, context, alternatives, decision, consequences, security/cost, approval. Không sửa lịch sử để che thay đổi; supersede ADR cũ.


## Bổ sung v0.2
- ADR-008 (confirmed requirement): tên Milan, website công khai GitHub Pages.
- ADR-009 (proposed implementation): website/ HTML/CSS/JS tĩnh, Pages Actions, Releases cho binary; tách native boundary. Không cần hosting riêng; cần chủ dự án duyệt trước triển khai/publish.

- ADR-010 (confirmed Android Foundation boundary, 2026-12-09): giữ React/TypeScript, typed IPC và shared metric DTO; đưa platform-specific diagnostics vào adapter theo target. Windows DXGI dependency chỉ khai báo trong `target.'cfg(windows)'.dependencies`; Android không phụ thuộc DXGI và dùng capability/API phù hợp với sandbox. Android storage ngoài app-owned chỉ được mở rộng qua Storage Access Framework trong task riêng, không mặc định có quyền quét toàn hệ thống.
- ADR-011 (confirmed mobile-first product direction, 2026-12-09): Android là nền tảng ưu tiên; Windows tiếp tục được bảo toàn; iOS/Linux/macOS chỉ triển khai theo capability và gate riêng. Android Foundation dùng cùng typed IPC/domain boundary nhưng giữ adapter và permission theo sandbox từng nền tảng. APK debug/release thử nghiệm không được coi là runtime đạt trước khi kiểm thử trên thiết bị thật hoặc emulator được phê duyệt.
- ADR-012 (implementation, 2026-12-10): Phase 2 storage scanning uses opaque backend-created scopes and a read-only job lifecycle. The Windows adapter uses the standard library with canonical scope validation, no link following, bounded top-N/error retention and cooperative cancellation. Android filesystem paths are rejected at this boundary; Android storage must use a separate SAF/ContentResolver adapter and must not request broad storage access. This preserves the platform permission boundary and avoids a generic filesystem IPC.
- ADR-013 (implementation, 2026-12-10): The Android storage adapter uses `ACTION_OPEN_DOCUMENT_TREE`, persisted read-only URI permission, and `ContentResolver`/`DocumentsContract` metadata traversal. The URI remains opaque to the frontend and is never converted to a filesystem path. Cancellation is cooperative between provider operations; runtime/provider compatibility remains subject to physical-device or emulator acceptance.

### Implementation verification note — 2026-12-10

This note does not change the approved architecture. Review of commit `33d73520afc76f116fcebfb4f7f8ce3859898318` found that ADR-012's bounded-memory/no-link-following description is not sufficient evidence of the implemented guarantees: top-N is truncated only after accumulation, pending work/jobs have no explicit limits, and Windows traversal lacks handle-based identity/race protection. ADR-013 describes APIs used, not verified picker cancellation, permission restoration/revocation, or runtime acceptance. These implementation gaps remain open and are detailed in the latest `PROJECT_STATUS.md` acceptance review. No policy or acceptance criterion is weakened by this correction.

### Phase 3 read-only implementation note — 2026-12-10

The accelerated track adds a dependency-free Rust policy boundary and typed Tauri commands for catalog, metadata-only discovery, immutable preview, one-time approval validation and bounded local audit events. The catalog defaults to deny and no command executes filesystem mutation. Candidate provenance is intentionally unavailable until a separately reviewed app-owned rule contract exists. This note does not change Phase 2 acceptance or authorize Phase 4.

### Remediation implementation note — 2026-12-10

The earlier review is retained as baseline evidence. The working tree now implements explicit resource quotas, streaming bounded top-N, per-job cancellation, structured relative-path issues, typed picker outcomes and observable progress. Windows uses local-drive, no-reparse handles with ancestor pinning, root identity revalidation and restrictive sharing; this is not a filesystem snapshot or proof against every TOCTOU/privileged attack. Android uses a metadata-only provider seam tested on the JVM; real persisted-grant/picker/provider integration remains unverified. `EXTRA_LOCAL_ONLY` is a picker request, not a guarantee that third-party providers never use the network. No framework, permission expansion, phase gate or approved architecture is changed. Exact limits, test failures and remaining acceptance requirements are in the latest PROJECT_STATUS remediation section; no new ADR approval is implied.

### Unified intelligence implementation note — 2026-12-13

The typed `HealthAssessment` and `DiagnosticReport` contracts aggregate existing local adapters into bounded summaries and deterministic recommendations. Unavailable metrics remain explicit, incomplete storage is not summed, and sensitive process/application detail is excluded. This is an implementation note, not a new approved ADR: it adds no permission, persistence, dependency, mutation executor or runtime-parity claim.

Recommendation refinement in the same implementation boundary adds explicit capability requirements and a safety classification. The selected contract keeps recommendations read-only guidance, stable-order and deduplicated; it does not add an action executor or change the approval model.

### V4. Parser xác định và hành động chỉ đọc — 2026-12-13

`IntentProvider` là điểm thay thế parser trong Rust. Registry định kiểu lựa chọn bộ thu cục bộ và gate của mỗi hành động. Snapshot được dùng lại trong một yêu cầu nhiều bước. UI chuyển sang các màn hình cố định khi người dùng chọn bước tiếp theo. Phạm vi quét, preview và approval tiếp tục thuộc các use case hiện có. Đây là ghi chú triển khai trong biên ADR-005. Các adapter mở ứng dụng, scheduler và model cần chấp thuận theo Phase tương ứng. Xem [nghiên cứu và tiêu chí benchmark](ASSISTANT_V4_RESEARCH.md).

### V5. Xác nhận thay đổi app-owned và quy tắc trong phiên

Rust giữ plan typed, thời hạn và quyền quyết định trên preview ID. WebView sử dụng cùng kho preferences và công tắc của UI hiện hành. Cách này giữ tương thích dữ liệu V4 và cho phép xác minh localStorage. Tự động hóa đăng ký một rule trong bộ nhớ màn hoạt động với điều kiện đã được Rust kiểm tra. Tài liệu [nghiệm thu và quyền thực thi V5](ASSISTANT_V5_ACCEPTANCE.md) ghi lựa chọn provider, giới hạn fixture và các gate.

### V6. Định danh OS và scope chọn thư mục

Rust resolve đích theo enum trước khi tạo preview. Windows dùng package/AUMID và URI Settings cố định. Android dùng activity theo package visibility. Đây là triển khai chuẩn bị trong biên ADR-005. Đề nghị Phase 6 về phát hành dispatch, threat model và phê duyệt theo từng đích tiếp tục chờ chủ dự án.

Ứng dụng lấy kết quả chọn thư mục Windows từ dialog trong Rust. Tách bước cấp scope và bước bắt đầu job giúp UI trình bày đích đã chọn trước khi quét. Snapshot schema 2 gắn lần cấp scope. Dữ liệu schema 1 vẫn giữ để xem lịch sử. [Hồ sơ nghiệm thu V6](ASSISTANT_V6_ACCEPTANCE.md)

### V7. Xác minh nội dung trong scope scan Windows

Triển khai V7 mở rộng ranh giới chỉ đọc của ADR-012. Sau job metadata, Rust giữ ứng viên theo scope và xin phép đọc qua hộp thoại native riêng. Worker dùng handle đã đối chiếu identity, giới hạn lượt đọc và giữ nhóm đã xác minh trong bộ nhớ phiên. Kế hoạch hết hạn khi scope hết hạn. Luồng này dùng chung bộ so byte với fixture. Phase 4 tiếp tục cần review độc lập và Android tiếp tục dùng adapter metadata theo ADR-013. [Hồ sơ nghiệm thu V7](V7_ACCEPTANCE.md)

### V8. Provider lập kế hoạch local tùy chọn cho công cụ chỉ đọc

V8 đưa đề xuất tool có schema, giới hạn lượt và quan sát rút gọn vào Rust. Adapter Windows dùng WinHTTP trên loopback, mặc định tắt và độc lập khỏi runtime ngoài ứng dụng. Chọn lại công cụ dựa trên quan sát từ collector. Phê duyệt hiện tại tiếp tục xử lý hiệu lực app-owned. Đánh giá model, runtime Android và phân phối runtime là các gate riêng. [Thiết kế và lựa chọn runtime](V8_AGENT_ACCEPTANCE.md)

### V9. Milan quản lý runtime portable trên Windows

Qwen GGUF và llama.cpp nằm ngoài installer. Rust khởi chạy runtime đã xác minh dưới Job Object khi người dùng bật AI và có yêu cầu đọc. WinHTTP chỉ gửi dữ liệu tới listener loopback thuộc child, xác thực bằng khóa phiên. Model có thể thay thế qua hợp đồng planner, còn registry và lớp phê duyệt giữ thẩm quyền. Hồ sơ WebView2 và snapshot ở D được chọn từ launcher theo phiên, không chuyển dữ liệu hiện có. [Thiết kế và kiểm chứng V9](V9_LOCAL_AI.md)

### V9.5. Atlas Core trên cùng ranh giới Tauri

React và CSS dùng token chung, SVG nội tuyến, cuộn theo workspace và biểu đồ từ mẫu đã thu. Trợ lý giữ phiên dưới một màn hình có composer và vùng hội thoại độc lập. Thiết kế dùng control và dialog HTML để giữ thao tác bàn phím native. Lịch sử phân tích tuần tự hóa truy cập app-owned, vẫn dùng schema 1/2 và ghi thay thế nguyên tử. [Hồ sơ V9.5](V95_ATLAS_CORE.md)

### V10. Lựa chọn mô hình và bước chỉ đọc có điều kiện

Triển khai trong biên kiến trúc V9. IPC nhận chế độ cố định, còn Rust chọn thông số CPU và tài sản ghim theo SHA-256, kiểm RAM và đợi xác nhận child cũ đã thoát trước khi chuyển model. Kết quả đọc của cùng lượt là nguồn để Rust kiểm điều kiện cho các bước phụ thuộc. Ngữ cảnh đưa vào model giới hạn ở trạng thái, hạng và số đo, còn xác minh danh tính tiến trình dùng dữ liệu backend. [Hồ sơ V10](V10_ADAPTIVE_LOCAL_AI.md)

Lượt hoàn thiện rút mẫu phản hồi của model xuống danh sách bộ thu, còn Rust giữ điều kiện đã giải nghĩa từ yêu cầu. Khi có yêu cầu liệt kê ứng dụng đã cài, Rust giữ tối đa ba mục mẫu theo tên và xác minh lại nguồn, định danh, tên và phiên bản khi người dùng hỏi theo thứ tự. Mục đã chọn chỉ dùng để đọc metadata.

### V11. Quan sát native và task app-owned có phạm vi

Chọn cặp adapter nhỏ Core Audio/AudioManager cho read và Windows foreground giới hạn Milan. Planner giữ menu chỉ đọc. Timer có sổ approval app-owned riêng với ID đích bất biến, đồng hồ đơn điệu và checkpoint theo phiên. Profile Windows có cấu hình opt-in dùng cùng entry point ở EXE và installer shortcut. `WebviewWindowBuilder::data_directory` gán đường dẫn tuyệt đối sau khi xác minh local root, tránh giới hạn đường dẫn tương đối của cấu hình Tauri. [Hồ sơ V11](V11_UNIVERSAL_DEVICE_AGENT.md)

Quyết định về executor native nhiều ứng dụng, UI Automation và quyền durable đang ở mức đề xuất. Xem tiêu chí cho ADR tiếp theo trong [Computer Use Security](COMPUTER_USE_SECURITY.md) và [Mobile Use Feasibility](MOBILE_USE_FEASIBILITY.md).

### V11 continuation. Thực thi trên cửa sổ ghi chú có định danh

Dùng chung approval book timer cho thao tác ghi chú và giữ nội dung trong operation typed. Chọn cửa sổ native mới trong tiến trình scratchpad của chính Milan làm đích triển khai đầu tiên. API semantic làm việc trên worker MTA, chỉ duyệt control con theo budget của cửa sổ được xác minh. Đọc lại thuộc tính Value trước khi chuyển sang Invoke và sau khi xác nhận. Tách phạm vi kiểm thử app bên thứ ba và thiết lập OS trong đề xuất riêng. Chủ dự án chọn fixture và VM hiện hành. [Phạm vi host](V11_HOST_ACCEPTANCE_ADR.md) · [Mối đe dọa và kiểm soát](COMPUTER_USE_SECURITY.md)

Checkpoint G2 ngày 27/12/2026 dùng role UIA và quan hệ Win32 child/parent để chọn nội dung Scratchpad. Định danh control được so lại trước khi ghi và trước khi gọi nút áp dụng. Sổ thao tác kiểm foreground trước khi dùng grant. Luồng test host đợi người dùng gửi và duyệt từ cửa sổ chính. [Trạng thái G0–G9](PROJECT_STATUS.md)

### V11 Advanced. Nghiệm thu giới hạn và lựa chọn UI Automation theo trạng thái

Ngày 17/12/2026. Chủ dự án cho phép chuẩn bị pilot Notepad và Core Audio với xác nhận trực tiếp cho từng lượt. Milan giữ grant trong approval book và dành một marker nguyên tử theo hành động trong hồ sơ D đã ghim. Notepad ghim executable Microsoft đã đo và dùng worker UIA chung với scratchpad. Worker phân biệt điểm kết thúc cây với lỗi provider. Core Audio giữ giá trị gốc và định danh endpoint trong backend để kiểm trước ghi, đọc lại và khôi phục. [ADR nghiệm thu](V11_HOST_ACCEPTANCE_ADR.md) · [Hợp đồng duyệt cây UIA](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationtreewalker-getnextsiblingelement)

Qwen nhận các trạng thái và verb typed sau khi người dùng đã duyệt task. Worker thực thi giữ định danh, nội dung và hậu kiểm, kiểm deadline độc lập trước khi áp dụng lựa chọn. Tách trước tiên Qwen chọn hành động trong scope hẹp giúp đo độ trễ, nhánh dừng và kết quả đọc lại mà chưa cấp quyền duyệt UI tree bên ngoài scope. [Bảo mật Computer Use](COMPUTER_USE_SECURITY.md)

### V12. Tìm metadata trong lúc duyệt

Thêm tiêu chí typed tùy chọn vào job scanner hiện có. Walker đối chiếu tệp khi đã mở metadata trong scope, giữ kết quả theo thứ tự yêu cầu và đếm tệp đã quan sát. Cách này tránh index bền vững và IPC liệt kê toàn bộ cây. Mẫu tệp lớn và nhóm trùng giữ hợp đồng cũ. Android dùng cùng định nghĩa loại tệp với danh sách extension do Rust chuyển qua JNI. [Kiến trúc Lưu trữ](STORAGE_AND_CLEANUP_ARCHITECTURE.md)

### V13. Route Chat cùng runtime local

Tách phát sinh văn bản khỏi planner action tại IPC typed. Dùng cùng job worker, process lease, guard RAM/commit và Stop. Stream có giới hạn byte, yêu cầu terminal có kiểm tra và dùng request ID của lượt để ghép UI. Context Chat giữ trong RAM riêng với quan sát thiết bị. [Intelligence Core](V13_INTELLIGENCE_ARCHITECTURE.md)

### V14. Auto chỉ đọc, bản sao hội thoại và provider bách khoa

Auto dùng parser hiện có để chọn kế hoạch chỉ đọc đủ điều kiện. Với câu kết hợp, parser xác định phạm vi cho mệnh đề đọc và provider nhận mệnh đề giải thích. Các thao tác cần quyền được xem xét trong chế độ Thiết bị. Bản sao Chat dùng khóa local versioned và thao tác lưu riêng. Tra cứu Wikipedia có IPC từ UI `main`, query gửi theo thao tác của người dùng đến origin HTTPS cố định. [Hội thoại](CONVERSATION_ARCHITECTURE.md) · [Web Search](WEB_SEARCH_ARCHITECTURE.md)

### V14.1. Biên nhận máy tính và language check

Auto chạy evaluator số chính xác với ngữ pháp hẹp và nghĩa tham số rõ ràng. Thẻ timer tái sử dụng registry app-owned với xác nhận riêng. Chat áp dụng bộ kiểm tra dấu khi câu có ràng buộc VI rõ ràng, có một lượt sửa tối đa trong cùng deadline. Sở thích phản hồi dùng enum local versioned lưu theo thao tác người dùng. [Checkpoint V14.1](V141_INTELLIGENCE_CHECKPOINT.md)

### V15.0. Đồ thị đọc và bước tổng hợp

Auto lập tập bước từ registry collector chỉ đọc. Bước tổng hợp phụ thuộc kết quả đọc và giữ ID cho từng bằng chứng đã đối chiếu. Mở lại phiên Chat đặt lại context rồi nạp lịch sử văn bản trong ngân sách hiện có. Tra cứu công khai dùng thao tác gửi riêng và origin cố định đã ghi trong audit bảo mật. [Thiết kế và ranh giới](MILAN_COGNITIVE_ENGINE.md)

### V15.1. Đề xuất batch Auto và làm mới bằng chứng

Chẩn đoán Auto tái sử dụng schema, gác cửa tài nguyên, planner và executor Device. Rust khóa scope đọc trước, giữ liên kết số đo với collector thực và giới hạn làm mới bằng chứng. Chat tái sử dụng evaluator và thẻ tính toán của Auto. [Nghiệm thu V15.1](RUNTIME_ACCEPTANCE.md)

### Khôi phục 2027-01-02. Lập kế hoạch từ trạng thái của adapter

Hàm lập kế hoạch hữu hạn dùng chung chỉ trả bước kế tiếp đã được adapter đưa ra. Mỗi lần gọi dựa trên bằng chứng còn hiệu lực và đích được khai báo rõ. Thực thi, xác minh và cấp quyền tiếp tục do registry và adapter kiểm soát. Adapter tài liệu giữ lỗi theo từng nguồn và không cấp ID lưu nếu thiếu đoạn có dẫn nguồn. Quyết định có phạm vi nội bộ, không thêm quyền hệ điều hành. [Luồng và giới hạn](GENERAL_COMPUTER_INTELLIGENCE.md)
