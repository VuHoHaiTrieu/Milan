# Android Mobile Use · API, quyền và tính khả thi

Ngày 14/12/2026. V11 ưu tiên Android APIs, app integration và các luồng system/user-mediated. Android Foundation vẫn cần APK chạy trên thiết bị hoặc emulator được cấp phép.

| Nhóm | Hiện có và bước nghiệm thu |
| --- | --- |
| App inventory và launch | PackageManager chịu package visibility. Bridge V10 preview resolve Chrome, Calculator và Settings có component rõ ràng, ghi identity theo package quan sát. Cần trust policy cho signer, hẹp theo đích, explicit activation receipt và phê duyệt. Xác minh trường “không nhìn thấy” riêng với “chưa cài”. [Package visibility](https://developer.android.com/training/package-visibility) |
| Audio | `MainActivity.milanReadMediaVolume` đọc `STREAM_MUSIC` index/max và mute. Rust kiểm range. Không phát âm thanh hoặc đổi volume. Nghiệm thu trên thiết bị ở vài mức do người thử chủ động đặt, bao gồm mute/unavailable. [AudioManager](https://developer.android.com/reference/android/media/AudioManager) |
| Settings và brightness | Tiếp tục route đến system panels hoặc Settings hợp lệ cho phần nền tảng hạn chế. App brightness và system brightness có scope riêng. Receipt mở panel phải phân biệt với trạng thái thay đổi được đọc lại. [Settings.Panel](https://developer.android.com/reference/android/provider/Settings.Panel) |
| Timer, alarm, calendar | Timer Rust chia sẻ theo phiên. Có thể đánh giá system intents để người dùng thiết lập Clock/Calendar và kiểm hệ điều hành có handler. Luồng exact alarm nền có quyền và lifecycle riêng. [Common intents](https://developer.android.com/guide/components/intents-common) · [Exact alarms](https://developer.android.com/about/versions/14/changes/schedule-exact-alarms) |
| Background jobs | Đánh giá WorkManager cho trì hoãn/quy tắc thích hợp, với constraints, missed run, quyền notifications và khả năng thu hồi. Không dùng lịch xấp xỉ để cam kết báo thức chính xác. [WorkManager](https://developer.android.com/develop/background-work/background-tasks/persistent/getting-started/define-work) |
| SAF và MediaStore | SAF read URI scope, giới hạn grant, progress, cancel và JVM regression. Nghiệm thu picker và revoked grant trên thiết bị, Android Back. MediaStore hoặc content write cần scope và approval riêng. [SAF](https://developer.android.com/training/data-storage/shared/documents-files) |
| MediaProjection | Feasibility riêng. Android 14+ yêu cầu consent mỗi capture session và cấu hình foreground service phù hợp. Dừng khi người dùng thu hồi, buffer nhỏ và không lưu mặc định. Không dùng capture để nhập liệu. [MediaProjection](https://developer.android.com/media/grow/media-projection) |
| AccessibilityService | Chính sách Google Play cấm dùng API để một ứng dụng phổ thông tự khởi tạo, lập kế hoạch và thực thi hành động hoặc quyết định. Milan là general assistant. V11 hoãn phương án này cho autonomous Mobile Use và ưu tiên official/explicit Intents hoặc thao tác người dùng xác nhận. Mọi use case thực sự khác cần ADR và đánh giá phân phối trước. [Google Play AccessibilityService](https://support.google.com/googleplay/android-developer/answer/10964491?hl=en) |

## Nghiệm thu Android

1. Chủ dự án chỉ định thiết bị/emulator, phiên bản Android và quyền cài APK thử. Chạy AudioManager, timer và SAF trên dữ liệu tổng hợp; thu hồi grant và kiểm trạng thái lỗi. Đo tác động sau rotate, Android Back, background/restore và restart.
2. Trên đích được phê duyệt, thử explicit intent đúng component và signer, cùng một ca không hiện diện/không có handler. Kiểm effect trên màn hình. Chụp chỉ khi đã đồng ý và fixture không chứa dữ liệu cá nhân.
3. Đo TalkBack, touch target, UI và IME VI/EN riêng. Handoff Settings/Clock/Calendar yêu cầu người dùng xác nhận ở OS nếu cần; không dùng quyền đặc biệt hoặc giải pháp ngoài API production được hỗ trợ.

Công cụ ADB trong môi trường phát triển ở D. Số thiết bị kết nối tại kiểm tra V11 là 0. APK test-signed, build và JVM tests cung cấp bằng chứng tĩnh và fixture. [Bằng chứng checkpoint](PROJECT_STATUS.md)
