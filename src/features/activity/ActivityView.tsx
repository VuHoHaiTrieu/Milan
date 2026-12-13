import type { ActivityEntry } from "../../app/activity";

const words = {
  vi: {
    activity: "Hoạt động", empty: "Chưa có hoạt động trong phiên.", clear: "Xóa lịch sử phiên",
    appearance: "Giao diện Milan", language: "Ngôn ngữ Milan", monitoring: "Theo dõi của Milan",
    assistant: "Yêu cầu Trợ lý", signal: "Quy tắc theo dõi", startupCheck: "Kiểm tra khi mở Milan",
    applied: "Đã áp dụng", declined: "Đã bỏ qua", unavailable: "Chưa có kết quả",
    completed: "Đã xử lý yêu cầu", cancelled: "Đã dừng bước còn lại", blocked: "Bị chặn",
    partial: "Có kết quả một phần", needsReview: "Cần bạn xem lại",
    matched: "Đạt ngưỡng", clearSignal: "Chưa đạt ngưỡng", revoked: "Đã thu hồi",
  },
  en: {
    activity: "Activity", empty: "No activity in this session.", clear: "Clear session history",
    appearance: "Milan appearance", language: "Milan language", monitoring: "Milan monitoring",
    assistant: "Assistant request", signal: "Monitoring rule", startupCheck: "Startup check",
    applied: "Applied", declined: "Skipped", unavailable: "Result unavailable",
    completed: "Request processed", cancelled: "Remaining steps stopped", blocked: "Blocked",
    partial: "Partial result", needsReview: "Your review is needed",
    matched: "Threshold met", clearSignal: "Threshold not met", revoked: "Revoked",
  },
} as const;

export default function ActivityView({ entries, language, onClear }: {
  entries: readonly ActivityEntry[]; language: "vi" | "en"; onClear: () => void;
}) {
  const t = words[language];
  return <article className="panel" aria-labelledby="activity-heading">
    <div className="panel-heading"><h1 id="activity-heading">{t.activity}</h1>
      <button type="button" onClick={onClear} disabled={!entries.length}>{t.clear}</button>
    </div>
    {entries.length ? <ol className="activity-list">{entries.map((entry, index) => <li key={`${entry.at}-${index}`}>
      <strong>{t[entry.action]}</strong>
      <span>{t[entry.outcome === "clear" ? "clearSignal" : entry.outcome]}</span>
      <time dateTime={new Date(entry.at).toISOString()}>{new Date(entry.at).toLocaleTimeString(language)}</time>
    </li>)}</ol> : <p>{t.empty}</p>}
  </article>;
}
