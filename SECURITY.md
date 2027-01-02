# Chính sách bảo mật

## Giải nghĩa mục tiêu trước khi lập kế hoạch

Model cục bộ nhận câu yêu cầu và hai tiêu đề đã chọn khi cần giải nghĩa thứ tự. Danh mục diễn giải giới hạn ở đích đã nêu và vai trò cho từng cửa sổ. Nội dung control, tọa độ, đường dẫn, văn bản để ghi và grant không thuộc câu trả lời model. Adapter ghim danh tính UIA, xác minh duy nhất từng nguồn và đọc lại bằng chứng trước khi tạo preview. Một nguồn mơ hồ hoặc mất hiệu lực làm luồng dừng trước preview. Thẻ foreground và picker vẫn cấp phép riêng cho tác động thực tế. [Ranh giới kiến trúc](docs/GENERAL_COMPUTER_INTELLIGENCE.md)

Trong tra cứu công khai, kiểm tra khả thi dùng ngân sách và số lượng theo từng danh mục. Khi người dùng yêu cầu cả hai danh mục, kết quả chỉ hoàn tất nếu có ba bản ghi xác minh và mỗi danh mục đóng góp ít nhất một bản ghi. Việc chọn do model hay planner đều đi qua worker hiện hành và phạm vi cho phép từ màn hình tra cứu. Dừng của người dùng tiếp tục được kiểm trước và sau mỗi yêu cầu mạng. Lưu Markdown vẫn yêu cầu chọn đích riêng và chỉ tạo tệp mới. Nguồn hiển thị là danh mục tra cứu. Crossref cung cấp metadata ấn phẩm và Wikipedia cung cấp đoạn trích.

Bộ thử Windows hosted dùng token giới hạn và xác minh integrity Medium cùng desktop tương tác trước khi chạy EXE. Quyền truy cập thư mục dùng ACL được kế thừa ở runner. Phép thử này chỉ đọc thông tin đăng ký ứng dụng qua bản đóng gói. [Quy trình và biên nhận](docs/AUTONOMOUS_AGENT_BLOCKERS.md)

Broker hosted xác minh token của EXE ở trạng thái tạm dừng, cùng người dùng không có quyền Administrators và đúng session, rồi mới chạy và công bố PID. Cổng debug phục vụ fixture trên loopback. Phép thử XLSX chỉ nhập dữ liệu tổng hợp và xuất trong profile thử. [Quy trình](docs/RUNTIME_ACCEPTANCE.md)

Đối soát Excel nhận byte của 2–3 XLSX người dùng chọn, tối đa 512 KiB mỗi tệp. Rust kiểm mục ZIP, giới hạn giải nén và số dòng/cột trước ghép. Nguồn hỗ trợ một worksheet hiển thị, không có macro, external link hoặc công thức ở tiêu đề và cột chọn. Văn bản trông như công thức vẫn là inline text. Preview có hạn và lưu một lần qua picker vào tệp mới, sau đó đọc kiểm byte. [Mã adapter](src-tauri/src/workbook_reconciliation.rs)

## Auto tìm tệp theo siêu dữ liệu

Bộ lọc từ văn bản chỉ có thể đi qua schema `Query` và scanner hiện có. Đường dẫn, yêu cầu ghép tác động, phép loại trừ chưa hỗ trợ và tổ hợp lọc mâu thuẫn bị từ chối. Picker hệ điều hành là nguồn của phạm vi. Cây Android và thư mục Windows giữ cổng cấp quyền, hạn dùng, hủy, kiểm tra provider và link hiện có. Nút tìm từ Trợ lý cần một lần chọn thư mục mới rồi bấm chạy. Tệp và tên tệp không được gửi cho model. Pilot tạo tệp giữ create-new và có kiểm thử alias hard link vào fixture khác.

