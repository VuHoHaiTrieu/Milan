import type { CapabilityStatus, HealthFinding } from "./device";

export type PresentationLanguage = "vi" | "en";

const capabilityNames: Record<string, [string, string]> = {
  cpu: ["CPU", "CPU"],
  memory: ["Bộ nhớ", "Memory"],
  storage: ["Lưu trữ", "Storage"],
  battery: ["Pin", "Battery"],
  network: ["Mạng", "Network"],
  applications: ["Ứng dụng", "Applications"],
  processes: ["Tiến trình", "Processes"],
  "process-explorer": ["Tiến trình", "Processes"],
  gpu: ["Đồ họa", "Graphics"],
};

const capabilityStatuses: Record<CapabilityStatus, [string, string]> = {
  supported: ["Được hỗ trợ", "Supported"],
  partiallySupported: ["Hỗ trợ một phần", "Partially supported"],
  permissionRequired: ["Cần quyền", "Permission required"],
  unsupported: ["Không hỗ trợ", "Unsupported"],
  unavailable: ["Chưa khả dụng", "Unavailable"],
  error: ["Lỗi", "Error"],
};

const batteryValues: Record<string, [string, string]> = {
  ac: ["Bộ sạc AC", "AC power"],
  usb: ["USB", "USB"],
  wireless: ["Không dây", "Wireless"],
  dock: ["Đế sạc", "Dock"],
  none: ["Không cắm nguồn", "Not plugged in"],
  charging: ["Đang sạc", "Charging"],
  charging_or_full: ["Đang sạc hoặc đầy", "Charging or full"],
  discharging: ["Đang dùng pin", "Discharging"],
  not_charging: ["Không sạc", "Not charging"],
  full: ["Đầy", "Full"],
  unknown: ["Chưa rõ", "Unknown"],
  good: ["Tốt", "Good"],
  overheat: ["Quá nhiệt", "Overheating"],
  dead: ["Hỏng", "Dead"],
  over_voltage: ["Quá điện áp", "Over-voltage"],
  unspecified_failure: ["Lỗi không xác định", "Unspecified failure"],
  cold: ["Nhiệt độ thấp", "Cold"],
};

const applicationSources: Record<string, [string, string]> = {
  "android:PackageManager": ["Android Package Manager", "Android Package Manager"],
  "windows:registry": ["Windows Registry", "Windows Registry"],
  "windows:uninstall": ["Windows installed-app registry", "Windows installed-app registry"],
  HKLM64: ["Toàn máy (64-bit)", "All users (64-bit)"],
  HKLM32: ["Toàn máy (32-bit)", "All users (32-bit)"],
  HKCU: ["Tài khoản hiện tại", "Current user"],
  fixture: ["Dữ liệu kiểm thử", "Test fixture"],
};

const severities: Record<string, [string, string]> = {
  info: ["Thông tin", "Info"],
  low: ["Thấp", "Low"],
  medium: ["Trung bình", "Medium"],
  high: ["Cao", "High"],
  warning: ["Cảnh báo", "Warning"],
  critical: ["Nghiêm trọng", "Critical"],
};

const policyValues: Record<string, [string, string]> = {
  "known-app-cache.v1": ["Bộ nhớ đệm ứng dụng đã biết", "Known application cache"],
  "known-app-temp.v1": ["Tệp tạm ứng dụng đã biết", "Known application temporary files"],
  "large-file-review.v1": ["Tệp lớn cần xem xét", "Large file review"],
  "archive-review.v1": ["Tệp nén cần xem xét", "Archive review"],
  candidate: ["Đề xuất xem xét", "Review candidate"],
  excluded: ["Đã loại trừ", "Excluded"],
  high: ["Cao", "High"],
  medium: ["Trung bình", "Medium"],
  low: ["Thấp", "Low"],
  no_enabled_rule_with_verified_provenance: ["Chưa có quy tắc được xác minh nguồn gốc", "No rule with verified provenance"],
};

const findingLabels: Record<string, [string, string]> = {
  "cpu-high-usage": ["Mức sử dụng CPU cao", "High CPU usage"],
  "memory-high-usage": ["Bộ nhớ vật lý còn ít", "Low physical memory"],
  "battery-low": ["Mức pin thấp", "Low battery"],
};
const findingActions: Record<string, [string, string]> = {
  "cpu-high-usage": ["Xem tiến trình đang chạy và lấy mẫu lại.", "Review active processes and sample again."],
  "memory-high-usage": ["Xem ứng dụng đang sử dụng bộ nhớ.", "Review the applications using memory."],
  "battery-low": ["Kết nối bộ sạc khi có thể.", "Connect the charger when practical."],
};

export function presentFinding(finding: HealthFinding, language: PresentationLanguage) {
  const vi = language === "vi";
  const percent = finding.evidence.match(/\b(\d+(?:\.\d+)?)%/)?.[1];
  return {
    title: findingLabels[finding.id]?.[vi ? 0 : 1] ?? (vi ? "Phát hiện cần xem lại" : "Finding to review"),
    evidence: percent ? `${Number(percent).toLocaleString(language, { maximumFractionDigits: 1 })}%` : (vi ? "Xem chi tiết chẩn đoán" : "See diagnostic details"),
    action: findingActions[finding.id]?.[vi ? 0 : 1] ?? null,
  };
}

export function presentCapabilityName(id: string, language: PresentationLanguage): string {
  return (capabilityNames[id] ?? [id, id])[language === "vi" ? 0 : 1];
}

export function presentCapabilityStatus(status: CapabilityStatus, language: PresentationLanguage): string {
  return capabilityStatuses[status][language === "vi" ? 0 : 1];
}

export function presentBatteryValue(value: string, language: PresentationLanguage): string {
  return (batteryValues[value] ?? [value, value])[language === "vi" ? 0 : 1];
}

export function presentApplicationSource(value: string, language: PresentationLanguage): string {
  return (applicationSources[value] ?? [value, value])[language === "vi" ? 0 : 1];
}

export function presentSeverity(value: string, language: PresentationLanguage): string {
  return (severities[value] ?? [value, value])[language === "vi" ? 0 : 1];
}

export function presentAutomationStatus(value: string, language: PresentationLanguage): string {
  const labels: Record<string, [string, string]> = {
    triggered: ["Đã kích hoạt", "Triggered"],
    notTriggered: ["Chưa kích hoạt", "Not triggered"],
    insufficientEvidence: ["Thiếu bằng chứng", "Insufficient evidence"],
    unsupported: ["Không hỗ trợ", "Unsupported"],
    blockedByPolicy: ["Bị chặn theo chính sách", "Blocked by policy"],
  };
  return (labels[value] ?? [value, value])[language === "vi" ? 0 : 1];
}

export function presentPolicyValue(value: string, language: PresentationLanguage): string {
  return (policyValues[value] ?? [value, value])[language === "vi" ? 0 : 1];
}
