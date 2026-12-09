# Website và GitHub Pages
## Mục tiêu
Website công khai miễn phí giới thiệu Milan, hướng dẫn cài đặt, trạng thái hỗ trợ, privacy, liên kết source/issues/releases. Không phải ứng dụng quản lý hệ thống chạy trong browser. Không account, analytics, CDN bắt buộc hoặc backend. Không yêu cầu người dùng tải file cá nhân lên web.
## Thiết kế
HTML/CSS/JS tĩnh trong website/, responsive, keyboard accessible, VI/EN theo nhu cầu; ưu tiên HTML semantic. Dùng relative URLs để chạy tại /milan/ và local preview. Không hardcode username chưa biết. Không dùng nội dung remote trong Tauri WebView. Không quảng cáo tính năng chưa có; download page ghi chưa phát hành nếu chưa có release.
## W0 — website nền tảng
Sau khi chủ dự án duyệt: tạo index, guide, download, privacy; link repo chỉ khi biết URL thật; kiểm tra mobile/desktop, link và accessibility. Website có thể phát triển độc lập P0–P4. Không publish nếu chưa được phép.
## Deploy
Chủ dự án tạo repo GitHub, duyệt license và public visibility; kiểm tra secrets, lịch sử Git, dữ liệu cá nhân trước push. Settings → Pages → Source: GitHub Actions. Workflow pages.yml build/validate static content, upload đúng website/ bằng Pages artifact, deploy qua environment github-pages. Quyền contents:read, pages:write, id-token:write chỉ ở job cần thiết; pin action đáng tin cậy. Dùng workflow_dispatch ban đầu, không tự publish. URL dự kiến https://<username>.github.io/milan/; xác minh URL thật sau deploy. Không xuất bản docs nội bộ hoặc repository root dưới dạng website.
## Phân phối
GitHub Releases lưu installer theo OS/architecture, checksum SHA-256, release notes, hướng dẫn xác minh và giới hạn. Website link đến release chính thức, không chứa installer trong Pages. Không hướng dẫn bỏ qua SmartScreen; checksum không thay thế chữ ký. Không auto-update unsigned. Chưa có repo URL, release, signing hoặc deploy thực tế. GitHub free có giới hạn dịch vụ; signing/store có thể tốn phí.
## Gate
W0 local: link hợp lệ, không claim giả, không dữ liệu nhạy cảm, không request ngoài không cần thiết. W1 public: owner duyệt, Pages deploy thành công và kiểm tra URL thật. Release binary là gate riêng theo RELEASE_POLICY.md.