Kiểm OSV trên 432 phiên bản crates.io trong Cargo.lock đã công bố trả một thông báo `INFO Unmaintained` cho `chrono 0.4.45`. Đồ thị normal/build với `tauri/custom-protocol` trên Windows x64 và Android ARM64 không chọn crate này. npm audit production trả 0 advisory. [RustSec](https://rustsec.org/advisories/RUSTSEC-2026-0543.html) · [Kết quả OSV](D:/MilanTools/artifacts/critical-recovery/1e62516-rust-osv.json) · [Đồ thị Cargo](D:/MilanTools/artifacts/critical-recovery/1e62516-chrono-reachability.json)


## Pilot quyền theo nhiệm vụ và planner theo ràng buộc

Planner Rust chỉ chọn công cụ hiện có theo các cửa sổ đã cấp quyền quan sát. Nhãn quan sát không cấp quyền, đích chuẩn bị phải nằm trong menu hiện tại và nội dung phải qua đọc lại. Thẻ duyệt foreground và quyền lưu mới qua picker hiện hành chịu trách nhiệm cho mọi hiệu ứng sản phẩm.

`task_scope` chỉ biên dịch cho test Windows. Pilot giới hạn một cửa sổ tiến trình con, một thư mục thử, 120 giây, tám bước và một tệp mới tối đa 1 MiB. Kiểm định danh trước tác động, giữ Stop đã quan sát, tiêu hao quyền nếu hậu kiểm bất định, xác minh Win32 và byte tệp độc lập. Bật qua sản phẩm cần kiểm Tauri với tài khoản thường, luồng đồng ý và thu hồi ở UI, đích thay phiên hoặc chuyển hướng, Stop khi đang tác động và biên nhận sau lỗi. Allowlist Notepad hiện hành tiếp tục dùng digest riêng theo hồ sơ đã kiểm.

Registry soạn nháp chỉ nhận nhãn có mặt trong quan sát UIA đã kiểm của cửa sổ được chọn. Nhãn giữ số cửa sổ và phiên bản, bị hủy khi cửa sổ đổi hoặc mất. Chỉ ghép tối đa hai nhãn có tổng độ dài trong giới hạn. Model chọn mục trong menu và không tạo text, đường dẫn hay quyền. Bản nháp tiếp tục là dữ liệu chờ duyệt. [Quyền theo nhiệm vụ ở trạng thái đề xuất](docs/GENERAL_COMPUTER_INTELLIGENCE.md)

## Bản nháp Notepad trong Auto

Menu chỉ có thể chọn một nhãn đã quan sát và đọc lại cùng đích. Bước có tác động nằm trong Task Registry và yêu cầu xác nhận riêng, dùng một lần, từ cửa sổ Milan ở foreground. Preview cố định dòng văn bản và ảnh thực thi Notepad cổ điển trong System32 theo đúng hồ sơ SHA-256 đã duyệt, chữ ký Microsoft và căn cước tệp. Sau xác nhận, adapter kiểm lại ảnh thực thi, tiến trình mới, foreground, đầu vào người dùng, control Edit duy nhất và tài liệu trống. UIA đọc lại đúng giá trị và Win32 xác nhận độc lập cùng control trước khi backend cấp bản nháp TXT. Lượt pilot văn bản cố định và marker của nó vẫn là thao tác riêng.

TXT dùng bản sao bất biến của dòng đã xác minh. Hộp thoại hệ điều hành xác nhận đích tệp mới, backend ghim thư mục, kiểm hạn và Stop, dùng create-new và đọc lại byte trên cùng handle. Quyền xác nhận Notepad không bao gồm quyền tệp. Chuỗi từ giao diện là dữ liệu nguyên văn và chỉ nằm trong phiên cục bộ. [ValuePattern SetValue](https://learn.microsoft.com/en-us/windows/win32/api/uiautomationclient/nf-uiautomationclient-iuiautomationvaluepattern-setvalue)

## Chuyển nhãn UIA sang thẻ duyệt Ghi chú tạm

Planner cục bộ nhận tên cửa sổ đã chọn, trạng thái và kết quả bước gần nhất. Tên cửa sổ, nhãn, trạng thái từ provider và OCR là dữ liệu không tin cậy. `prepareScratchpad` chỉ nhận một chỉ số do Rust dựng từ nhãn UIA đã quan sát và giới hạn độ dài. Trước khi tạo bản nháp, backend đọc lại cây và danh tính của mọi cửa sổ trong scope. Mất cửa sổ, bằng chứng đổi, cây bị cắt hoặc dùng nhánh OCR làm mất điều kiện chuẩn bị ghi chú. Bản nháp chứa đúng chuỗi hiện trong thẻ duyệt. Quyền chọn cửa sổ là quyền đọc. Việc ghi vào cửa sổ Ghi chú tạm do Milan sở hữu vẫn cần lượt xác nhận riêng, hết hạn và hậu kiểm của Task Registry. Fixture so sánh model chỉ tác động lên tiến trình con và thư mục tổng hợp do kiểm thử sở hữu.

## Quyền một lần cho tệp báo cáo trợ lý

Bản nháp từ tài liệu người dùng chọn, quan sát cửa sổ hoặc nghiên cứu dùng ID mới do Rust sinh, tách khỏi ID request của WebView. Bản nháp giữ nội dung đã hiển thị trong RAM, hết hạn sau 10 phút, không mang đường dẫn và không cấp quyền ghi. Chỉ sau khi người dùng chọn tệp mới trong hộp thoại OS, backend mới gắn quyền một lần với cặp đích và định dạng. Backend kiểm Stop và hạn trước khi tạo tệp, sau khi đã kiểm và ghim thư mục đích. Adapter tạo mới không ghi đè, đồng bộ, đọc lại và tính SHA-256. Khi hậu kiểm thất bại sau ghi, UI phải báo kết quả chưa xác minh và yêu cầu người dùng kiểm tệp. Chuỗi từ tài liệu, UIA hay OCR không trở thành đường dẫn, lệnh hoặc quyền. Thao tác nhập qua UIA cho ứng dụng tổng hợp trong kiểm thử chỉ được biên dịch khi chạy test.

## Quan sát cửa sổ từ Trợ lý Auto

Danh sách cửa sổ chỉ xuất hiện sau thao tác mở picker ở WebView chính. Tiêu đề cửa sổ ở lại phần chọn đích. Quyền quan sát cấp khi người dùng chọn tối đa hai cửa sổ và gửi mục tiêu. ID danh sách dùng một lần và hết hạn sau 90 giây. Backend giữ HWND, PID, thread, thời điểm tạo process và tiêu đề, kiểm lại khi bắt đầu và khi đọc UIA. Adapter từ chối process elevated, cửa sổ bị thu nhỏ hoặc thay đổi và kiểm sở hữu ở từng node trong cây.

Model cục bộ nhận mục tiêu, menu trạng thái hiện tại và nhãn control đã chọn. Cây giới hạn độ sâu, số node và số nhãn. Trường mật khẩu, giá trị ô nhập, nội dung tài liệu, ảnh màn hình và nội dung clipboard nằm ngoài scope của adapter. Nhãn là dữ liệu không tin cậy. Quyền này chỉ đọc UIA. Stop và deadline chặn bước mới, lựa chọn ngoài menu bị từ chối. Adapter đọc lại trước khi trả bằng chứng và bỏ nhãn cũ nếu quan sát thay đổi.

Khi định danh cửa sổ mất hoặc provider trả lỗi control, vòng lặp loại cửa sổ đó khỏi các bước còn lại và bỏ bằng chứng của nó. Các cửa sổ khác giữ nguyên phạm vi người dùng đã chọn. Kết quả ghi rõ số thứ tự cửa sổ bị mất. Báo cáo xác minh cần scope hoàn chỉnh và cây quan sát trong giới hạn.

Trạng thái checkbox, radio, tab và menu lấy từ các property đọc của UI Automation. Provider không trả được property thì không có trạng thái để báo. Trạng thái đổi giữa hai lần đọc làm hết hiệu lực bằng chứng của cửa sổ đó và vòng lặp phải quan sát lại trong scope cũ. Trợ lý không đọc giá trị ô nhập và lần quan sát không cấp quyền chọn, bấm hay thay đổi control.

Luồng này áp dụng ngay từ lần đọc UIA đầu tiên. Một đích đóng trước khi bắt đầu được ghi nhận ở vị trí đã chọn ban đầu. Lượt chỉ tiếp tục với những đích đã được cấp quyền còn khả dụng. Lệnh dừng và deadline vẫn kết thúc cả lượt.

Kết quả một phần có thể dẫn người dùng đến chức năng OCR PNG. Chọn nguồn bằng picker riêng và bấm đọc vẫn là hai thao tác rõ ràng. Ảnh và văn bản OCR thuộc phiên đọc ảnh.

Auto trên Windows có nút chọn cửa sổ và lựa chọn đọc chữ từ ảnh tắt mặc định. Lượt gửi tiêu thụ scope một lần. Tool chỉ nhận chỉ số cửa sổ từ menu do Rust giữ, kiểm lại HWND, PID, thread, thời điểm tạo tiến trình, title và root UIA. Windows Graphics Capture chỉ nhắm một cửa sổ mỗi lần. Bỏ lượt khi gặp trường password được UIA đánh dấu, tiến trình con ngoài phạm vi, cây kiểm tra quá lớn, cửa sổ bị thay hoặc nguồn có bảo vệ hiển thị. Kiểm UIA không thể nhận diện mọi dữ liệu nhạy cảm được vẽ riêng, nên người dùng chỉ cấp quyền cho nội dung an toàn. Ảnh ở RAM, tối đa 2 triệu pixel một khung, tối đa một lượt cho mỗi cửa sổ đã chọn. Chữ OCR giới hạn tám dòng, được coi là dữ liệu chưa kiểm chứng trong lượt model cục bộ, loại bỏ khi mất đích và không cấp quyền điều khiển hoặc xuất báo cáo. Nghiệm thu trên desktop thường còn mở. [Windows Graphics Capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture)

Sau hậu kiểm mọi cửa sổ đã chọn, model có thể yêu cầu chuẩn bị Markdown trong RAM. Nhãn điều khiển đi vào khối văn bản nguyên dạng, căn theo số thứ tự cửa sổ. Backend cấp một ID báo cáo hết hạn sau 10 phút. Lưu tệp yêu cầu người dùng chọn riêng đích qua hộp thoại Windows và backend dùng create-new rồi đọc lại. Quyền quan sát không cấp quyền ghi vào ứng dụng đã chọn.

## Agent nghiên cứu công khai trên Windows

- Một lượt bắt đầu khi người dùng xác nhận chủ đề công khai và hai đích API trong cửa sổ Milan. Rust giới hạn lượt ở sáu GET HTTPS và 75 giây. Model chỉ chọn chỉ số trong menu hiện tại. Backend tự dựng URL từ chủ đề đã duyệt hoặc ID bản ghi hợp lệ trả về từ API và tắt redirect, cookie và xác thực.
- Model nhận tiêu đề ứng viên dưới dạng dữ liệu không tin cậy. Phần trích và metadata đầy đủ đi thẳng vào kết quả được Rust đối chiếu. Sau khi đã đối chiếu ba bản ghi có định danh khác nhau, menu mới có bước hoàn tất. Stop thu hồi lượt và ngăn các bước mới. Một truy vấn đã gửi tới nguồn công khai không thể được thu hồi từ xa.
- Profile chỉ lưu trạng thái lượt. Mở lại Milan cần nhập chủ đề và cấp quyền lại. Xuất Markdown là thao tác riêng qua hộp thoại hệ điều hành, dùng tệp mới được kiểm lại. Văn bản nguồn xuất dưới dạng văn bản nguyên dạng trong khối Markdown thụt đầu dòng.

## Nhận diện ảnh thực thi Windows và phạm vi Auto

- App Paths cung cấp nguồn ứng viên Win32. Backend ghim tệp và thư mục, lấy tên chuẩn từ handle và có thể xác minh Authenticode nhúng hoặc catalog SHA-256 bằng trust store cục bộ. Kiểm tra này không thực hiện truy vấn thu hồi trực tuyến. Publisher xác minh được chỉ là bằng chứng nhận diện. Khi phát hiện nhiều tệp, kết quả yêu cầu làm rõ, không tạo launch plan.
- Explorer gắn xác nhận với snapshot SHA-256 và các ID đã ghim. Pilot Notepad vẫn cần đúng snapshot được duyệt, chữ ký gốc Microsoft theo policy hệ thống, cửa sổ mới và editor trống. Thay đổi phiên bản cần xác minh và cấp quyền lại. [ADR host](docs/V11_HOST_ACCEPTANCE_ADR.md)
- Đường lập kế hoạch Auto mới chỉ cung cấp phép đọc tổng hợp khi người dùng nêu tài nguyên và yêu cầu số liệu hiện tại. Yêu cầu giải thích, điều kiện chưa giải được, trích dẫn, loại trừ, đường dẫn và yêu cầu web không đi qua luồng này. Schema và backend vẫn kiểm action, tham số, hạn và Stop. Luồng khám phá không nhận đường dẫn, quyền mới hoặc thao tác do model tự khai báo.

Trợ lý nhận nội dung CSV UTF-8 từ tệp do người dùng chọn, với giới hạn kích thước hiện có và tối đa 128 cột, 2.048 bản ghi. Rust kiểm dòng tiêu đề và độ rộng từng bản ghi. Đoạn trả về giữ số dòng nguồn. Ô có dấu bằng, liên kết hoặc chỉ dẫn được hiển thị như văn bản. Luồng dùng parser cục bộ và giữ nội dung trong phiên.

## Bảng tính dung lượng ứng dụng

Ứng dụng Windows hiển thị phạm vi bản kiểm kê trước khi mở hộp thoại lưu. Backend giữ bản sao giới hạn theo lần đọc, hết hạn sau 10 phút và thay thế khi làm mới. IPC nhận ID, ngôn ngữ và mã yêu cầu. Đường dẫn chỉ đến từ hộp thoại native. Tệp mới đi qua kiểm tra thư mục, create-new và đọc lại như báo cáo Word. Dữ liệu ứng dụng đi vào ô văn bản hoặc ô số. Công thức tổng do Rust tạo trên một cột nội bộ. Gói không chứa macro hoặc liên kết ngoài. [Công thức SpreadsheetML](https://learn.microsoft.com/en-us/office/open-xml/spreadsheet/working-with-formulas)

## Xuất báo cáo Word

Windows Research lưu Markdown hoặc Word qua hộp thoại chọn tệp mới của hệ điều hành. Định dạng là enum, phần mở rộng phải khớp và quyền xuất gắn với báo cáo đã chuẩn bị hiện tại. Renderer Word ghi ba phần Open XML cố định bằng `zip` với tính năng mặc định tắt. Đoạn trích và câu hỏi được biểu diễn dưới dạng văn bản XML. Backend kiểm thư mục, tạo tệp mới, đồng bộ, đọc lại và tính SHA-256 trước khi trả biên nhận. [Định dạng Open XML](https://learn.microsoft.com/en-us/office/open-xml/general/how-to-create-a-package)

## Tìm control và tra cứu đăng ký Win32

Adapter kiểm PID và giới hạn cây UIA. Scratchpad tìm theo role, chỉ xét control con Win32 thuộc HWND đã xác minh, loại điều khiển thanh tiêu đề, ngoài màn hình và ô mật khẩu. Pilot Notepad giữ tìm theo class trong editor cố định của thử nghiệm. Cây duyệt dở hoặc nhiều control cùng role dừng lượt. Trước hiệu ứng, adapter tìm lại control và so định danh UIA. Scratchpad theo dõi đầu vào của người dùng kể từ khi cửa sổ đích ở foreground. Receipt ghi riêng thao tác đã gọi mà hậu kiểm chưa thành công để người dùng kiểm tra.

Xác nhận thao tác native cần đúng cửa sổ Milan ở foreground trước khi sổ phê duyệt dùng thẻ. Khi nó còn hạn, thẻ có thể xác nhận lại từ đúng cửa sổ và có thể bị từ chối trong nền. Worker kiểm foreground tiếp trước khi thực thi. Scope quan sát Auto và quyền thao tác native vẫn là hai loại cấp quyền riêng.

App Paths chỉ đọc giá trị tên executable đã đối chiếu, đối chiếu file cục bộ qua handle, bỏ đường dẫn chứa đối số, đường dẫn mạng và reparse point. Khi có nhiều file ID, kết quả yêu cầu xác định lại ứng dụng. Nguồn này không cấp quyền khởi chạy hay xác nhận nhà phát hành.

## Điều hướng Windows có xác nhận một lần

Auto và Device chỉ cấp thẻ thao tác cho đích điều hướng có kiểu và định danh đã kiểm tra. Danh sách khởi chạy gồm Windows Settings và Calculator với AUMID cố định, cùng trang Âm thanh nếu Windows xác nhận handler gắn với đúng gói Cài đặt. IPC nhận ID của preview trong bộ nhớ, quyết định và quyền một lần từ cửa sổ Milan chính. ID hết hạn sau 120 giây và dùng được một lần. Nghiệm thu trên host do chủ dự án xác nhận trực tiếp. [ADR host](docs/V11_HOST_ACCEPTANCE_ADR.md)

Trước khi gửi yêu cầu, Rust kiểm tra lại gói, cửa sổ Milan đang ở foreground và cờ dừng. Hậu kiểm đối chiếu AUMID, tên gói đầy đủ của tiến trình và cửa sổ foreground. Yêu cầu đã gửi mà thiếu hậu kiểm có receipt riêng. Với trang Âm thanh, việc xác minh cửa sổ Cài đặt chưa chứng minh trang đang hiển thị.

File Explorer dùng đường dẫn Windows do hệ điều hành cung cấp. Backend đối chiếu executable với tiến trình desktop shell, ghim thư mục và ghi nhận định danh file. Khi người dùng xác nhận, Rust kiểm lại định danh rồi khởi chạy image tuyệt đối với danh sách đối số trống. Cửa sổ file cần đúng lớp, foreground và cùng image. Quyền mở Explorer có phạm vi riêng. Việc điều hướng tới một thư mục cụ thể cần quyền thư mục.

## Milan V17–V19 · Đăng ký ứng dụng, OCR ảnh được chọn và việc RFC đã lưu

- Trợ lý đọc danh sách đăng ký menu Bắt đầu từ Windows với giới hạn số mục và thời gian. Tên gần đúng dùng để đưa lựa chọn. Khi có một tên khớp chính xác, backend đối chiếu AUMID và package family qua AppInfo trước khi báo danh tính gói và publisher trong đăng ký. Metadata Win32 có thể lấy từ danh mục cài đặt. Đọc đăng ký không tạo đích thực thi, quyền khởi chạy hay quyền thao tác UI.
- OCR nhận pixel xám từ PNG người dùng chọn trong Trợ lý. Frontend kiểm PNG và kích thước trước giải mã. Backend đòi WebView chính, ngôn ngữ đã khai báo và kích thước pixel đúng hợp đồng, giới hạn 2 triệu pixel, đầu ra và thời gian xử lý. Nội dung OCR chỉ được hiển thị hoặc truy xuất theo dòng trong phiên. Luồng này không chụp màn hình, mở đường dẫn từ IPC hay gửi ảnh và chữ sang model.
- OCR PDF nhận byte của một tệp do người dùng chọn qua WebView chính. Rust giới hạn 8 MiB, kiểm số trang và dùng Windows PDF để vẽ đúng một trang trong RAM. Kích thước vẽ, thời gian và lượng chữ đầu ra đều có giới hạn. Trích dẫn ghi trang và dòng nhận dạng. Byte và chữ chỉ phục vụ kết quả phiên trong Milan. [Windows PDF](https://learn.microsoft.com/en-us/uwp/api/windows.data.pdf?view=winrt-26100)
- Người dùng có thể lưu một việc RFC theo thao tác riêng. Kho cục bộ giới hạn 30 ngày, kiểm schema và hai URL RFC khác nhau. Bản kết quả chỉ giữ bằng chứng gắn với câu hỏi và hai nguồn. ID cho phép xuất báo cáo bị loại khi ghi vào kho. Sau restart người dùng trực tiếp bấm tiếp tục mới gửi yêu cầu đọc lại qua kiểm tra scope của backend.

V16 xử lý tệp TXT/Markdown được chọn từ control file trình duyệt và nhận text có giới hạn qua IPC. Backend không nhận đường dẫn để tự mở tài liệu và không gửi nội dung sang model hoặc Internet. Đối chiếu RFC chỉ dùng hai URL canonical đã kiểm trước khi đọc. Ghi báo cáo cần thao tác riêng và chọn đích trên hộp thoại native. Windows ghim tổ tiên, dùng create-new và so byte trên cùng handle. Một lần ghi lỗi có thể để lại tệp chưa hoàn chỉnh và giao diện báo đúng trạng thái. Kho ghim loại bỏ report ID. [Phạm vi Research](docs/DEEP_RESEARCH_ARCHITECTURE.md)

Brave Search là tùy chọn Windows theo môi trường tiến trình và một hành động gửi query công khai. Đích HTTPS cố định, không proxy hoặc redirect, token nằm trong header, URL kết quả chỉ trình bày ở dạng văn bản. Ca thiếu cấu hình dừng trước yêu cầu mạng. Auto Storage chỉ đề xuất chuyển sang picker. Scope quét vẫn do backend cấp sau khi người dùng chọn thư mục. [Tra cứu công khai](docs/WEB_SEARCH_ARCHITECTURE.md)

V15.1 thêm chẩn đoán Auto qua danh mục collector chỉ đọc và ngữ cảnh Qwen gồm yêu cầu cùng biên nhận typed. Tên tiến trình, tên ứng dụng, nội dung tệp và đường dẫn từ collector không đi vào model. Retry chỉ thực hiện ở nguồn đã cấp phạm vi và có một lượt cho toàn workflow. Calculator trong Chat chỉ dùng evaluator số. Không thêm capability Tauri, quyền Android hoặc kết nối mạng. [Chính sách trợ lý](docs/AI_ACTION_POLICY.md)

V15 thêm đồ thị phân tích dùng collector chỉ đọc. Bằng chứng được đối chiếu với ID nguồn, mốc thời gian, báo cáo phạm vi và trạng thái đọc. Lookup ứng dụng sử dụng catalog metadata. Khi mở lại hội thoại, engine thay lịch sử Chat có chặn kích thước và thu hồi preview cũ. Crossref và RFC Editor dùng GET HTTPS cố định, chọn trực tiếp trong UI; redirect, credential, cookie, HTML thực thi và truyền nội dung nguồn vào model nằm ngoài đường truy cập này. [Cognitive Engine](docs/MILAN_COGNITIVE_ENGINE.md) · [Nguồn công khai](docs/WEB_SEARCH_ARCHITECTURE.md)

V14.1 bổ sung máy tính Auto với toán tử đóng, giới hạn độ sâu và số, xác minh đẳng thức bằng evaluator và biên nhận typed. Timer app-owned tái sử dụng preview và xác nhận một lần của task registry. Sở thích phản hồi là enum do người dùng lưu; phần đọc lại tách khỏi grant và nhật ký. [Phạm vi](docs/V141_INTELLIGENCE_CHECKPOINT.md)

V14 bổ sung tra cứu Wikipedia Windows theo một thao tác gửi riêng. Kết nối dùng hai host HTTPS cố định, giới hạn query và response, tắt redirect/cookie/auth. Trường gửi tách khỏi context chat và collector. Bản hội thoại hoàn tất chỉ ghi vào profile sau thao tác lưu của người dùng. [Threat model AI](docs/AI_THREAT_MODEL.md) · [Quyền riêng tư](docs/MEMORY_AND_PRIVACY.md)

## Phase 2 remediation boundary — 2026-12-10

- Scanning remains read-only metadata traversal, not cleanup. No new manifest permission, shell IPC, upload endpoint, content stream or mutation operation was added. Android's existing INTERNET permission remains; source review is not network-isolation proof.
- Backend scopes expire after 600 seconds; at most 16 are retained. At most 2 jobs run concurrently, with at most 8 retained jobs total. Each traversal retains at most 100 top files, 100 issues and 256 pending directories; Windows visits at most 100,000 entries. SAF also caps distinct IDs at 4,096 and emitted entries at 100,000. Paths/IDs are bounded to 2,048 units as measured by each implementation. Quota hits produce explicit partial results; truncated issue retention is marked.
- Windows accepts local fixed/removable drive namespaces only, opens reparse points without following them, rejects reparse/offline/recall attributes and pins ancestors using handles without WRITE/DELETE sharing. READ_DATA/LIST_DIRECTORY access is requested to enforce Windows sharing checks, but file content is never read. Root volume/file identity is revalidated. Busy/inaccessible/unsupported paths fail closed. This is stricter than ordinary enumeration and can exclude legitimate busy folders. It is not an atomic filesystem snapshot, a hard-link deduplication scheme or a guarantee against privileged/kernel interference.
- Native fixtures verify blocked directory replacement while pinned, changed identity, junction rejection, long Unicode paths and busy-file rejection. Symbolic-link fixture creation currently FAILS with Windows error 1314; that safety gate remains open, not implicitly passed by the junction test.
- SAF retains only READ grants, keeps URIs opaque and rechecks the grant before traversal. Each job owns its cancellation token; revoked permission cannot become empty success. Provider calls can block: cancellation is cooperative between/cursor operations, not a forced interruption guarantee. `EXTRA_LOCAL_ONLY` does not prove a third-party provider is offline. Persisted permission, actual picker lifecycle and provider behavior still require Android runtime evidence.
- Issues expose bounded scope-relative display paths and codes, not raw provider exceptions. React escapes display text. Logical bytes are not physical/reclaimable bytes; unknown sizes remain unknown. Read-only scanning is not a consistent snapshot of concurrently changing data.

See the evidence and remaining gates in `docs/PROJECT_STATUS.md`. Phase 2 is NOT ACCEPTED; these controls do not authorize mutation or Phase 3.

## Threat model
Tài sản: dữ liệu cá nhân, tính toàn vẹn OS, quyền người dùng, nhật ký. Đối thủ: input độc hại, webview bị khai thác, file/link thay đổi trong lúc quét, dependency/update độc hại, model bị prompt injection. Trust boundary: IPC, filesystem, OS permissions, optional AI/network.
## Kiểm soát bắt buộc
Least privilege; không admin mặc định; CSP nghiêm, chỉ local UI, Tauri capabilities tối thiểu; không generic shell/fs IPC. Backend validate mọi input. Không theo symlink/junction/reparse point; kiểm tra identity bằng handle và phạm vi tại execution, tránh TOCTOU; nếu adapter không bảo đảm thì skip. Bảo vệ OS, credentials, documents, cloud placeholders, unknown app data. Không xóa theo extension/age/size đơn thuần. Rule allowlist có nguồn và test. Không xóa recursive root. Skip locked/active files. Approval gắn plan bất biến, session, scope, expiry, dùng một lần; không tự cấp quyền.
## Recovery
OS trash hoặc quarantine đã kiểm chứng, nếu không có thì skip. Quarantine có quota, không tự purge; không hứa giải phóng dung lượng nếu vẫn cùng volume. Restore không overwrite, báo giới hạn. Journal trước mutation, reconcile crash, idempotency; không hứa atomic toàn batch. MVP không permanent delete.
## Privacy và supply chain
Không telemetry/network mặc định; logs local, retention và redaction khi export; không secrets. Lockfile, review license/dependency, audit, CI quyền tối thiểu. Update chỉ từ nguồn tin cậy và xác minh chữ ký; chưa có signing thì không auto-update.
## Báo lỗi
Chưa có kênh security chính thức; chủ dự án cần thiết lập kênh riêng trước public release. Không công khai dữ liệu nhạy cảm trong issue. Dừng release khi có nguy cơ mất dữ liệu hoặc bypass policy.


## Phase 3 read-only boundary — 2026-12-10

Phase 3 policy APIs are discovery, preview and approval-validation only. The backend catalog is default-deny and has no enabled production rule because extension, age, size or personal-folder location do not establish provenance. Candidate paths reject absolute, empty, oversized and traversal inputs. Approval binds session, scope, candidate IDs, target identities and expiry, and is single-use. Audit data is bounded and contains no file content. `mutation_enabled` is always false; no cleanup executor exists.

## Public repository và website
Website không có quyền native, không nhận dữ liệu thiết bị, không nhúng secret. Kiểm tra lịch sử Git trước public; nếu secret đã lộ phải thu hồi/rotate. Pages workflow chỉ xuất bản website/; không tải log/DB/fixture riêng tư lên artifact. Không load Pages trong privileged WebView.

## Phase 4 preparation boundary — 2026-12-11

- Transaction contracts, state transitions, quarantine manifest fields và
  restore validation hiện chỉ là logic thuần trong bộ nhớ. Chúng không mở,
  di chuyển, đổi tên, xóa hoặc khôi phục entry filesystem và chưa được expose
  thành mutation command.
- Restore validation yêu cầu transaction identity, manifest integrity digest và
  item IDs phải khớp; plan thay đổi hoặc không xác định sẽ bị từ chối.
- State machine chỉ mô hình hóa transition cho implementation tương lai, không
  tự cấp quyền thực thi. Phase 3 acceptance, threat-model review và fixture
  tests cô lập vẫn là gate bắt buộc trước mọi executor.

## Device intelligence boundary — 2026-12-11

Application Center remains read-only. Windows reads only uninstall metadata
from HKLM 32/64-bit and HKCU registry views with bounded enumeration, no
registry writes, uninstall commands, shell execution, startup changes or
private application data. Missing/invalid values remain unavailable; registry
access failures are counted and reported as partial coverage. Android uses
`PackageManager.getInstalledApplications(0)` through the existing JNI bridge,
does not request `QUERY_ALL_PACKAGES`, does not use ADB/root/Accessibility and
reports partial coverage because package visibility rules limit inventory.

- Capability và health lấy từ platform snapshot local read-only qua typed IPC.
  Metric thiếu vẫn ở trạng thái unavailable; không suy diễn health từ dữ liệu
  thiếu.
- UI mới không có process termination, network probing, upload, telemetry,
  shell execution hoặc mutation. Network/process/application intelligence chưa
  được triển khai khi chưa có bằng chứng platform và test riêng.

Continuation evidence:

- Process report uses bounded read-only metadata (`pid`, process name, CPU
  usage and memory) and does not read command lines/environment variables.
- Network report reads local interface counters only. It does not capture
  packets, scan ports, resolve external endpoints or upload observations.
- Android process enumeration is explicitly reported unsupported rather than
  presenting a partial list as the complete device process inventory.

Recovery simulation evidence:

- B05 simulation is test-only pure state/data logic. It models interrupted,
  journal failure, disk-full, revoked permission, destination conflict,
  duplicate, stale-target and partial-failure outcomes without opening or
  mutating filesystem paths.
- The simulation is not an executor, does not prove atomic filesystem moves,
  and does not authorize production cleanup or restore.

## M04 process intelligence security boundary — 2026-12-13

Process Explorer is read-only and bounded to 200 returned processes. It reads only PID, process name, creation-time identity evidence when the platform reports it, normalized CPU and memory size. Milan does not read command lines, environment variables, process memory, parent trees, thread details, credentials or private application data. Access-denied counts are unavailable unless the platform provides a trustworthy denominator; the UI does not convert that uncertainty into zero or full coverage.

PID values are not stable identities. The report uses `pid + start time` when available and does not calculate deltas between process samples. Android system-wide process enumeration is explicitly unsupported under the normal sandbox. No kill, suspend, restart, priority, affinity, shell, root, ADB, Accessibility or hidden-API operation is exposed.

## Unified diagnostic report boundary — 2026-12-13

The unified diagnostic report is an explicit, local, read-only collection of bounded summaries. It preserves unavailable and partial capability states, refuses incomplete storage aggregates, and carries recommendation evidence and coverage rather than inferred scores. The report does not add process lists, command lines, filesystem paths, packet capture, private application data, telemetry or upload. This contract is not runtime acceptance evidence and does not authorize any mutation.

Recommendations are descriptive only. Each typed recommendation records its read-only capability requirement and safety classification; the UI/backend expose no automatic execution path. Recommendation ordering and deduplication are deterministic so repeated evidence does not create extra actions or imply higher confidence.

## Deterministic automation and local history boundary — 2026-12-13

Automation evaluations are typed, versioned and evidence-backed descriptions only. They do not execute commands, schedule work, grant permissions, or create a background service. Missing metrics and unsupported/permission-gated capabilities remain explicit statuses rather than being treated as healthy or actionable.

Storage snapshot history is app-owned aggregate metadata with a fixed retention limit. Reads reject unknown schema fields, unsupported schema versions, malformed identities and duplicate snapshot IDs; corruption is surfaced as an error and is not silently repaired, deleted or reinterpreted. Snapshots contain no file contents or path lists.

On Windows, the portable profile commits snapshot history by renaming a newly created file handle to the fixed snapshot filename in the same pinned directory. Directory pins retain their original sharing restrictions throughout the commit. A busy history file blocks replacement. This native operation is limited to Milan's own storage history.

Assistant storage review issues a short-lived task ID without a path or a scan grant. A Windows folder choice creates the scope after the user selects a folder in the native picker. The task ID is consumed when the job starts. The review shows logical size and policy exclusions. Its optional persisted summary retains only aggregate metadata and conveys no scan grant after restart.
## Transaction path validation hardening — 2026-12-13

Cleanup plans and quarantine manifests now share a fail-closed relative-path
validator. It rejects drive-qualified paths, dot/dot-dot components, empty
components, NUL/control characters and oversized paths in addition to rooted
paths. This remains pure validation only; no cleanup, quarantine or restore
executor is exposed.
## App-owned snapshot history clearing — 2026-12-13

Settings may clear only Milan's app-owned aggregate snapshot history after an
explicit two-step confirmation. The command atomically replaces the known
app-owned JSON file with an empty validated history; it does not enumerate,
delete or modify user files, scan roots, cleanup candidates or quarantine data.
History clearing is exposed through a typed action request and exact backend
allowlist (`history.clear_app_owned` plus a fixed confirmation token). The UI
confirmation is therefore not the sole enforcement boundary; malformed or
unknown IPC requests fail closed before storage access.

## Milan Assistant V4 — 2026-12-13

- IPC của Trợ lý chỉ nhận query và ngôn ngữ. Chuỗi metadata trả về đi vào phần bằng chứng sau khi quyết định hành động. Các trường target/action tự thêm bị schema từ chối. Một worker đồng thời và sáu bước tối đa cho mỗi request giới hạn chi phí. Trace tùy chọn chỉ ghi thời lượng.
- Preview resolve candidate ID dựa trên job có sẵn trong Rust rồi đối chiếu rule được bật và scope. Approval kiểm tra thứ tự chính xác của cặp candidate–identity, session, thời hạn và replay. Audit từ chối bỏ qua selector chưa xác minh. Catalog hiện tắt tất cả rule. `mutationEnabled` luôn là `false`.
- Quyền native cũ tiếp tục áp dụng. Trợ lý hỗ trợ chuyển người dùng tới UI cấp scope, báo cáo và đánh giá tín hiệu theo yêu cầu. Xem [ma trận hành động](docs/ACTION_CAPABILITY_MATRIX.md) cho các gate còn mở.

## Milan V5 — 2026-12-13

- Loại hiệu lực duy nhất trong `confirm_milan_action` là thay đổi bảy lựa chọn app-owned đã ghi trong plan. Bộ xác nhận nhận ID, quyết định và cửa sổ hiện tại. Plan nhập từ IPC, câu shell, đường dẫn và giá trị thay thế không được chuyển tới adapter. Test bao phủ sai cửa sổ, hết hạn, quota và replay.
- Activity không lưu câu hỏi, đường dẫn, process arguments hoặc nội dung file. Rule signal chỉ đọc một bộ snapshot tại một thời điểm, có giới hạn ngưỡng và epoch hủy trước khi xuất kết quả vào lịch sử. Lịch trong phiên dùng màn đang hiển thị làm phạm vi chạy.
- Verification file bytes và move/restore thực chỉ được biên dịch trong Windows Rust tests. Test giữ nguyên file đích khi trùng tên và từ chối stale identity. Adapter fixture có khoảng giữa release pin và rename. Gate production yêu cầu thiết kế handle-based, revalidation và independent review.

## Milan V6 — 2026-12-13

- Rust cấp scope Windows sau lựa chọn ở hộp thoại native. Capability WebView cho dialog bị gỡ. IPC của picker chỉ nhận ngôn ngữ. Snapshot mới phân biệt ID từng lần cấp scope, còn bản ghi cũ đọc được và cần bỏ qua so sánh khi ID cũ có thể lặp.
- Preview OS xuất phát từ danh sách đích nội bộ. Windows kiểm tra AUMID và package. Android xác minh activity theo package visibility và trạng thái hệ thống. Dispatch nằm ngoài IPC production và cần gate Phase 6. Chỉ kiểm tra protocol chưa đủ chứng minh Settings handler. Package Android cần kiểm tra chữ ký trước khi ủy quyền chạy thật.
- Windows fixture giữ handle nguồn tới khi rename-by-handle trả kết quả, pin thư mục đích, từ chối reparse và đích đã tồn tại. Fixture recovery ghi và flush journal trước rename. Crash test giới hạn ở tiến trình thử, chưa mô phỏng mất điện thực. Phase 4 production vẫn yêu cầu mô hình đe dọa, nghiệm thu độc lập và cấp quyền theo đích.
- Hoạt động phiên chỉ ghi thống kê ngắn. Draft automation lưu loại điều kiện và ngưỡng đã kiểm tra. Quyền chạy, mẫu, lịch sử và cooldown trở về mặc định sau restart. Xem [hồ sơ review V6](docs/ASSISTANT_V6_ACCEPTANCE.md).

## Milan V7 — 2026-12-14

- Trên Windows, Rust chỉ tạo kế hoạch đọc nội dung từ ứng viên của job metadata hoàn tất và scope còn hạn do native picker cấp. IPC nhận ID job và ngôn ngữ. Hộp thoại native có quyết định độc lập, hết hạn sau 120 giây hoặc khi scope hết hạn, tùy mốc nào tới trước. Một worker xử lý mỗi lần bằng handle chỉ đọc, pin thư mục cha, kiểm tra identity, thuộc tính và link count. Giới hạn 32 tệp, 2 MiB/tệp, 32 MiB/lượt. So byte xác minh trùng sau bước hash lọc. Báo cáo nội bộ chỉ ghi nhóm, tên tương đối và bộ đếm.
- Kiểm tra có thể dừng giữa các lần đọc. File reparse, placeholder, đang có handle ghi xung đột, identity thay đổi và file có nhiều hard link bị bỏ qua hoặc từ chối. Quyền đọc kết thúc cùng lượt xác minh. Production cleanup/restore vẫn khóa. Android tiếp tục dùng SAF metadata trong phạm vi đã cấp.
- Android đưa fingerprint SHA-256 tập chứng chỉ hiện tại vào định danh đích preview, cùng package, activity và thời điểm cài. Danh tính nhà phát hành và nghiệm thu từng đích vẫn là gate riêng. Windows Settings cần bằng chứng handler đúng package. Các adapter dispatch tiếp tục nằm ngoài danh sách lệnh IPC production.
- Nhắc khi mở app chỉ lưu lựa chọn kiểm tra hoặc báo cáo. Cần xác nhận trong phiên mới và giới hạn một yêu cầu đồng thời trong luồng nhắc. Các quyền tạm và bản báo cáo của lần kiểm tra không lưu qua restart.
- OSV so 422 gói Rust đã khóa, phát hiện cảnh báo ngừng bảo trì `RUSTSEC-2026-0543` cho `chrono 0.4.45` không được bật trong dependency graph hiện hành. `npm audit` báo 0. [Bằng chứng V7 và các gate](docs/V7_ACCEPTANCE.md)

## Milan V8 — 2026-12-14

- Provider cục bộ là nguồn đề xuất. Rust xác minh schema, enum, capability, hạng kết quả, ngân sách và trạng thái trước khi dùng collector. Provider không có IPC hay token phê duyệt hành động.
- Adapter Windows có endpoint IPv4 loopback cố định, tắt proxy, redirect, cookie và xác thực tự động. Khóa runtime nằm trong môi trường tiến trình và không trả về WebView. Chế độ model tắt mặc định và cần tùy chọn trong phiên.
- Prompt chỉ chứa câu hỏi, danh mục công cụ và quan sát rút gọn. Tên tệp, tên tiến trình, đường dẫn, PID và nội dung dữ liệu không đi vào quan sát của provider. Context giới hạn trong RAM, hết hạn sau 120 giây và đối chiếu lại PID/thời điểm mở tiến trình. Xóa cuộc trò chuyện thu hồi preview app-owned chưa dùng cùng cửa sổ.
- Điều hướng OS, cleanup, restore và đọc nội dung file tiếp tục dùng các gate V7. [Thiết kế và nghiệm thu V8](docs/V8_AGENT_ACCEPTANCE.md)

## Milan V9 — 2026-12-14

- Runtime Windows do Milan khởi tạo từ đường dẫn D cố định. Rust kiểm hash GGUF và các binary/DLL pin theo gói phát hành. Model không thể chọn executable, tham số hay môi trường chạy. Job Object giữ một child đã tạo suspended, giới hạn commit và thu hồi đúng job khi hủy, rảnh hoặc app đóng.
- Endpoint được xác minh là listener IPv4 loopback của PID có process handle thuộc Milan. Bearer key ngẫu nhiên chỉ trong bộ nhớ và môi trường của child. WinHTTP vẫn tắt proxy và redirect. Runtime chạy offline, tắt agent, Web UI và log trong ứng dụng. Milan không yêu cầu khóa cloud.
- Tool call dùng schema có allowlist. Trạng thái kết thúc đi riêng. Rust dùng phạm vi đã nêu và quan sát thật để kiểm danh mục, hạng, kế hoạch và ngân sách. Các quyền đọc nội dung, hiệu lực OS và cleanup/restore có các gate riêng. WebView2 và storage snapshot có hồ sơ D tách dữ liệu cũ. File snapshot tạm được tạo mới, không ghi vào một đường dẫn tạm đã tồn tại. [V9](docs/V9_LOCAL_AI.md)

## Milan V9.5 — 2026-12-14

- Các màn hình dùng cùng cổng typed cho chọn thư mục, xác nhận, hủy và điều hướng. Giao diện Trợ lý chỉ trình bày trạng thái và bằng chứng đã trả từ Rust. Hai IPC chẩn đoán mới chỉ đọc metadata của bản cài model hoặc thư mục lịch sử của Milan trong cửa sổ `main`.
- Rust tuần tự hóa đọc, cập nhật và xóa lịch sử tổng hợp trong tiến trình. Lịch sử giới hạn 20 bản và 512 KiB đầu vào. Ghi vẫn thay thế nguyên tử trên cùng ổ, lỗi trả theo bước và mã hệ điều hành. Pin tổ tiên và cấm thay thế thư mục được giữ khi commit trên D. Rust mở chia sẻ ghi ở thư mục cuối sau khi đã tạo tệp tạm bằng handle độc quyền và xác minh lại identity. Đường dẫn và nội dung quét không đưa vào lỗi. Profile nghiệm thu theo chuỗi `review-` và 32 ký tự hex chỉ trỏ tới thư mục thử đã tạo sẵn dưới `D:\MilanTools\temp`. [Hồ sơ V9.5](docs/V95_ATLAS_CORE.md)

## Milan V10 — 2026-12-14

- Các mode dùng đường dẫn cố định nội bộ và tài sản đã kiểm SHA-256. Phiên AI dùng một child trong Job Object và chỉ gửi yêu cầu đến listener của child đó trên loopback. Model trả về các trường enum, còn Rust kiểm quyền đọc, capability, hạng, ngân sách và điều kiện. Bước phụ thuộc thiếu số đo có trạng thái riêng. Khi chuyển model, Milan chỉ khởi động child mới sau khi handle xác nhận child trước đã thoát.
- Mô hình nhận số đo giới hạn và trạng thái, không nhận tên tệp, tên ứng dụng, PID hay đường dẫn từ collector. Chọn thư mục, đọc nội dung và thao tác native tiếp tục theo các gate xác nhận của người dùng. [Hồ sơ V10](docs/V10_ADAPTIVE_LOCAL_AI.md)
- Tham chiếu ứng dụng đã cài chỉ giữ tối đa ba mục trong phiên tối đa 120 giây. Rust đọc danh mục lại, đối chiếu nguồn, identity, tên và phiên bản khi người dùng hỏi theo thứ tự. Tham chiếu chỉ cấp ngữ cảnh cho một phép đọc metadata. Nó không chuyển thành target hoặc quyền mở ứng dụng.

## Milan V11 · Delegation, foreground và profile — 2026-12-14

- Timer nằm trong bộ nhớ của tiến trình, tối đa một đối tượng chạy. Cửa sổ `main` chỉ gửi lại ID preview và quyết định từ thẻ xác nhận. Backend khóa operation và tham số, hủy quyền sau 120 giây, tiêu thụ đúng một lần, so lại ID và trạng thái sống của timer khi hủy. Xóa hội thoại thu hồi preview. Tool model chỉ có đường đọc.
- Audio lấy read-only snapshot. Foreground chỉ xác minh cửa sổ của Milan. Phép đọc có điều kiện không nhận effect, file path hay đích mới. Acknowledgement của một adapter chưa đủ để ghi nhận hậu điều kiện của effect.
- Desktop profile được chọn bằng cấu hình có chủ đích. Windows ghim thư mục local, từ chối reparse, cấu hình lỗi và WebView override trỏ phạm vi khác. Cấu hình app-owned giữ nguyên trong tiến trình đến khi thoát. Profile được chọn trước khi WebView tạo dữ liệu.
- Mở rộng sang UIA, screenshot/OCR, browser integration, input và quyền theo task cần threat review riêng. Giữ các gate Windows VM, Android device, production cleanup và restore. [Computer Use](docs/COMPUTER_USE_SECURITY.md) · [Android](docs/MOBILE_USE_FEASIBILITY.md)

## V11 continuation · Ghi chú tạm — 2026-12-17

- Windows có một action UIA giới hạn trong cửa sổ ghi chú mới của tiến trình Milan do backend tạo. Kế hoạch chứa đúng một dòng văn bản, có thể xem trước và chỉ bắt đầu từ xác nhận ngoài chat. Điều phối kiểm class, HWND, PID, foreground, loại control, trạng thái password và thời hạn. Worker đọc lại sau mỗi hiệu lực và không tự lặp hiệu lực.
- Stop hoặc revoke chặn các bước tiếp theo. Nếu hiệu lực đã gửi và hậu kiểm thất bại, receipt nêu bước cuối đã quan sát. Activity lưu loại task/kết quả, còn văn bản chỉ sống trong cửa sổ ghi chú và cuộc trò chuyện của phiên.
## V11 Advanced · Pilot host và Qwen UIA — 2026-12-17

- Chủ dự án duyệt chuẩn bị hai pilot host sau fixture. Người dùng trực tiếp xác nhận từng lượt trong Milan. Hạn preview 120 giây và marker theo hành động trong hồ sơ đã ghim chặn lượt lặp. Notepad giới hạn image System32 đã xác minh, cửa sổ mới, editor trống và một chuỗi tổng hợp. Thử Core Audio ghim một endpoint và kiểm trạng thái trước khôi phục. [Quyết định về nghiệm thu host](docs/V11_HOST_ACCEPTANCE_ADR.md)
- Qwen chỉ nhận trạng thái typed và các lựa chọn được phép. Danh tính cửa sổ, nội dung, tham số thao tác và read-back nằm trong backend. Điều phối có deadline riêng và chặn bước kế tiếp khi người dùng dừng. Kết quả bất định không được thử lại. [Threat model](docs/COMPUTER_USE_SECURITY.md)

## Milan V12 · Metadata search

Search thêm bộ lọc vào walker đã được cấp scope. Tên, phần mở rộng, số byte và mốc thời gian chỉ là tiêu chí. Backend dùng ID scope đã cấp với cùng pin Windows hoặc kiểm grant SAF. Không có path IPC mới, stream nội dung mới hoặc quyền manifest mới. Kết quả giữ tối đa 100 mục, báo lỗi traversal/cancel và giữ tên tệp trong job theo phiên. Mở file, ghi, đổi tên và cleanup cần gate riêng. [Storage và cleanup](docs/STORAGE_AND_CLEANUP_ARCHITECTURE.md)

`system.applications.storage.read` xếp hạng từ báo cáo ứng dụng chỉ đọc có sẵn. Rust chuẩn hóa tên hiển thị và kiểm lại nguồn, định danh, tên và phiên bản khi đối chiếu theo hạng. Planner cục bộ nhận ID công cụ và trạng thái bước. Tên ứng dụng và số liệu dung lượng được đưa trực tiếp vào kết quả để hiển thị. [Ma trận hành động](docs/ACTION_CAPABILITY_MATRIX.md)

## Milan V13 · Sinh văn bản cục bộ

Route Chat gửi văn bản đến runtime offline đã ghim qua kết nối loopback hiện có. Payload Chat không chứa tool schema. Backend nhận delta văn bản từ SSE có ngân sách và trạng thái kết thúc, chặn tool call trong delta và bỏ trường reasoning. React chỉ trình bày văn bản, sự kiện gắn mã yêu cầu hiện hành. Ngữ cảnh Chat trong RAM tách khỏi receipt thiết bị. Clear thu hồi preview và yêu cầu dừng tiến trình model do Milan sở hữu. [Threat model AI](docs/AI_THREAT_MODEL.md) · [Quyền riêng tư](docs/MEMORY_AND_PRIVACY.md)
