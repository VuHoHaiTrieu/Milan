import { useEffect, useState } from "react";
import type { MilanPreferences, PreferenceTheme } from "../../app/preferences";
import { getAssistantModelInstallation, getSnapshotStorageInfo, type AssistantModelInstallation, type AssistantModelStatus, type SnapshotStorageInfo } from "../../app/device";
import { formatBytes } from "../../app/format";
import { Badge, Button, Dialog } from "../../components/atlas";

interface SettingsViewProps {
  preferences: MilanPreferences;
  onChange: (preferences: MilanPreferences) => void;
  onClearHistory: () => Promise<boolean>;
  modelStatus?: AssistantModelStatus | null;
  useModel?: boolean;
  onAssistant?: () => void;
}

const modelLabels: Record<AssistantModelStatus, [string, string]> = {
  available: ["Có thể nạp khi cần", "Available on demand"], running: ["Đang chạy", "Running"],
  missingModel: ["Chưa tìm thấy mô hình", "Model missing"], missingRuntime: ["Thiếu chương trình chạy mô hình", "Runtime missing"],
  lowMemory: ["Chưa đủ RAM", "Insufficient memory"], unsupported: ["Chưa hỗ trợ trên thiết bị này", "Unavailable on this device"],
};

export default function SettingsView({ preferences, onChange, onClearHistory, modelStatus, useModel = false, onAssistant }: SettingsViewProps) {
  const vi = preferences.language === "vi";
  const [clearState, setClearState] = useState<"idle" | "confirming" | "busy" | "done" | "error">("idle");
  const [installation, setInstallation] = useState<AssistantModelInstallation | null | undefined>(undefined);
  const [storage, setStorage] = useState<SnapshotStorageInfo | null | undefined>(undefined);
  const [refreshStorage, setRefreshStorage] = useState(0);
  useEffect(() => {
    let disposed = false;
    void getAssistantModelInstallation().then(value => { if (!disposed) setInstallation(value); }).catch(() => { if (!disposed) setInstallation(null); });
    return () => { disposed = true; };
  }, []);
  useEffect(() => {
    let disposed = false;
    void getSnapshotStorageInfo().then(value => { if (!disposed) setStorage(value); }).catch(() => { if (!disposed) setStorage(null); });
    return () => { disposed = true; };
  }, [refreshStorage]);
  const clearHistory = async () => {
    setClearState("busy");
    const success = await onClearHistory();
    setClearState(success ? "done" : "error");
    if (success) setRefreshStorage(value => value + 1);
  };
  const appearance = vi ? "Giao diện" : "Appearance";
  const language = vi ? "Ngôn ngữ" : "Language";
  const clear = vi ? "Xóa lịch sử phân tích" : "Clear scan history";
  const themes: Array<{ id: PreferenceTheme; label: string }> = [
    { id: "light", label: vi ? "Sáng" : "Light" }, { id: "dark", label: vi ? "Tối" : "Dark" }, { id: "system", label: vi ? "Theo hệ thống" : "System" },
  ];
  return <div className="settings-view">
    <section className="atlas-card settings-group"><h2>{appearance}</h2><div className="settings-actions" role="group" aria-label={appearance}>
      {themes.map(theme => <Button key={theme.id} aria-pressed={preferences.theme === theme.id} onClick={() => onChange({ ...preferences, theme: theme.id })}>{theme.label}</Button>)}
    </div></section>
    <section className="atlas-card settings-group"><h2>{language}</h2><div className="settings-actions" role="group" aria-label={language}>
      <Button aria-pressed={vi} onClick={() => onChange({ ...preferences, language: "vi" })}>Tiếng Việt</Button>
      <Button aria-pressed={!vi} onClick={() => onChange({ ...preferences, language: "en" })}>English</Button>
    </div></section>
    <section className="atlas-card settings-group"><h2>{vi ? "AI cục bộ" : "Local AI"}</h2>
      <Badge state={modelStatus === "available" || modelStatus === "running" ? "good" : "neutral"}>{modelStatus ? modelLabels[modelStatus][vi ? 0 : 1] : (vi ? "Đang kiểm tra" : "Checking availability")}</Badge>
      <dl><dt>{vi ? "Chế độ phiên này" : "Session mode"}</dt><dd>{useModel ? (vi ? "Ưu tiên AI cục bộ" : "Prefer the local model") : (vi ? "Quy tắc VI/EN" : "VI/EN rules")}</dd>
        {installation && <><dt>{vi ? "Tệp mô hình" : "Model file"}</dt><dd>{installation.model} · {formatBytes(installation.modelBytes)}</dd><dd><code>{installation.modelPath}</code></dd>
          <dt>{vi ? "Bản chạy được cấu hình" : "Configured runtime build"}</dt><dd>{installation.expectedRuntime ?? (vi ? "Chưa cài" : "Not installed")}</dd></>}
      </dl>
      {onAssistant && <Button onClick={onAssistant}>{vi ? "Mở Trợ lý" : "Open Assistant"}</Button>}
    </section>
    <section className="atlas-card settings-group"><h2>{vi ? "Hiệu năng" : "Performance"}</h2><p>{vi ? "Milan nạp AI khi cần và giải phóng bộ nhớ khi rảnh. Bạn có thể chọn khoảng lấy mẫu hoặc tạm dừng theo dõi trong Tài nguyên." : "Milan loads AI on demand and releases memory while idle. Set the sampling interval or pause monitoring in Resources."}</p></section>
    <section className="atlas-card settings-group settings-span"><h2>{vi ? "Dữ liệu và lưu trữ" : "Data and storage"}</h2>
      <dl><dt>{vi ? "Vị trí dữ liệu của Milan" : "Milan data directory"}</dt><dd>{storage ? <code>{storage.directory}</code> : storage === undefined ? (vi ? "Đang đọc…" : "Reading…") : (vi ? "Chưa xác định được" : "Unavailable")}</dd></dl>
      <p>{vi ? `Milan giữ tối đa ${storage?.retention ?? 20} bản phân tích. Mẫu tài nguyên và pin chỉ được giữ trong phiên.` : `Milan retains up to ${storage?.retention ?? 20} scan summaries. Resource and battery samples stay in this session.`}</p>
      {storage?.error && <details><summary>{vi ? "Lỗi truy cập lịch sử" : "History access error"}</summary><code>{storage.error}</code></details>}
      <Button onClick={() => setClearState("confirming")} disabled={clearState === "busy"}>{clearState === "busy" ? (vi ? "Đang xóa…" : "Clearing…") : clear}</Button>
      {clearState === "done" && <p className="notice" role="status">{vi ? "Đã xóa lịch sử phân tích của Milan." : "Milan’s scan history was cleared."}</p>}
      {clearState === "error" && <p className="notice error" role="alert">{vi ? "Không thể xóa lịch sử phân tích." : "Milan could not clear its scan history."}</p>}
    </section>
    <section className="atlas-card settings-group"><h2>{vi ? "Quyền riêng tư" : "Privacy"}</h2><p>{vi ? "Milan xử lý dữ liệu trên thiết bị. Lịch sử phân tích lưu số liệu tổng hợp và phiên Trợ lý được giữ trong bộ nhớ." : "Milan processes data on your device. Scan history stores totals and Assistant conversations stay in memory."}</p></section>
    <section className="atlas-card settings-group"><h2>{vi ? "Về Milan" : "About Milan"}</h2><p>Milan · Atlas Core</p><p>{vi ? "Trợ lý thiết bị hoạt động cục bộ." : "Your local device assistant."}</p></section>
    {clearState === "confirming" && <Dialog label={clear} closeLabel={vi ? "Đóng" : "Close"} onClose={() => setClearState("idle")}>
      <p>{vi ? "Thao tác này xóa các bản ghi tổng hợp do Milan lưu." : "This clears the scan summaries saved by Milan."}</p><div className="button-row">
        <Button onClick={() => setClearState("idle")}>{vi ? "Hủy" : "Cancel"}</Button><Button tone="primary" onClick={() => void clearHistory()}>{vi ? "Xác nhận xóa" : "Confirm clearing"}</Button></div>
    </Dialog>}
  </div>;
}
