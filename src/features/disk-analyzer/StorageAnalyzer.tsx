import { useEffect, useRef, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { cancelStorageScan, getStorageScan, getStorageSnapshotHistory, pollAndroidScanScope, registerScanScope, requestAndroidScanScope, saveStorageSnapshot,
  startStorageScan, type ScanJob, type ScanScope, type ScanStatus, type StorageSnapshot } from "../../app/device";
import { poll } from "./poll";
import { RankedFileList, StorageTreemap } from "../../components/visualization";
import { compareStorageSnapshots } from "./snapshotComparison";
import type { SnapshotComparison } from "./snapshotComparison";
import { getOrCreateSharedRequest, type SharedRequestRef } from "../../app/asyncRequest";

const copy = {
  vi: {
    title: "Phân tích thư mục chỉ đọc", choose: "Chọn thư mục", path: "Thư mục đã chọn", start: "Bắt đầu phân tích", cancel: "Hủy", idle: "Chưa chọn thư mục",
    pending: "Đang chuẩn bị", running: "Đang phân tích", cancelling: "Đang yêu cầu hủy", completed: "Đã hoàn tất", cancelled: "Đã hủy", failed: "Phân tích thất bại",
    picking: "Đang chờ chọn thư mục", pickerCancelled: "Đã hủy chọn thư mục", error: "Không thể thực hiện yêu cầu. Hãy thử chọn lại thư mục.",
    partial: "Kết quả một phần — không đại diện toàn bộ thư mục", empty: "Không có tệp trong phạm vi đã quét", noResults: "Chưa có tệp nào được ghi nhận; không kết luận thư mục rỗng.",
    files: "Số tệp", dirs: "Số thư mục", bytes: "Tổng kích thước logic đã biết", unknown: "Không rõ kích thước", errors: "Cảnh báo / lỗi", skipped: "Mục không truy cập được",
    hint: "Chỉ đọc metadata trong phạm vi bạn cấp quyền; không đọc nội dung, sửa hay xóa tệp.",
    sizes: "Kích thước logic khác dung lượng vật lý và không phải dung lượng có thể thu hồi. Hard link có thể được đếm nhiều lần; sparse/compressed files có dung lượng vật lý khác. Kích thước không rõ không được tính như 0.", duplicateTitle: "Candidate trùng metadata", duplicateHint: "Các mục dưới đây chỉ có cùng kích thước logic; nội dung chưa được đọc hoặc hash nên chưa xác nhận là bản sao.", duplicateTruncated: "Báo cáo candidate bị giới hạn tài nguyên; không phải mọi nhóm đều được quan sát.",
    top: "Các tệp lớn nhất đã quan sát (tối đa 20)", denied: "Quyền truy cập không còn hợp lệ hoặc mục bị khóa.", quota: "Đã chạm giới hạn tài nguyên; một số mục chưa được quét.", search: "Tìm trong kết quả", extension: "Bộ lọc phần mở rộng", allCategories: "Mọi category", minBytes: "Byte tối thiểu", maxBytes: "Byte tối đa", sortField: "Trường sắp xếp", sortSize: "Kích thước", sortName: "Tên", sortModified: "Ngày sửa", toggleSort: "Đổi chiều sắp xếp", pagination: "Phân trang", insights: "Storage Insights",
    provider: "Không đọc được metadata từ nhà cung cấp.", invalid: "Metadata hoặc phạm vi không hợp lệ; mục đã được bỏ qua.",
  },
  en: {
    title: "Read-only folder analyzer", choose: "Choose folder", path: "Selected folder", start: "Start analysis", cancel: "Cancel", idle: "No folder selected",
    pending: "Preparing", running: "Analyzing", cancelling: "Cancellation requested", completed: "Completed", cancelled: "Cancelled", failed: "Analysis failed",
    picking: "Waiting for folder selection", pickerCancelled: "Folder selection cancelled", error: "Request failed. Try selecting the folder again.",
    partial: "Partial results — not a complete folder inventory", empty: "No files in the scanned scope", noResults: "No files recorded yet; this does not mean the folder is empty.",
    files: "Files", dirs: "Directories", bytes: "Known logical bytes", unknown: "Unknown size", errors: "Warnings / errors", skipped: "Inaccessible entries",
    hint: "Reads metadata only within your granted scope; never reads file contents, changes or deletes files.",
    sizes: "Logical size is not physical disk usage or reclaimable space. Hard links may be counted more than once; sparse/compressed files have different physical sizes. Unknown sizes are not counted as zero.", duplicateTitle: "Metadata duplicate candidates", duplicateHint: "These entries share only the same logical size; content was not read or hashed, so duplicates are not confirmed.", duplicateTruncated: "Candidate reporting reached its resource limit; some groups may not be observed.",
    top: "Largest files observed (up to 20)", denied: "Access is no longer granted or the entry is locked.", quota: "Resource limit reached; some entries were not scanned.", search: "Search observed results", extension: "Extension filter", allCategories: "All categories", minBytes: "Minimum bytes", maxBytes: "Maximum bytes", sortField: "Sort field", sortSize: "Size", sortName: "Name", sortModified: "Modified", toggleSort: "Toggle sort direction", pagination: "Pagination", insights: "Storage Insights",
    provider: "Could not read metadata from the provider.", invalid: "Invalid metadata or scope; the entry was skipped.",
  },
} as const;
type Language = keyof typeof copy;
export function snapshotPersistenceMessage(kind: "read" | "save", language: Language): string {
  if (kind === "read") return language === "vi" ? "Không thể đọc lịch sử snapshot cục bộ; dữ liệu mới chưa được so sánh." : "Local snapshot history could not be read; new data will not be compared.";
  return language === "vi" ? "Không thể lưu snapshot cục bộ; kết quả scan vẫn chỉ có trong phiên hiện tại." : "Local snapshot could not be saved; scan results remain available only in this session.";
}
export function snapshotComparisonMessage(comparison: SnapshotComparison, language: Language): string | null {
  if (comparison.comparable) return null;
  const messages = {
    vi: { missing: "Cần ít nhất hai snapshot hoàn chỉnh cùng scope để so sánh.", scopeMismatch: "Hai snapshot thuộc các scope khác nhau.", schemaMismatch: "Schema snapshot khác nhau; chưa thể so sánh an toàn.", incomplete: "Một snapshot chưa hoàn chỉnh; không suy diễn xu hướng.", invalidTime: "Thời điểm snapshot không hợp lệ.", nonPositiveInterval: "Khoảng thời gian giữa hai snapshot không dương." },
    en: { missing: "At least two complete snapshots from the same scope are required.", scopeMismatch: "The snapshots belong to different scopes.", schemaMismatch: "The snapshot schemas differ; comparison is unsafe.", incomplete: "A snapshot is incomplete; no trend is inferred.", invalidTime: "The snapshot timestamp is invalid.", nonPositiveInterval: "The interval between snapshots is not positive." },
  } as const;
  return messages[language][comparison.reason];
}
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
export function ScanResultView({ job, language, snapshots = [] }: { job: ScanJob; language: Language; snapshots?: StorageSnapshot[] }) {
  const t = copy[language];
  const count = (value: number) => new Intl.NumberFormat(language).format(value);
  const [query, setQuery] = useState("");
  const [minSize, setMinSize] = useState("");
  const [maxSize, setMaxSize] = useState("");
  const [extension, setExtension] = useState("");
  const [category, setCategory] = useState("");
  const [sort, setSort] = useState<"size" | "name" | "modified">("size");
  const [descending, setDescending] = useState(true);
  const [page, setPage] = useState(0);
  const pageSize = 10;
  const entries = job.result?.largestFiles ?? [];
  const availableCategories = [...new Set(entries.map(entry => entry.category).filter((value): value is string => Boolean(value)))].sort();
  const observed = entries.filter(entry => {
    const path = entry.relativePath.toLocaleLowerCase();
    const ext = path.includes(".") ? path.slice(path.lastIndexOf(".") + 1) : "";
    const size = entry.sizeBytes ?? -1;
    const min = minSize === "" ? null : Number(minSize);
    const max = maxSize === "" ? null : Number(maxSize);
    return path.includes(query.toLocaleLowerCase()) && (!extension || ext === extension.toLocaleLowerCase().replace(/^\./, "")) && (!category || entry.category === category) && (min === null || (Number.isFinite(min) && size >= min)) && (max === null || (Number.isFinite(max) && size <= max));
  }).sort((a, b) => {
    const left = sort === "name" ? a.relativePath : sort === "modified" ? (a.modifiedAtMs ?? -1) : (a.sizeBytes ?? -1);
    const right = sort === "name" ? b.relativePath : sort === "modified" ? (b.modifiedAtMs ?? -1) : (b.sizeBytes ?? -1);
    const result = typeof left === "string" ? left.localeCompare(right as string) : (left as number) - (right as number);
    return descending ? -result : result;
  });
  const totalPages = Math.max(1, Math.ceil(observed.length / pageSize));
  const safePage = Math.min(page, totalPages - 1);
  const visible = observed.slice(safePage * pageSize, (safePage + 1) * pageSize);
  const scopeSnapshots = snapshots.filter(snapshot => snapshot.scopeId === job.result?.scope.scopeId).sort((a, b) => Number(a.createdAtMs) - Number(b.createdAtMs));
  const comparison = compareStorageSnapshots(scopeSnapshots.length > 1 ? scopeSnapshots[scopeSnapshots.length - 2] : null, scopeSnapshots.length > 0 ? scopeSnapshots[scopeSnapshots.length - 1] : null);
  return <div className="scan-result">
    <p role="status" aria-live="polite"><strong>{t[job.status]}</strong> · {t.files}: {count(job.progress.filesProcessed)} · {t.dirs}: {count(job.progress.directoriesProcessed)}</p>
    <p>{t.bytes}: {bytes(job.progress.bytesKnown, language)} · {t.unknown}: {count(job.progress.unknownSizeEntries)} · {t.skipped}: {count(job.progress.inaccessibleEntries)}</p>
    {job.result && <StorageInsights job={job} language={language} />}
    {job.error && <p role="alert">{errorText(job.error, language)}</p>}
    {job.result?.partial && <p className="notice">{t.partial}</p>}
    {job.result && <>
      {(job.result.categories?.length || job.result.ages?.length) ? <div className="analysis-breakdown"><div><h3>{language === "vi" ? "Phân loại metadata" : "Metadata categories"}</h3><ul>{(job.result.categories ?? []).sort((a, b) => b.logicalBytes - a.logicalBytes).map(item => <li key={item.category}><span>{item.category}</span><strong>{count(item.fileCount)} · {bytes(item.logicalBytes, language)}</strong></li>)}</ul></div><div><h3>{language === "vi" ? "Độ tuổi file" : "File age"}</h3><ul>{(job.result.ages ?? []).map(item => <li key={item.bucket}><span>{item.bucket}</span><strong>{count(item.fileCount)} · {bytes(item.logicalBytes, language)}</strong></li>)}</ul></div></div> : null}
      {(job.result.duplicateCandidates?.length || job.result.duplicateCandidatesTruncated) ? <section className="duplicate-candidates" aria-labelledby="duplicate-candidates-title"><h3 id="duplicate-candidates-title">{t.duplicateTitle}</h3><p className="muted">{t.duplicateHint}</p>{job.result.duplicateCandidates?.map(group => <article key={`${group.logicalSizeBytes}-${group.entries[0]?.relativePath ?? "group"}`}><strong>{bytes(group.logicalSizeBytes, language)} · {count(group.entries.length)} {language === "vi" ? "mục" : "entries"}</strong><ul>{group.entries.slice(0, 10).map(entry => <li key={entry.relativePath}>{entry.relativePath}</li>)}</ul>{group.entries.length > 10 && <small>+{count(group.entries.length - 10)} {language === "vi" ? "mục khác" : "more"}</small>}</article>)}{job.result.duplicateCandidatesTruncated && <p className="notice">{t.duplicateTruncated}</p>}</section> : null}
      <div className="result-toolbar explorer-filters"><h3>{t.top}</h3><input value={query} onChange={event => { setQuery(event.target.value); setPage(0); }} placeholder={t.search} aria-label={t.search} /><input value={extension} onChange={event => { setExtension(event.target.value); setPage(0); }} placeholder=".ext" aria-label={t.extension} /><select value={category} onChange={event => { setCategory(event.target.value); setPage(0); }} aria-label={language === "vi" ? "Phân loại" : "Category filter"}><option value="">{t.allCategories}</option>{availableCategories.map(value => <option key={value} value={value}>{value}</option>)}</select><input type="number" min="0" value={minSize} onChange={event => { setMinSize(event.target.value); setPage(0); }} placeholder={t.minBytes} aria-label={t.minBytes} /><input type="number" min="0" value={maxSize} onChange={event => { setMaxSize(event.target.value); setPage(0); }} placeholder={t.maxBytes} aria-label={t.maxBytes} /><select value={sort} onChange={event => setSort(event.target.value as typeof sort)} aria-label={t.sortField}><option value="size">{t.sortSize}</option><option value="name">{t.sortName}</option><option value="modified">{t.sortModified}</option></select><button type="button" onClick={() => setDescending(current => !current)} aria-label={t.toggleSort}>{descending ? "↓" : "↑"}</button></div>
      <StorageTreemap entries={visible} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} title={language === "vi" ? "Bản đồ lưu trữ" : "Storage map"} ariaLabel={language === "vi" ? "Bản đồ theo tỷ lệ kích thước logic quan sát được" : "Treemap proportional to observed logical file sizes"} />
      <RankedFileList entries={visible} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} formatSize={value => value === null ? t.unknown : bytes(value, language)} title={language === "vi" ? "Các tệp lớn nhất đã quan sát" : "Largest observed files"} />
      {snapshots.length > 0 && <div className="snapshot-history"><h3>{language === "vi" ? "Lịch sử snapshot aggregate" : "Aggregate snapshot history"}</h3><p className="muted">{language === "vi" ? "Chỉ lưu aggregate cục bộ; không lưu nội dung file hoặc danh sách đường dẫn." : "Local aggregates only; file contents and path lists are not stored."}</p><ul>{snapshots.slice(-5).reverse().map(snapshot => <li key={snapshot.snapshotId}><span>{new Date(Number(snapshot.createdAtMs)).toLocaleString(language)}</span><strong>{bytes(snapshot.bytesKnown, language)} · {snapshot.filesProcessed} files</strong></li>)}</ul></div>}
      {comparison.comparable && <p className="muted" role="status">{language === "vi" ? "Thay đổi metadata từ snapshot trước" : "Metadata change since previous snapshot"}: {comparison.bytesDelta >= 0 ? "+" : ""}{bytes(comparison.bytesDelta, language)} · {comparison.filesDelta >= 0 ? "+" : ""}{comparison.filesDelta} files</p>}
      {!comparison.comparable && snapshots.length > 0 && <p className="muted" role="status">{snapshotComparisonMessage(comparison, language)}</p>}
      <div className="pagination" aria-label={t.pagination}><span>{count(observed.length)} {language === "vi" ? "mục phù hợp" : "matching entries"}</span><button type="button" disabled={safePage === 0} onClick={() => setPage(value => Math.max(0, value - 1))} aria-label={language === "vi" ? "Trang trước" : "Previous page"}>←</button><span>{safePage + 1}/{totalPages}</span><button type="button" disabled={safePage >= totalPages - 1} onClick={() => setPage(value => Math.min(totalPages - 1, value + 1))} aria-label={language === "vi" ? "Trang sau" : "Next page"}>→</button></div>
      {job.result.largestDirectories.length > 0 && <div className="folder-breakdown"><h3>{language === "vi" ? "Thư mục lớn nhất đã quan sát" : "Largest observed folders"}</h3><ul>{job.result.largestDirectories.map(folder => <li key={folder.relativePath}><span>{folder.relativePath}</span><strong>{folder.sizeBytes === null ? t.unknown : bytes(folder.sizeBytes, language)}</strong></li>)}</ul></div>}
      {job.result.errors.length > 0 && <details><summary>{t.errors} ({count(job.result.errors.length)}; {language === "vi" ? "giữ tối đa 100" : "up to 100 retained"})</summary><ul>{job.result.errors.map((e, i) => <li key={i}>{e.relativePath && <span dir="auto">{e.relativePath} · </span>}{errorText(e.code, language)}</li>)}</ul></details>}
    </>}
  </div>;
}

