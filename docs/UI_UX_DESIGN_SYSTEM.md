# Milan UI/UX Design System — Phase 2.5 checkpoint

## Mục tiêu

Milan Device Atlas là giao diện local-first, gọn, dễ đọc và không làm
người dùng hiểu nhầm rằng chức năng chưa triển khai đang hoạt động. Checkpoint
này chỉ bao gồm app shell, brand concept, design tokens, dashboard responsive và
lối vào Storage Analyzer; không thay đổi phạm vi hoặc quyền của Phase 2.

## Design tokens

- Primary: `#285C3D`; accent: `#C9F3A8`.
- Graphite: `#111815`; nền sáng: `#F2F4EE`.
- Warning: `#D79B31`; critical: `#DC4C4C`.
- Spacing: 4 / 8 / 12 / 16 / 24 / 32 px.
- Radius: 8–12 px; system fonts; không tải tài nguyên từ CDN.
- Trạng thái được truyền bằng nhãn, biểu tượng và màu; không dùng màu đơn độc.

## Responsive contract

- 320–599 px: một cột và bottom navigation.
- 600–1023 px: lưới hai cột khi đủ không gian.
- Từ 1024 px: sidebar thu gọn được về sau; hiện tại sidebar giữ chiều rộng nhỏ,
  lưới linh hoạt và không ép nội dung vượt viewport.
- Touch target mục tiêu tối thiểu 48 px ở mobile; hỗ trợ safe-area và reduced motion.

## Trạng thái dữ liệu

Dashboard hiển thị loading, error, stale và unavailable bằng text rõ ràng. Android
metadata chỉ được hiển thị khi runtime nhận diện Android; Windows không hiển thị
Android API/ABI. Storage Analyzer giữ nguyên các trạng thái picker, progress,
partial, cancellation, empty và error từ dữ liệu thật.

## Phạm vi còn lại

Bộ component đầy đủ, screenshot native Windows/Android và đo performance phải
được review riêng. Browser preview không thay thế nghiệm thu native runtime.

## Atlas Core brand

`docs/design-reference/01-app-icon.svg` là master reference. Bản runtime được
triển khai thành `src/assets/atlas-core.svg`, favicon, Tauri Windows PNG/ICO và
Android adaptive icon. Các PNG layout trong `docs/design-reference/` chỉ là
visual reference; số liệu trong đó không đi vào production. Không có tuyên bố
đăng ký hoặc xác minh pháp lý thương hiệu.

## V12 · Form và dữ liệu

atlas.css là nguồn token màu, font, độ bo, khoảng cách, focus và touch target. View dùng chung Button, Dialog, Badge, Pagination và AtlasIcon. Control HTML giữ label, Tab/Enter/Space, disabled và focus-visible. Select dùng mũi tên CSS theo theme và fallback native trong chế độ tương phản cao của hệ điều hành. Checkbox dùng dấu checked, control role switch đổi vị trí nút trượt. Fieldset đồng bộ trạng thái disabled theo job.

Form tìm tệp tự xếp cột theo không gian thật. Đơn vị MB và điều kiện ngày có label. Danh sách phân trang và xuống dòng đường dẫn dài. Dung lượng do bộ cài cung cấp được đánh dấu ước tính. Cảnh báo partial, lỗi và dữ liệu thiếu đều có chữ. [Kiểm toán ảnh](UI_UX_AUDIT.md)
