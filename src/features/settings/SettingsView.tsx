import type { MilanPreferences, PreferenceLanguage, PreferenceTheme } from "../../app/preferences";

interface SettingsViewProps {
  preferences: MilanPreferences;
  onChange: (preferences: MilanPreferences) => void;
}

const copy = {
  vi: {
    title: "Cài đặt và quyền riêng tư",
    language: "Ngôn ngữ",
    theme: "Giao diện",
    light: "Sáng",
    dark: "Tối",
    system: "Theo hệ thống",
    privacy: "Quyền riêng tư",
    local: "Milan xử lý dữ liệu thiết bị cục bộ và không gửi telemetry hoặc nội dung tệp ra ngoài.",
    readOnly: "Các màn hình hiện tại chỉ đọc; không có xóa, di chuyển, shell hoặc điều khiển tiến trình.",
    retention: "Lịch sử aggregate snapshot giữ tối đa 20 mục; lịch sử lấy mẫu tài nguyên/pin chỉ nằm trong phiên và bị giới hạn.",
  },
  en: {
    title: "Settings and privacy",
    language: "Language",
    theme: "Appearance",
    light: "Light",
    dark: "Dark",
    system: "System",
    privacy: "Privacy",
    local: "Milan processes device data locally and does not send telemetry or file contents elsewhere.",
    readOnly: "Current screens are read-only; no delete, move, shell, or process-control operation is available.",
    retention: "Aggregate snapshot history retains at most 20 entries; resource/battery samples stay in memory and are bounded.",
  },
} as const;

export default function SettingsView({ preferences, onChange }: SettingsViewProps) {
  const t = copy[preferences.language];
  const setLanguage = (language: PreferenceLanguage) => onChange({ ...preferences, language });
  const setTheme = (theme: PreferenceTheme) => onChange({ ...preferences, theme });
  return <section className="panel settings-view" aria-labelledby="settings-title">
    <h2 id="settings-title">{t.title}</h2>
    <div className="settings-group">
      <h3>{t.language}</h3>
      <div className="settings-actions" role="group" aria-label={t.language}>
        <button type="button" className={preferences.language === "vi" ? "active" : ""} onClick={() => setLanguage("vi")}>VI</button>
        <button type="button" className={preferences.language === "en" ? "active" : ""} onClick={() => setLanguage("en")}>EN</button>
      </div>
    </div>
    <div className="settings-group">
      <h3>{t.theme}</h3>
      <div className="settings-actions" role="group" aria-label={t.theme}>
        <button type="button" className={preferences.theme === "light" ? "active" : ""} onClick={() => setTheme("light")}>{t.light}</button>
        <button type="button" className={preferences.theme === "dark" ? "active" : ""} onClick={() => setTheme("dark")}>{t.dark}</button>
        <button type="button" className={preferences.theme === "system" ? "active" : ""} onClick={() => setTheme("system")}>{t.system}</button>
      </div>
    </div>
    <div className="settings-group" aria-labelledby="privacy-title">
      <h3 id="privacy-title">{t.privacy}</h3>
      <p>{t.local}</p>
      <p>{t.readOnly}</p>
      <p>{t.retention}</p>
    </div>
  </section>;
}
