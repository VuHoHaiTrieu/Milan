# Chính sách bảo mật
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


## Public repository và website
Website không có quyền native, không nhận dữ liệu thiết bị, không nhúng secret. Kiểm tra lịch sử Git trước public; nếu secret đã lộ phải thu hồi/rotate. Pages workflow chỉ xuất bản website/; không tải log/DB/fixture riêng tư lên artifact. Không load Pages trong privileged WebView.
