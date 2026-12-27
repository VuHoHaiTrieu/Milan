# Kiến trúc Universal Device Agent

## Chuyển sang runtime chọn bước theo quan sát

Checkpoint trước thay đổi là `9ee05c6`. Đối chứng trên mã đó đạt 6/10 cả hai chế độ. Ba yêu cầu thất bại đi vào Chat nên Qwen sinh văn bản mà không thể chọn công cụ. Chế độ Auto hiện cho mục tiêu chưa khớp quy tắc đi qua quyết định chọn phạm vi quan sát trước khi trả lời. Người dùng chọn cửa sổ ngay tại composer, cũng là nơi gửi mục tiêu. Model chỉ có thể đề xuất xin phạm vi.

`goal_runtime` kiểm danh mục bước được backend tạo cho lần quan sát hiện tại, deadline và Stop trước và sau khi model chọn. Quan sát cửa sổ và nghiên cứu công khai cùng dùng biên lựa chọn này. Khi người dùng chọn cửa sổ, adapter UIA kiểm HWND, PID, thread, thời điểm tạo process và root UIA. Model chọn nhóm điều khiển theo mục tiêu. Backend đọc lại trước khi chấp nhận bằng chứng. Khi nhãn thay đổi, backend bỏ kết quả cũ và đưa quan sát mới vào vòng chọn bước. Đây là lát cắt đọc UIA. Các adapter hiện có cần được nối vào runtime theo quyền của từng tác vụ để thực hiện công việc nhiều ứng dụng.

Auto có thể nhận hai cửa sổ trong một scope. Menu chọn bước có số thứ tự cửa sổ và nhóm điều khiển. Hai snapshot được làm mới độc lập. Bước hoàn tất hậu kiểm cả hai và model có thể đề nghị chuẩn bị bản Markdown từ bằng chứng đã đối chiếu. Chọn tệp mới qua Windows cấp quyền ghi riêng. Qwen 1.5B tự chọn dừng ở ca được cấp scope và đề xuất scope sai cho mục tiêu tra cứu thiết bị trong đối chứng. Luồng tự đề xuất scope hiện dùng Qwen 4B, còn lựa chọn scope trực tiếp vẫn cho phép chạy đối chứng các model đã cài.

| Công nghệ | Vai trò và giới hạn ở checkpoint này |
| --- | --- |
| UI-TARS Desktop và UI-TARS 1.5 | Mã desktop và model 7B có Apache-2.0. Model phù hợp để đo nhận diện hình ảnh và chọn tọa độ. Cần đo chi phí bộ nhớ theo lượng tử và projector trước khi dùng trên host. [Desktop](https://github.com/bytedance/UI-TARS-desktop) · [Model](https://huggingface.co/ByteDance-Seed/UI-TARS-1.5-7B) |
| OpenAdapt | Mã MIT. Khả năng phát lại demo và biên nhận kiểm hiệu ứng phù hợp làm đối chứng. Milan vẫn cần tìm cách làm mục tiêu mới từ quan sát, nên lát cắt này không nhập workflow từ demo. [OpenAdapt](https://github.com/OpenAdaptAI/OpenAdapt) |
| OmniParser V2 | Có thể bổ sung phần tử từ ảnh khi thiếu UIA. Giấy phép model card và detector cần xét riêng. `icon_detect/LICENSE` của detector là AGPL-3.0. [Model card](https://huggingface.co/microsoft/OmniParser-v2.0) · [Detector license](https://huggingface.co/microsoft/OmniParser-v2.0/blob/main/icon_detect/LICENSE) |
| Agent S | Mã Apache-2.0. Windows cung cấp luồng app, UIA và ảnh. Tài liệu Windows mô tả các harness dựa vào command tool. Milan dùng các adapter typed và policy của mình. [Agent S](https://github.com/simular-ai/Agent-S) · [Windows](https://github.com/simular-ai/Agent-S/blob/main/app/windows/README.md) |
| browser-use và Playwright | browser-use có MIT và Playwright có Apache-2.0. Playwright phù hợp làm đối chứng đọc DOM với browser context cô lập. Cả hai là công cụ trình duyệt và cần ràng buộc origin nếu đưa vào runtime. [browser-use](https://github.com/browser-use/browser-use) · [Playwright](https://github.com/microsoft/playwright) |
| llama.cpp và UI Automation | Tiếp tục dùng runtime MIT có sẵn, model text cục bộ ghim trên D và adapter Windows UIA hiện có. Qwen3-VL 4B Apache-2.0 là ứng viên đo visual. Runtime multimodal cần projector và đo lại headroom. [llama.cpp multimodal](https://github.com/ggml-org/llama.cpp/blob/master/docs/multimodal.md) · [Qwen3-VL](https://huggingface.co/Qwen/Qwen3-VL-4B-Instruct) · [UI Automation](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-securityoverview) |

Host có khoảng 16 GiB RAM, Intel Iris Xe, gần 4 GiB RAM trống lúc đo và ổ C hết dung lượng. Ổ D còn khoảng 50 GiB. Hai GGUF hiện có chiếm khoảng 1.066 MiB và 1.979 MiB. Guard khởi động vẫn lần lượt là 2.700 MiB và 3.400 MiB RAM khả dụng và commit headroom. Cấu hình tối thiểu cho visual vẫn chưa có số đo.

Milan chạy trong Tauri local. Adapter nền tảng tạo quan sát typed. Qwen nhận menu đã thu hẹp và dữ liệu tối thiểu. Rust quyết định bộ thu, kiểm tham số, đích và quyền. Timer và native UIA dùng sổ phê duyệt task. Scratchpad dùng cửa sổ mới đã kiểm PID/HWND và hậu kiểm ở worker MTA. File Search nhận tiêu chí typed ở Storage và trả kết quả theo job của picker. [Computer Use](COMPUTER_USE_SECURITY.md) · [Lưu trữ](STORAGE_AND_CLEANUP_ARCHITECTURE.md)

Registry tiếp theo cần ID ổn định, DTO, nền tảng, mức rủi ro, scope, precondition, postcondition và chính sách deadline/hủy. Receipt tách requested, dispatched, observed, verified và các trạng thái dừng/lỗi bất định. Retry chỉ khi backend biết hiệu lực trước và thao tác an toàn khi lặp.

Các module hiện tại giữ kiểm quyền riêng. Thu về registry cần giữ tương thích IPC, điều kiện theo context và trạng thái hậu kiểm. Replan chỉ đọc trong ngân sách đã cấp. Đổi đích, mở thêm dữ liệu hoặc thay đổi hệ thống cần revalidate và consent theo policy. [Permission model](PERMISSION_MODEL.md)

V13 đưa lựa chọn Chat/Thiết bị lên IPC. Route Thiết bị giữ planner hiện có và route Chat dùng chung lifecycle model, Stop và giới hạn worker. Chat không đưa văn bản sinh ra vào luồng action. Bước phối hợp Research, Knowledge và công cụ cần scope theo task và receipt đã xác minh. [Tool Registry](TOOL_REGISTRY.md) · [Intelligence Core](V13_INTELLIGENCE_ARCHITECTURE.md)
