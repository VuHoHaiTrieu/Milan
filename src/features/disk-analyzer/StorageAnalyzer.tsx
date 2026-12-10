import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { cancelStorageScan, getStorageScan, pollAndroidScanScope, registerScanScope, requestAndroidScanScope,
  startStorageScan, type ScanJob, type ScanScope, type ScanStatus } from "../../app/device";
import { poll } from "./poll";
import { RankedFileList, StorageTreemap } from "../../components/visualization";

const copy = {
  vi: {
    title: "Phân tích thư mục chỉ đọc", choose: "Chọn thư mục", path: "Thư mục đã chọn", start: "Bắt đầu phân tích", cancel: "Hủy", idle: "Chưa chọn thư mục",
    pending: "Đang chuẩn bị", running: "Đang phân tích", cancelling: "Đang yêu cầu hủy", completed: "Đã hoàn tất", cancelled: "Đã hủy", failed: "Phân tích thất bại",
    picking: "Đang chờ chọn thư mục", pickerCancelled: "Đã hủy chọn thư mục", error: "Không thể thực hiện yêu cầu. Hãy thử chọn lại thư mục.",
    partial: "Kết quả một phần — không đại diện toàn bộ thư mục", empty: "Không có tệp trong phạm vi đã quét", noResults: "Chưa có tệp nào được ghi nhận; không kết luận thư mục rỗng.",
    files: "Số tệp", dirs: "Số thư mục", bytes: "Tổng kích thước logic đã biết", unknown: "Không rõ kích thước", errors: "Cảnh báo / lỗi", skipped: "Mục không truy cập được",
    hint: "Chỉ đọc metadata trong phạm vi bạn cấp quyền; không đọc nội dung, sửa hay xóa tệp.",
    sizes: "Kích thước logic khác dung lượng vật lý và không phải dung lượng có thể thu hồi. Hard link có thể được đếm nhiều lần; sparse/compressed files có dung lượng vật lý khác. Kích thước không rõ không được tính như 0.",
    top: "Các tệp lớn nhất đã quan sát (tối đa 20)", denied: "Quyền truy cập không còn hợp lệ hoặc mục bị khóa.", quota: "Đã chạm giới hạn tài nguyên; một số mục chưa được quét.",
    provider: "Không đọc được metadata từ nhà cung cấp.", invalid: "Metadata hoặc phạm vi không hợp lệ; mục đã được bỏ qua.",
  },
  en: {
    title: "Read-only folder analyzer", choose: "Choose folder", path: "Selected folder", start: "Start analysis", cancel: "Cancel", idle: "No folder selected",
    pending: "Preparing", running: "Analyzing", cancelling: "Cancellation requested", completed: "Completed", cancelled: "Cancelled", failed: "Analysis failed",
    picking: "Waiting for folder selection", pickerCancelled: "Folder selection cancelled", error: "Request failed. Try selecting the folder again.",
    partial: "Partial results — not a complete folder inventory", empty: "No files in the scanned scope", noResults: "No files recorded yet; this does not mean the folder is empty.",
    files: "Files", dirs: "Directories", bytes: "Known logical bytes", unknown: "Unknown size", errors: "Warnings / errors", skipped: "Inaccessible entries",
    hint: "Reads metadata only within your granted scope; never reads file contents, changes or deletes files.",
    sizes: "Logical size is not physical disk usage or reclaimable space. Hard links may be counted more than once; sparse/compressed files have different physical sizes. Unknown sizes are not counted as zero.",
    top: "Largest files observed (up to 20)", denied: "Access is no longer granted or the entry is locked.", quota: "Resource limit reached; some entries were not scanned.",
    provider: "Could not read metadata from the provider.", invalid: "Invalid metadata or scope; the entry was skipped.",
  },
} as const;
type Language = keyof typeof copy;
export const isTerminal = (status: ScanStatus) => ["completed", "cancelled", "failed"].includes(status);
export function isEmptyComplete(job: ScanJob): boolean {
  return job.status === "completed" && job.result !== null && !job.result.partial && !job.error && job.result.errors.length === 0 && job.progress.filesProcessed === 0;
}
function errorText(code: string, language: Language): string {
  const t = copy[language];
  if (code === "errors_truncated") return language === "vi" ? "Danh sách lỗi đã đạt giới hạn; không phải mọi lỗi đều được hiển thị." : "Error retention limit reached; not every issue is listed.";
  if (code.includes("quota")) return t.quota;
  if (code.includes("permission") || code.includes("inaccessible")) return t.denied;
  if (code.includes("provider")) return t.provider;
  if (code.includes("invalid") || code.includes("stale") || code.includes("unsafe")) return t.invalid;
  return t.error;
}
function bytes(value: number, language: Language): string {
  const units = ["B", "KiB", "MiB", "GiB", "TiB"];
  const power = value > 0 ? Math.min(4, Math.floor(Math.log(value) / Math.log(1024))) : 0;
  return `${new Intl.NumberFormat(language, { maximumFractionDigits: 1 }).format(value / 1024 ** power)} ${units[power]}`;
}
export function ScanResultView({ job, language }: { job: ScanJob; language: Language }) {
  const t = copy[language];
  const count = (value: number) => new Intl.NumberFormat(language).format(value);
  const [query, setQuery] = useState("");
  const [descending, setDescending] = useState(true);
  const observed = (job.result?.largestFiles ?? []).filter(entry => entry.relativePath.toLocaleLowerCase().includes(query.toLocaleLowerCase())).sort((a, b) => descending ? (b.sizeBytes ?? -1) - (a.sizeBytes ?? -1) : (a.sizeBytes ?? -1) - (b.sizeBytes ?? -1));
  return <div className="scan-result">
    <p role="status" aria-live="polite"><strong>{t[job.status]}</strong> · {t.files}: {count(job.progress.filesProcessed)} · {t.dirs}: {count(job.progress.directoriesProcessed)}</p>
    <p>{t.bytes}: {bytes(job.progress.bytesKnown, language)} · {t.unknown}: {count(job.progress.unknownSizeEntries)} · {t.skipped}: {count(job.progress.inaccessibleEntries)}</p>
    {job.error && <p role="alert">{errorText(job.error, language)}</p>}
    {job.result?.partial && <p className="notice">{t.partial}</p>}
    {job.result && <>
      <div className="result-toolbar"><h3>{t.top}</h3><label><span className="sr-only">Search</span><input value={query} onChange={event => setQuery(event.target.value)} placeholder={language === "vi" ? "Tìm trong kết quả" : "Search observed results"} /></label><button type="button" onClick={() => setDescending(current => !current)}>{descending ? "↓" : "↑"}</button></div>
      <StorageTreemap entries={observed} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} />
      <RankedFileList entries={observed} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} formatSize={value => value === null ? t.unknown : bytes(value, language)} />
      {job.result.errors.length > 0 && <details><summary>{t.errors} ({count(job.result.errors.length)}; {language === "vi" ? "giữ tối đa 100" : "up to 100 retained"})</summary><ul>{job.result.errors.map((e, i) => <li key={i}>{e.relativePath && <span dir="auto">{e.relativePath} · </span>}{errorText(e.code, language)}</li>)}</ul></details>}
    </>}
  </div>;
}

