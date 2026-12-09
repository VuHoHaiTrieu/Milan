# Tiêu chuẩn mã nguồn
Rust fmt/clippy/test; TypeScript strict, lint/typecheck/Vitest. Không unwrap/panic trên input hoặc lỗi I/O thông thường. Typed errors, context an toàn, không log secrets. DTO rõ ràng, validate backend, không any tùy tiện. Feature modules, pure domain functions, adapters mockable; không overengineering. Dependency phải có lý do, license tương thích, lockfile. Không sửa generated code bằng tay nếu có generator. Không hardcode user paths, không blocking UI. Test fixtures deterministic, không dùng dữ liệu thật. Comment giải thích lý do và invariant, không lặp code. Tên code tiếng Anh; UI dịch qua locale. Không commit build output, credentials, DB/log cá nhân.


## Website
HTML semantic, CSS responsive, JS tối thiểu, relative links; không import native IPC. Không thêm framework web thứ hai nếu chưa có ADR.
