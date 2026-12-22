import { useState } from "react";
import type { ActivityEntry } from "../../app/activity";
import { AtlasIcon, Badge, Button, EmptyState } from "../../components/atlas";

const words = {
  vi: {
    activity: "Hoạt động", empty: "Chưa có hoạt động trong phiên.", clear: "Xóa lịch sử phiên",
    appearance: "Giao diện Milan", language: "Ngôn ngữ Milan", monitoring: "Theo dõi của Milan",
    assistant: "Yêu cầu Trợ lý", signal: "Quy tắc theo dõi", startupCheck: "Kiểm tra khi mở Milan",
    timer: "Bộ đếm giờ Milan", scheduledCheck: "Kiểm tra định kỳ",
    scratchpad: "Ghi chú tạm Milan",
    hostTrial: "Nghiệm thu Windows",
    applied: "Đã áp dụng", declined: "Đã bỏ qua", unavailable: "Chưa có kết quả",
    completed: "Đã xử lý yêu cầu", cancelled: "Đã dừng bước còn lại", blocked: "Bị chặn",
    partial: "Có kết quả một phần", needsReview: "Cần bạn xem lại",
    matched: "Đạt ngưỡng", clearSignal: "Chưa đạt ngưỡng", revoked: "Đã thu hồi",
  },
  en: {
    activity: "Activity", empty: "No activity in this session.", clear: "Clear session history",
    appearance: "Milan appearance", language: "Milan language", monitoring: "Milan monitoring",
    assistant: "Assistant request", signal: "Monitoring rule", startupCheck: "Startup check",
    timer: "Milan timer", scheduledCheck: "Scheduled check",
    scratchpad: "Milan scratchpad",
    hostTrial: "Windows acceptance",
    applied: "Applied", declined: "Skipped", unavailable: "Result unavailable",
    completed: "Request processed", cancelled: "Remaining steps stopped", blocked: "Blocked",
    partial: "Partial result", needsReview: "Your review is needed",
    matched: "Threshold met", clearSignal: "Threshold not met", revoked: "Revoked",
  },
} as const;

type Group = "assistant" | "device" | "automation" | "approval";
function group(entry: ActivityEntry): Group {
  switch (entry.action) {
    case "assistant": return "assistant";
    case "signal":
    case "scheduledCheck": return "automation";
    case "startupCheck": return "device";
    default: return "approval";
  }
}

export default function ActivityView({ entries, language, onClear, onAssistant }: {
  entries: readonly ActivityEntry[]; language: "vi" | "en"; onClear: () => void; onAssistant: () => void;
}) {
  const t = words[language];
  const vi = language === "vi";
  const [category, setCategory] = useState<Group | "">("");
  const [outcome, setOutcome] = useState<"" | "done" | "cancelled" | "failed">("");
  const labels = { assistant: vi ? "Trợ lý" : "Assistant", device: vi ? "Kiểm tra thiết bị" : "Device inspection", automation: vi ? "Tự động hóa" : "Automation", approval: vi ? "Xác nhận" : "Approvals" };
  const results = entries.filter(entry => (!category || group(entry) === category) && (!outcome
    || (outcome === "done" && ["completed", "applied", "matched", "clear"].includes(entry.outcome))
    || (outcome === "failed" && ["blocked", "unavailable", "partial"].includes(entry.outcome)) || outcome === entry.outcome));
  return <section aria-labelledby="activity-heading">
    <header className="page-heading"><h1 id="activity-heading">{t.activity}</h1></header>
    <div className="atlas-card">
    {entries.length > 0 && <div className="activity-toolbar">
      <select value={category} onChange={event => setCategory(event.target.value as Group | "")} aria-label={vi ? "Loại hoạt động" : "Activity type"}><option value="">{vi ? "Mọi hoạt động" : "All activity"}</option>
        {(Object.keys(labels) as Group[]).map(key => <option key={key} value={key}>{labels[key]}</option>)}</select>
      <select value={outcome} onChange={event => setOutcome(event.target.value as typeof outcome)} aria-label={vi ? "Trạng thái" : "Outcome"}>
        <option value="">{vi ? "Mọi trạng thái" : "All outcomes"}</option><option value="done">{vi ? "Hoàn tất" : "Completed"}</option>
        <option value="cancelled">{vi ? "Đã hủy" : "Cancelled"}</option><option value="failed">{vi ? "Có vấn đề" : "Needs attention"}</option></select>
      <Button onClick={onClear}>{t.clear}</Button>
    </div>}
    {results.length ? <ol className="activity-list">{results.map((entry, index) => {
      const kind = group(entry);
      const status = ["blocked", "unavailable", "partial"].includes(entry.outcome) ? "warning" : entry.outcome === "completed" || entry.outcome === "applied" ? "good" : "neutral";
      return <li className="activity-event" key={`${entry.at}-${index}`}><span className="atlas-tile"><AtlasIcon name={kind === "device" ? "resources" : kind === "approval" ? "check" : kind} /></span>
        <div><strong>{t[entry.action]}</strong><Badge state={status}>{t[entry.outcome === "clear" ? "clearSignal" : entry.outcome]}</Badge></div>
        <time dateTime={new Date(entry.at).toISOString()}>{new Date(entry.at).toLocaleTimeString(language)}</time></li>;
    })}</ol> : <EmptyState icon="activity" title={entries.length ? (vi ? "Không có hoạt động phù hợp" : "No matching activity") : t.empty}>
      {!entries.length && <Button onClick={onAssistant}>{vi ? "Mở Trợ lý" : "Open Assistant"}</Button>}
    </EmptyState>}
    </div>
  </section>;
}