export default function StorageAnalyzer({ language, onJobChange }: { language: Language; onJobChange?: (job: ScanJob) => void }) {
  const t = copy[language];
  const android = /Android/i.test(navigator.userAgent);
  const [path, setPath] = useState(""); const [scope, setScope] = useState<ScanScope | null>(null);
  const [job, setJob] = useState<ScanJob | null>(null); const [error, setError] = useState<string | null>(null);
  const [busy, setBusy] = useState(false); const [picking, setPicking] = useState(false); const [pickerCancelled, setPickerCancelled] = useState(false);
  const [pollEpoch, setPollEpoch] = useState(0);
  const alive = useRef(true);
  const publishJob = (value: ScanJob) => { setJob(value); onJobChange?.(value); };
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  useEffect(() => {
    if (!android) return;
    let disposed = false;
    void pollAndroidScanScope().then(outcome => {
      if (disposed) return;
      if (outcome.scope) { setScope(outcome.scope); setPath(outcome.scope.displayName); }
      if (outcome.status === "pending") setPicking(true);
      if (outcome.status === "error") setError("picker_error");
    }).catch(() => { if (!disposed) setError("picker_error"); });
    return () => { disposed = true; };
  }, [android]);
  useEffect(() => {
    if (!picking) return;
    return poll(pollAndroidScanScope, outcome => {
      if (["pending", "idle"].includes(outcome.status)) return false;
      setPicking(false);
      if (outcome.status === "selected" && outcome.scope) { setScope(outcome.scope); setPath(outcome.scope.displayName); }
      else if (outcome.status === "cancelled") setPickerCancelled(true);
      else setError("picker_error");
      return true;
    }, () => { setPicking(false); setError("picker_error"); }, 120000);
  }, [picking]);
  const jobId = job?.jobId; const terminal = job ? isTerminal(job.status) : true;
  useEffect(() => {
    if (!jobId || terminal) return;
    return poll(() => getStorageScan(jobId), value => { publishJob(value); return isTerminal(value.status); }, () => setError("poll_error"));
  }, [jobId, terminal, pollEpoch]);
  const choose = async () => {
    setBusy(true); setError(null); setPickerCancelled(false);
    try { await requestAndroidScanScope(); if (alive.current) setPicking(true); }
    catch { if (alive.current) setError("picker_error"); }
    finally { if (alive.current) setBusy(false); }
  };
  const chooseWindowsFolder = async () => {
    setBusy(true); setError(null);
    try {
      const selected = await open({ directory: true, multiple: false, title: language === "vi" ? "Chọn thư mục để phân tích" : "Choose folder to analyze" });
      if (typeof selected === "string" && alive.current) { setPath(selected); setScope(null); setPickerCancelled(false); }
      else if (alive.current && selected === null) setPickerCancelled(true);
    } catch { if (alive.current) setError("picker_error"); }
    finally { if (alive.current) setBusy(false); }
  };
  const start = async () => {
    setBusy(true); setError(null);
    try {
      const selected = scope ?? await registerScanScope(path);
      if (!alive.current) return;
      setScope(selected);
      const started = await startStorageScan(selected.scopeId);
      if (alive.current) publishJob(started);
    } catch (e) { if (alive.current) { setError(typeof e === "string" ? e : "scan_error"); setScope(null); } }
    finally { if (alive.current) setBusy(false); }
  };
  const cancel = async () => {
    if (!job) return;
    try { const updated = await cancelStorageScan(job.jobId); if (alive.current) publishJob(updated); }
    catch { if (alive.current) setError("cancel_error"); }
  };
  const disabled = busy || picking || !terminal;
  return <section className="panel analyzer" aria-labelledby="analyzer-title" aria-busy={busy || picking}>
    <div className="panel-heading"><h2 id="analyzer-title">{t.title}</h2><span aria-hidden="true">RO</span></div>
    <p className="muted">{t.hint}</p><p className="muted">{t.sizes}</p>
    <div className="scan-controls">
      {android ? <><span>{scope ? path : t.idle}</span><button type="button" disabled={disabled} onClick={() => void choose()}>{t.choose}</button></> : <><label htmlFor="scan-path">{t.path}</label><input id="scan-path" value={path} disabled={disabled} onChange={e => { setPath(e.target.value); setScope(null); }} /><button type="button" disabled={disabled} onClick={() => void chooseWindowsFolder()}>{t.choose}</button></>}
      <button type="button" disabled={disabled || (android ? !scope : !path.trim())} onClick={() => void start()}>{t.start}</button>
      {!terminal && <button type="button" onClick={() => void cancel()}>{t.cancel}</button>}
    </div>
    {picking && <p role="status">{t.picking}</p>}{pickerCancelled && <p role="status">{t.pickerCancelled}</p>}
    {error && <div role="alert"><p>{errorText(error, language)}</p>{job && !terminal && <button type="button" onClick={() => { setError(null); setPollEpoch(value => value + 1); }}>{language === "vi" ? "Đọc lại trạng thái" : "Retry status query"}</button>}</div>}
    {job && <ScanResultView job={job} language={language} />}
  </section>;
}
