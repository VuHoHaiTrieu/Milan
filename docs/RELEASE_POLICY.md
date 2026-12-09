# Phát hành
SemVer, changelog, tag sau review; 0.x cho giai đoạn thử nghiệm. Build từ lockfiles, CI quyền tối thiểu, kiểm tra dependency/license, artifact hash và nguồn phân phối chính thức. Không publish tự động khi chưa duyệt. Ký ứng dụng/update khi có điều kiện; không tự cập nhật unsigned. Không hướng dẫn tắt SmartScreen/bảo mật. Kiểm thử installer/uninstaller, upgrade/migration, rollback dữ liệu phù hợp. Không xóa dữ liệu người dùng khi uninstall nếu chưa xác nhận. P4 cần review độc lập trước public release. Chi phí signing/store có thể phát sinh; miễn phí sử dụng không đồng nghĩa miễn phí phân phối. Chưa có release hoặc chứng chỉ.


## Website release
Pages deploy riêng với binary; chỉ upload website/. Kiểm tra link, trạng thái tính năng, privacy và quyền CI. Public source cần duyệt license và kiểm tra secrets/history. Không công bố binary chưa đạt gate. Xem WEBSITE_AND_GITHUB_PAGES.md.