function StorageInsights({ job, language }: { job: ScanJob; language: Language }) {
  const result = job.result;
  if (!result) return null;
  const topCategory = [...(result.categories ?? [])].sort((a, b) => b.logicalBytes - a.logicalBytes)[0];
  const topAge = [...(result.ages ?? [])].sort((a, b) => b.logicalBytes - a.logicalBytes)[0];
  const insights = [
    { id: "coverage", severity: result.partial ? "warning" : "info", evidence: result.partial ? (language === "vi" ? "Kết quả chỉ bao phủ một phần scope." : "The result covers only part of the scope.") : (language === "vi" ? "Toàn bộ scope đã được xử lý theo trạng thái scan." : "The scan completed for the reported scope."), action: language === "vi" ? "Xem các mục bị hạn chế và chạy lại khi quyền truy cập thay đổi." : "Review restricted entries and rescan when access changes." },
    { id: "unknown-metadata", severity: job.progress.unknownSizeEntries > 0 ? "warning" : "info", evidence: `${job.progress.unknownSizeEntries} ${language === "vi" ? "mục chưa biết kích thước" : "entries have unknown size"}.`, action: language === "vi" ? "Không suy diễn unknown thành 0 hoặc rác." : "Do not treat unknown values as zero or junk." },
    { id: "dominant-category", severity: topCategory ? "info" : "unavailable", evidence: topCategory ? `${topCategory.category}: ${topCategory.fileCount} files, ${bytes(topCategory.logicalBytes, language)}.` : (language === "vi" ? "Chưa có phân loại metadata." : "No metadata category is available."), action: language === "vi" ? "Dùng làm thông tin tham khảo; không tự động dọn dẹp." : "Use as context only; no automatic cleanup is inferred." },
    { id: "age-review", severity: topAge?.bucket === "365d+" ? "warning" : "info", evidence: topAge ? `${topAge.bucket}: ${topAge.fileCount} files, ${bytes(topAge.logicalBytes, language)}.` : (language === "vi" ? "Chưa có dữ liệu tuổi file." : "No file-age data is available."), action: language === "vi" ? "File cũ chỉ cần review thủ công theo ngữ cảnh." : "Old files require manual contextual review." },
  ];
  return <section className="storage-insights" aria-labelledby="storage-insights-title"><h3 id="storage-insights-title">{copy[language].insights}</h3><p className="muted">{language === "vi" ? "Insight có bằng chứng từ metadata scan; không phải kết luận file rác." : "Evidence-backed metadata insights; not a junk classification."}</p><div className="insight-grid">{insights.map(insight => <article className={`insight-card ${insight.severity}`} key={insight.id}><strong>{insight.id}</strong><p>{insight.evidence}</p><small>{insight.action}</small></article>)}</div></section>;
}

