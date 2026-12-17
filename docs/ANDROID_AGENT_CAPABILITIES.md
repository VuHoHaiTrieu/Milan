# Phạm vi Android Agent

Android hiện build ARM64 và có adapter đọc thiết bị theo scope, SAF cho metadata, đọc thông tin ứng dụng theo package visibility và audio theo nền tảng. React có Chat route chia sẻ giao diện. Qwen runtime portable chỉ chạy Windows. Trên Android, Chat báo chưa có provider cục bộ, còn các capability Thiết bị dùng adapter hiện có. Cần thiết bị được duyệt để kiểm picker, thu hồi quyền, audio, bàn phím ảo và TalkBack.

Ưu tiên Intent chính thức với đích typed và scope người dùng cấp. MediaProjection cần consent cùng trạng thái quan sát rõ. Chính sách Play hạn chế tự động hóa tự chủ dùng AccessibilityService, với ngoại lệ hẹp cho công cụ hỗ trợ người khuyết tật đủ điều kiện. Milan là trợ lý đa năng nên hướng nghiệm thu là các API chính thức và luồng người dùng thực hiện bước cần xác nhận. [Google Play AccessibilityService](https://support.google.com/googleplay/android-developer/answer/10964491) · [Mobile feasibility](MOBILE_USE_FEASIBILITY.md)
