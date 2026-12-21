//! Native targets are parsed as closed values. Activation requires the task registry's consent.
use super::{Language, StepStatus};
use serde::Serialize;

#[cfg(target_os = "android")]
mod android;
#[cfg(windows)]
pub(super) mod windows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppTarget {
    Calculator,
    Chrome,
    Edge,
    Browser,
    Explorer,
    Notepad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTarget {
    App(AppTarget),
    Settings,
    Sound,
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
        let open = [
            "mo ",
            "open ",
            "launch ",
            "start ",
            "bring up ",
            "khoi chay ",
        ]
        .iter()
        .find_map(|prefix| clause.strip_prefix(prefix));
        if let Some(destination) = open {
            let destination = super::strip_one_prefix(destination, &["the "]);
            match destination {
                "chrome"
                | "google chrome"
                | "app chrome"
                | "ung dung chrome"
                | "ung dung google chrome" => return Some(Self::App(AppTarget::Chrome)),
                "calculator" | "calculator app" | "app calculator" | "ung dung may tinh" => {
                    return Some(Self::App(AppTarget::Calculator));
                }
                "edge" | "microsoft edge" => return Some(Self::App(AppTarget::Edge)),
                "trinh duyet" | "trinh duyet web" | "browser" | "web browser" => {
                    return Some(Self::App(AppTarget::Browser));
                }
                "file explorer" | "windows explorer" | "explorer" | "trinh quan ly tep" => {
                    return Some(Self::App(AppTarget::Explorer));
                }
                "notepad" | "so tay notepad" => return Some(Self::App(AppTarget::Notepad)),
                _ => {}
            }
        }
        let destination = ["mo ", "open ", "go to ", "di toi ", "show ", "xem "]
            .iter()
            .find_map(|prefix| clause.strip_prefix(prefix))?;
        Self::parse_settings(destination)
    }

    pub(super) fn parse_settings(destination: &str) -> Option<Self> {
        let destination = super::strip_one_prefix(destination, &["the "]);
        Some(match destination {
            "cai dat"
            | "cai dat may tinh"
            | "cai dat windows"
            | "cai dat he dieu hanh"
            | "settings"
            | "windows settings"
            | "system settings"
            | "settings app" => Self::Settings,
            "cai dat am thanh" | "cai dat am luong" | "sound settings" | "audio settings" => {
                Self::Sound
            }
            "cai dat wifi" | "cai dat wi fi" | "wifi settings" | "wi fi settings" => Self::Wifi,
            "cai dat bluetooth" | "bluetooth settings" => Self::Bluetooth,
            "cai dat pin" | "battery settings" => Self::Battery,
            "cai dat luu tru" | "storage settings" => Self::Storage,
            "cai dat man hinh" | "display settings" => Self::Display,
            "chi tiet ung dung milan" | "milan app details" => Self::AppDetails,
            "cai dat mang" | "network settings" => Self::Network,
            _ => return None,
        })
    }

    pub(super) fn name(self, l: Language) -> &'static str {
        match self {
            Self::App(AppTarget::Calculator) => l.text("Máy tính", "Calculator"),
            Self::App(AppTarget::Chrome) => "Google Chrome",
            Self::App(AppTarget::Edge) => "Microsoft Edge",
            Self::App(AppTarget::Browser) => l.text("Trình duyệt", "Web browser"),
            Self::App(AppTarget::Explorer) => l.text("Trình quản lý tệp", "File Explorer"),
            Self::App(AppTarget::Notepad) => "Notepad",
            Self::Settings => l.text("Cài đặt Windows", "Windows Settings"),
            Self::Sound => l.text("Cài đặt âm thanh", "Sound settings"),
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