export function isCurrentScanUpdate(current: ScanJob, next: ScanJob): boolean {
  if (current.jobId !== next.jobId || isTerminal(current.status)) return false;
  if (isTerminal(next.status)) return true;
  if (current.status === "cancelling") return next.status === "cancelling";
  return current.status !== "running" || next.status !== "pending";
}

export default function StorageAnalyzer({ language, initialJob = null, onJobChange }: {
  language: Language; initialJob?: ScanJob | null; onJobChange?: (job: ScanJob) => void;
}) {
  const t = copy[language];
  const android = /Android/i.test(navigator.userAgent);
  const [path, setPath] = useState(""); const [scope, setScope] = useState<ScanScope | null>(null);
  const [job, setJob] = useState<ScanJob | null>(initialJob); const [error, setError] = useState<string | null>(null);
  const [snapshotError, setSnapshotError] = useState<"read" | "save" | null>(null);
  const [busy, setBusy] = useState(false); const [picking, setPicking] = useState(false); const [pickerCancelled, setPickerCancelled] = useState(false);
  const [pollEpoch, setPollEpoch] = useState(0);
  const [snapshots, setSnapshots] = useState<StorageSnapshot[]>([]);
  const alive = useRef(true);
  const pickerRequest: SharedRequestRef<Awaited<ReturnType<typeof pollAndroidScanScope>>> = useRef(null);
  const scanRequest: SharedRequestRef<ScanJob> = useRef(null);
  const historyRequest: SharedRequestRef<StorageSnapshot[]> = useRef(null);
  const actionInFlight = useRef(false);
  const currentJob = useRef(initialJob);
  const publishJob = (value: ScanJob, started = false) => {
    if (!started && currentJob.current && !isCurrentScanUpdate(currentJob.current, value)) return false;
    currentJob.current = value;
    setJob(value);
    onJobChange?.(value);
    return true;
  };
  useEffect(() => { alive.current = true; return () => { alive.current = false; }; }, []);
  useEffect(() => {
    void getOrCreateSharedRequest(historyRequest, getStorageSnapshotHistory)
      .then(value => { if (alive.current) setSnapshots(value); })
      .catch(() => { if (alive.current) setSnapshotError("read"); });
  }, []);
  useEffect(() => {
    if (!android) return;
    let disposed = false;
    void getOrCreateSharedRequest(pickerRequest, pollAndroidScanScope).then(outcome => {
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
    }, () => { if (alive.current) { setPicking(false); setError("picker_error"); } }, 120000, pickerRequest);
  }, [picking]);
  const jobId = job?.jobId; const terminal = job ? isTerminal(job.status) : true;
  useEffect(() => {
    if (!jobId || terminal) return;
    return poll(() => getStorageScan(jobId), value => {
      if (publishJob(value) && value.status === "completed") {
        void saveStorageSnapshot(value.jobId)
          .then(snapshot => { if (alive.current) setSnapshots(current => [...current, snapshot].slice(-20)); })
          .catch(() => { if (alive.current) setSnapshotError("save"); });
      }
      return isTerminal(value.status);
    }, () => { if (alive.current) setError("poll_error"); }, undefined, scanRequest);
  }, [jobId, terminal, pollEpoch]);
  const choose = async () => {
    if (actionInFlight.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null); setPickerCancelled(false);
    try { await requestAndroidScanScope(); if (alive.current) setPicking(true); }
    catch { if (alive.current) setError("picker_error"); }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const chooseWindowsFolder = async () => {
    if (actionInFlight.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null);
    try {
      const selected = await open({ directory: true, multiple: false, title: language === "vi" ? "Chọn thư mục để phân tích" : "Choose folder to analyze" });
      if (typeof selected === "string" && alive.current) { setPath(selected); setScope(null); setPickerCancelled(false); }
      else if (alive.current && selected === null) setPickerCancelled(true);
    } catch { if (alive.current) setError("picker_error"); }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const start = async () => {
    if (actionInFlight.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null);
    try {
      const selected = scope ?? await registerScanScope(path);
      if (!alive.current) return;
      setScope(selected);
      const started = await startStorageScan(selected.scopeId);
      if (alive.current) publishJob(started, true);
      else onJobChange?.(started);
    } catch (e) { if (alive.current) { setError(typeof e === "string" ? e : "scan_error"); setScope(null); } }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const cancel = async () => {
    if (!job || actionInFlight.current) return;
    actionInFlight.current = true;
    try { const updated = await cancelStorageScan(job.jobId); if (alive.current) publishJob(updated); }
    catch { if (alive.current) setError("cancel_error"); }
    finally { actionInFlight.current = false; }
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
    {snapshotError && <div role="alert"><p>{snapshotPersistenceMessage(snapshotError, language)}</p></div>}
    {job && <ScanResultView job={job} language={language} snapshots={snapshots} />}
  </section>;
}
