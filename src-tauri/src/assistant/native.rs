//! Native target resolution can run from the Assistant. Actual activation is
//! held behind the Phase 6 target-specific approval gate, outside all IPC.
use super::{Language, StepStatus};
use serde::Serialize;

#[cfg(target_os = "android")]
mod android;
#[cfg(windows)]
mod windows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppTarget {
    Calculator,
    Chrome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTarget {
    App(AppTarget),
    Wifi,
    Bluetooth,
    Battery,
    Storage,
    Display,
    AppDetails,
    Network,
}

impl NativeTarget {
    pub fn parse(clause: &str) -> Option<Self> {
        let clause = clause
            .strip_prefix("please ")
            .or_else(|| clause.strip_prefix("hay "))
            .unwrap_or(clause);
        Some(match clause {
            "mo chrome" | "mo ung dung chrome" | "open chrome" | "open app chrome"
            | "launch chrome" => Self::App(AppTarget::Chrome),
            "mo may tinh"
            | "mo ung dung may tinh"
            | "open calculator"
            | "open app calculator"
            | "launch calculator" => Self::App(AppTarget::Calculator),
            "mo cai dat wifi"
            | "mo cai dat wi fi"
            | "open wifi settings"
            | "open wi fi settings" => Self::Wifi,
            "mo cai dat bluetooth" | "open bluetooth settings" => Self::Bluetooth,
            "mo cai dat pin" | "open battery settings" => Self::Battery,
            "mo cai dat luu tru" | "open storage settings" => Self::Storage,
            "mo cai dat man hinh" | "open display settings" => Self::Display,
            "mo chi tiet ung dung milan" | "open milan app details" => Self::AppDetails,
            "mo cai dat mang" | "open network settings" => Self::Network,
            _ => return None,
        })
    }

    fn name(self, l: Language) -> &'static str {
        match self {
            Self::App(AppTarget::Calculator) => l.text("Máy tính", "Calculator"),
            Self::App(AppTarget::Chrome) => "Google Chrome",
            Self::Wifi => "Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Battery => l.text("Cài đặt pin", "Battery settings"),
            Self::Storage => l.text("Cài đặt lưu trữ", "Storage settings"),
            Self::Display => l.text("Cài đặt màn hình", "Display settings"),
            Self::AppDetails => l.text("Chi tiết ứng dụng Milan", "Milan app details"),
            Self::Network => l.text("Cài đặt mạng", "Network settings"),
        }
    }

    pub(super) fn preview(self, language: Language) -> NativePreview {
        NativePreview {
            target: self.name(language),
            effect: if matches!(self, NativeTarget::App(_)) {
                language.text(
                    "Yêu cầu hệ điều hành mở ứng dụng này.",
                    "Ask the OS to open this app.",
                )
            } else {
                language.text(
                    "Mở trang để bạn xem và tự quyết định mọi thay đổi.",
                    "Open the page for you to review and decide on any changes.",
                )
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeAvailability {
    Resolved,
    #[cfg(not(target_os = "android"))]
    Unsupported,
    #[cfg(windows)]
    ProtocolOnly,
    Unavailable,
}

impl NativeAvailability {
    pub fn status(self, l: Language) -> (StepStatus, &'static str) {
        match self {
            Self::Resolved => (StepStatus::Blocked, l.text(
                "Đã kiểm tra đích. Cần phê duyệt riêng trước khi Milan gửi yêu cầu cho hệ điều hành.",
                "Target checked. Separate authorization is required before Milan can send this request to the OS.",
            )),
            #[cfg(not(target_os = "android"))]
            Self::Unsupported => (StepStatus::Unsupported, l.text(
                "Milan chưa có cách mở đích này đã được xác minh trên nền tảng hiện tại.",
                "Milan has no verified way to open this target on this platform.",
            )),
            #[cfg(windows)]
            Self::ProtocolOnly => (StepStatus::Partial, l.text(
                "Windows báo có thể xử lý liên kết này. Milan chưa xác minh được liên kết sẽ mở đúng ứng dụng Cài đặt.",
                "Windows can handle this link. Milan could not verify the link is routed to the Windows Settings app.",
            )),
            Self::Unavailable => (StepStatus::Unavailable, l.text(
                "Hệ điều hành chưa xác nhận đích khả dụng. Ứng dụng hoặc trang có thể bị ẩn, bị tắt hoặc chưa được cài.",
                "The OS could not verify this target. The app or page may be hidden, disabled, or missing.",
            )),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativePreview {
    target: &'static str,
    effect: &'static str,
}

pub fn preview(
    app: &tauri::AppHandle,
    target: NativeTarget,
    language: Language,
) -> (NativeAvailability, NativePreview) {
    #[cfg(windows)]
    let resolution = {
        let _ = app;
        windows::resolve(target)
    };
    #[cfg(target_os = "android")]
    let resolution = android::resolve(app, target);
    #[cfg(not(any(windows, target_os = "android")))]
    let resolution: Result<String, NativeAvailability> = {
        let _ = app;
        Err(NativeAvailability::Unsupported)
    };
    let availability = match resolution {
        Ok(_) => NativeAvailability::Resolved,
        Err(reason) => reason,
    };
    (availability, target.preview(language))
}
