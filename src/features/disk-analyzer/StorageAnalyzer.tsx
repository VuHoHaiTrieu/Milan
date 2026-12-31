import { useCallback, useEffect, useRef, useState } from "react";
import { cancelStorageScan, getStorageScan, getStorageSnapshotHistory, pollAndroidScanScope, requestAndroidScanScope, requestWindowsScanScope, saveStorageSnapshot,
  getSystemSnapshotWithTimeout, startStorageScan, type DeviceSnapshot, type FileSearchQuery, type ScanJob, type ScanScope, type ScanStatus, type StorageSnapshot } from "../../app/device";
import { poll } from "./poll";
import DuplicateVerification from "./DuplicateVerification";
import { RankedFileList, StorageTreemap } from "../../components/visualization";
import { compareStorageSnapshots } from "./snapshotComparison";
import type { SnapshotComparison } from "./snapshotComparison";
import { getOrCreateSharedRequest, type SharedRequestRef } from "../../app/asyncRequest";
import { AtlasIcon, Badge, Button, EmptyState } from "../../components/atlas";
import VolumeList from "../../components/VolumeList";
import { StorageSearch, StorageSearchCriteria, StorageSearchResults } from "./StorageSearch";

const copy = {
  vi: {
    title: "Phân tích thư mục chỉ đọc", choose: "Chọn thư mục", path: "Thư mục đã chọn", start: "Bắt đầu phân tích", cancel: "Hủy", idle: "Chưa chọn thư mục",
    pending: "Đang chuẩn bị", running: "Đang phân tích", cancelling: "Đang yêu cầu hủy", completed: "Đã hoàn tất", cancelled: "Đã hủy", failed: "Phân tích thất bại",
    picking: "Đang chờ chọn thư mục", pickerCancelled: "Đã hủy chọn thư mục", error: "Không thể thực hiện yêu cầu. Hãy thử chọn lại thư mục.",
    partial: "Kết quả một phần — không đại diện toàn bộ thư mục", empty: "Không có tệp trong phạm vi đã quét", noResults: "Chưa có tệp nào được ghi nhận; không kết luận thư mục rỗng.",
    files: "Số tệp", dirs: "Số thư mục", bytes: "Tổng kích thước logic đã biết", unknown: "Không rõ kích thước", errors: "Cảnh báo / lỗi", skipped: "Mục không truy cập được",
    hint: "Milan chỉ xem thông tin như tên và kích thước tệp trong thư mục bạn chọn.",
    sizes: "Kích thước tệp có thể khác dung lượng chiếm trên ổ. Nhiều tên cùng trỏ tới một tệp có thể được đếm nhiều lần. Tệp chưa rõ kích thước được ghi riêng.", duplicateTitle: "Tệp có thể trùng", duplicateHint: "Các tệp này có cùng kích thước. Cần so sánh nội dung để xác nhận bản sao.", duplicateTruncated: "Đã đạt giới hạn số nhóm có thể hiển thị.",
    top: "Các tệp lớn nhất đã quan sát (tối đa 20)", denied: "Quyền truy cập không còn hợp lệ hoặc mục bị khóa.", quota: "Đã chạm giới hạn tài nguyên; một số mục chưa được quét.", search: "Tìm trong kết quả", extension: "Bộ lọc phần mở rộng", allCategories: "Mọi loại tệp", minBytes: "Byte tối thiểu", maxBytes: "Byte tối đa", sortField: "Trường sắp xếp", sortSize: "Kích thước", sortName: "Tên", sortModified: "Ngày sửa", toggleSort: "Đổi chiều sắp xếp", pagination: "Phân trang", insights: "Tổng hợp kết quả",
    provider: "Không đọc được thông tin tệp từ nguồn lưu trữ.", invalid: "Thông tin tệp hoặc phạm vi không hợp lệ; mục đã được bỏ qua.",
  },
  en: {
    title: "Read-only folder analyzer", choose: "Choose folder", path: "Selected folder", start: "Start analysis", cancel: "Cancel", idle: "No folder selected",
    pending: "Preparing", running: "Analyzing", cancelling: "Cancellation requested", completed: "Completed", cancelled: "Cancelled", failed: "Analysis failed",
    picking: "Waiting for folder selection", pickerCancelled: "Folder selection cancelled", error: "Request failed. Try selecting the folder again.",
    partial: "Partial results — not a complete folder inventory", empty: "No files in the scanned scope", noResults: "No files recorded yet; this does not mean the folder is empty.",
    files: "Files", dirs: "Directories", bytes: "Known logical bytes", unknown: "Unknown size", errors: "Warnings / errors", skipped: "Inaccessible entries",
    hint: "Milan reads information such as file names and sizes in the folder you select.",
    sizes: "File size can differ from disk space used. Multiple names for the same file may be counted separately. Files with unknown sizes are listed separately.", duplicateTitle: "Possible duplicates", duplicateHint: "These files share a size. Confirming a duplicate requires comparing the contents.", duplicateTruncated: "The report reached its group limit.",
    top: "Largest files observed (up to 20)", denied: "Access is no longer granted or the entry is locked.", quota: "Resource limit reached; some entries were not scanned.", search: "Search observed results", extension: "Extension filter", allCategories: "All categories", minBytes: "Minimum bytes", maxBytes: "Maximum bytes", sortField: "Sort field", sortSize: "Size", sortName: "Name", sortModified: "Modified", toggleSort: "Toggle sort direction", pagination: "Pagination", insights: "Storage Insights",
    provider: "Could not read metadata from the provider.", invalid: "Invalid metadata or scope; the entry was skipped.",
  },
} as const;
type Language = keyof typeof copy;
export function snapshotPersistenceMessage(kind: "read" | "save", language: Language, code?: string): string {
  const vi = language === "vi";
  const problem = code?.split(":")[1];
  const space = problem === "space" || code?.endsWith(":112") || code?.endsWith(":39");
  const permission = problem === "permission";
  const busy = code?.endsWith(":32") || code?.endsWith(":33");
  if (kind === "read") return vi ? "Không thể đọc lịch sử phân tích cục bộ." : "Local scan history could not be read.";
  const prefix = space ? (vi ? "Ổ lưu lịch sử đã hết chỗ." : "The history drive is full.")
    : busy ? (vi ? "Tệp lịch sử đang được sử dụng." : "The history file is in use.")
    : code === "snapshot_commit_error:permission:5" ? (vi ? "Windows từ chối thay thế tệp lịch sử. Tệp có thể đang được dùng hoặc Milan thiếu quyền ghi." : "Windows denied the replacement. The history file may be in use or Milan may lack write access.")
    : permission ? (vi ? "Milan không có quyền ghi vào nơi lưu lịch sử." : "Milan does not have permission to write the history.")
    : code?.includes("decode") || code?.includes("schema") ? (vi ? "Tệp lịch sử không đọc được. Milan đã bảo toàn tệp." : "The history file is unreadable. Milan kept it intact.")
    : (vi ? "Không thể lưu bản phân tích cục bộ." : "The scan summary could not be saved locally.");
  return `${prefix} ${vi ? "Kết quả chỉ có trong phiên hiện tại." : "The results remain available in this session."}`;
}
export function snapshotComparisonMessage(comparison: SnapshotComparison, language: Language): string | null {
  if (comparison.comparable) return null;
  if (comparison.reason === "legacyScope") {
    return language === "vi" ? "Milan chưa thể xác nhận hai bản ghi cũ thuộc cùng thư mục."
      : "Milan cannot verify that these older snapshots refer to the same folder.";
  }
  const messages = {
    vi: { missing: "Cần hai bản phân tích hoàn chỉnh của cùng thư mục để so sánh.", scopeMismatch: "Hai bản phân tích thuộc các phạm vi khác nhau.", schemaMismatch: "Hai bản ghi dùng định dạng khác nhau.", incomplete: "Một bản phân tích chưa hoàn chỉnh.", invalidTime: "Một bản ghi có thời điểm không hợp lệ.", nonPositiveInterval: "Hai thời điểm phân tích không theo đúng thứ tự." },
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
  if (code.startsWith("invalid_search")) return language === "vi" ? "Kiểm tra lại điều kiện tìm tệp." : "Check the file search filters.";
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
const categoryLabels: Record<string, readonly [string, string]> = {
  images: ["Ảnh", "Images"], videos: ["Video", "Videos"], audio: ["Âm thanh", "Audio"],
  documents: ["Tài liệu", "Documents"], archives: ["Tệp nén", "Archives"],
  installers: ["Bộ cài", "Installers"], apk: ["Gói Android", "Android packages"],
  source: ["Mã nguồn", "Source code"], temporary: ["Đuôi tệp tạm", "Temporary file extensions"],
  logs: ["Nhật ký", "Logs"], other: ["Khác", "Other"],
};
const ageLabels: Record<string, readonly [string, string]> = {
  "0-7d": ["0–7 ngày", "0–7 days"], "8-30d": ["8–30 ngày", "8–30 days"],
  "31-90d": ["31–90 ngày", "31–90 days"], "91-365d": ["91–365 ngày", "91–365 days"],
  "365d+": ["Hơn 365 ngày", "Over 365 days"],
};

function storageLabel(labels: typeof categoryLabels, value: string, language: Language): string {
  if (Object.prototype.hasOwnProperty.call(labels, value)) return labels[value][language === "vi" ? 0 : 1];
  return language === "vi" ? "Chưa xác định" : "Unknown";
}

export function storageCategoryLabel(category: string, language: Language): string {
  return storageLabel(categoryLabels, category, language);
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
    {job.result?.search && <StorageSearchResults report={job.result.search} language={language} />}
    {job.result && <>
      {(job.result.categories?.length || job.result.ages?.length) ? <div className="analysis-breakdown">
        <div><h3>{language === "vi" ? "Loại tệp" : "File type"}</h3><ul>{[...(job.result.categories ?? [])].sort((a, b) => b.logicalBytes - a.logicalBytes).map(item =>
          <li key={item.category}><span>{storageLabel(categoryLabels, item.category, language)}</span><strong>{count(item.fileCount)} · {bytes(item.logicalBytes, language)}</strong></li>)}</ul></div>
        <div><h3>{language === "vi" ? "Thời gian từ lần sửa cuối" : "Time since last edit"}</h3><ul>{(job.result.ages ?? []).map(item =>
          <li key={item.bucket}><span>{storageLabel(ageLabels, item.bucket, language)}</span><strong>{count(item.fileCount)} · {bytes(item.logicalBytes, language)}</strong></li>)}</ul></div>
      </div> : null}
      {(job.result.duplicateCandidates?.length || job.result.duplicateCandidatesTruncated) ? <section className="duplicate-candidates" aria-labelledby="duplicate-candidates-title"><h3 id="duplicate-candidates-title">{t.duplicateTitle}</h3><p className="muted">{t.duplicateHint}</p>{job.result.duplicateCandidates?.map(group => <article key={`${group.logicalSizeBytes}-${group.entries[0]?.relativePath ?? "group"}`}><strong>{bytes(group.logicalSizeBytes, language)} · {count(group.entries.length)} {language === "vi" ? "mục" : "entries"}</strong><ul>{group.entries.slice(0, 10).map(entry => <li key={entry.relativePath}>{entry.relativePath}</li>)}</ul>{group.entries.length > 10 && <small>+{count(group.entries.length - 10)} {language === "vi" ? "mục khác" : "more"}</small>}</article>)}{job.result.duplicateCandidatesTruncated && <p className="notice">{t.duplicateTruncated}</p>}</section> : null}
      {job.status === "completed" && job.result.scope.platform === "windows" && Boolean(job.result.duplicateCandidates?.length) &&
        <DuplicateVerification key={job.jobId} jobId={job.jobId} language={language} />}
      <details className="storage-preview-filters"><summary><AtlasIcon name="filter" /> {language === "vi" ? "Bộ lọc tệp" : "File filters"}</summary><div className="result-toolbar explorer-filters"><input value={query} onChange={event => { setQuery(event.target.value); setPage(0); }} placeholder={t.search} aria-label={t.search} /><input value={extension} onChange={event => { setExtension(event.target.value); setPage(0); }} placeholder=".ext" aria-label={t.extension} /><select value={category} onChange={event => { setCategory(event.target.value); setPage(0); }} aria-label={language === "vi" ? "Phân loại" : "Category filter"}><option value="">{t.allCategories}</option>{availableCategories.map(value => <option key={value} value={value}>{storageLabel(categoryLabels, value, language)}</option>)}</select><input type="number" min="0" value={minSize} onChange={event => { setMinSize(event.target.value); setPage(0); }} placeholder={t.minBytes} aria-label={t.minBytes} /><input type="number" min="0" value={maxSize} onChange={event => { setMaxSize(event.target.value); setPage(0); }} placeholder={t.maxBytes} aria-label={t.maxBytes} /><select value={sort} onChange={event => setSort(event.target.value as typeof sort)} aria-label={t.sortField}><option value="size">{t.sortSize}</option><option value="name">{t.sortName}</option><option value="modified">{t.sortModified}</option></select><button type="button" onClick={() => setDescending(current => !current)} aria-label={t.toggleSort}>{descending ? "↓" : "↑"}</button></div></details>
      <StorageTreemap entries={visible} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} title={language === "vi" ? "Bản đồ lưu trữ" : "Storage map"} ariaLabel={language === "vi" ? "Bản đồ theo tỷ lệ kích thước logic quan sát được" : "Treemap proportional to observed logical file sizes"} />
      <RankedFileList entries={visible} emptyLabel={isEmptyComplete(job) ? t.empty : t.noResults} formatSize={value => value === null ? t.unknown : bytes(value, language)} title={language === "vi" ? "Các tệp lớn nhất đã quan sát" : "Largest observed files"} />
      {comparison.comparable && <p className="muted" role="status">{language === "vi" ? "Thay đổi so với bản phân tích trước" : "Change since previous scan summary"} · {comparison.bytesDelta >= 0 ? "+" : ""}{bytes(comparison.bytesDelta, language)} · {comparison.filesDelta >= 0 ? "+" : ""}{comparison.filesDelta} {language === "vi" ? "tệp" : "files"}</p>}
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
  const vi = language === "vi";
  const details = (label: string, files: number, size: number) =>
    `${label} · ${new Intl.NumberFormat(language).format(files)} ${vi ? "tệp" : "files"} · ${bytes(size, language)}`;
  const insights = [
    { id: "coverage", title: vi ? "Phạm vi đã quét" : "Scan coverage", severity: result.partial ? "warning" : "info",
      evidence: result.partial ? (vi ? "Đã đọc một phần thư mục." : "Read part of the folder.")
        : (vi ? "Đã đọc thông tin tệp trong thư mục đã chọn." : "Read file information in the selected folder."),
      action: result.partial ? (vi ? "Xem các mục bị hạn chế rồi thử lại khi có quyền." : "Review restricted entries and rescan when access changes.") : null },
    { id: "sizes", title: vi ? "Kích thước chưa rõ" : "Unknown sizes", severity: job.progress.unknownSizeEntries > 0 ? "warning" : "info",
      evidence: `${new Intl.NumberFormat(language).format(job.progress.unknownSizeEntries)} ${vi ? "mục" : "entries"}`, action: null },
    { id: "type", title: vi ? "Loại tệp có tổng kích thước lớn nhất" : "Largest file type by total size", severity: topCategory ? "info" : "unavailable",
      evidence: topCategory ? details(storageLabel(categoryLabels, topCategory.category, language), topCategory.fileCount, topCategory.logicalBytes)
        : (vi ? "Chưa xác định được loại tệp." : "File type information is unavailable."), action: null },
    { id: "age", title: vi ? "Nhóm theo thời gian sửa" : "Time since last edit", severity: topAge?.bucket === "365d+" ? "warning" : "info",
      evidence: topAge ? details(storageLabel(ageLabels, topAge.bucket, language), topAge.fileCount, topAge.logicalBytes)
        : (vi ? "Chưa có ngày sửa tệp." : "File modification dates are unavailable."), action: null },
  ];
  return <section className="storage-insights" aria-labelledby="storage-insights-title">
    <h3 id="storage-insights-title">{copy[language].insights}</h3>
    <div className="insight-grid">{insights.map(insight => <article className={`insight-card ${insight.severity}`} key={insight.id}>
      <strong>{insight.title}</strong><p>{insight.evidence}</p>{insight.action && <small>{insight.action}</small>}
    </article>)}</div>
  </section>;
}

export function isCurrentScanUpdate(current: ScanJob, next: ScanJob): boolean {
  if (current.jobId !== next.jobId || isTerminal(current.status)) return false;
  if (isTerminal(next.status)) return true;
  if (current.status === "cancelling") return next.status === "cancelling";
  return current.status !== "running" || next.status !== "pending";
}

export default function StorageAnalyzer({ language, initialJob = null, onJobChange, volumes = [], fileSearch = null }: {
  language: Language; initialJob?: ScanJob | null; onJobChange?: (job: ScanJob) => void; volumes?: DeviceSnapshot["storage"]; fileSearch?: FileSearchQuery | null;
}) {
  const t = copy[language];
  const vi = language === "vi";
  const android = /Android/i.test(navigator.userAgent);
  const [scope, setScope] = useState<ScanScope | null>(null);
  const [confirmedSearchScope, setConfirmedSearchScope] = useState<ScanScope | null>(null);
  const [job, setJob] = useState<ScanJob | null>(initialJob); const [error, setError] = useState<string | null>(null);
  const [snapshotError, setSnapshotError] = useState<{ kind: "read" | "save"; code?: string } | null>(null);
  const [saving, setSaving] = useState(false);
  const [saved, setSaved] = useState(false);
  const [observedVolumes, setObservedVolumes] = useState<DeviceSnapshot["storage"]>([]);
  const [busy, setBusy] = useState(false); const [picking, setPicking] = useState(false); const [pickerCancelled, setPickerCancelled] = useState(false);
  const [pollEpoch, setPollEpoch] = useState(0);
  const [snapshots, setSnapshots] = useState<StorageSnapshot[]>([]);
  const alive = useRef(true);
  const pickerRequest: SharedRequestRef<Awaited<ReturnType<typeof pollAndroidScanScope>>> = useRef(null);
  const scanRequest: SharedRequestRef<ScanJob> = useRef(null);
  const historyRequest: SharedRequestRef<StorageSnapshot[]> = useRef(null);
  const saveInFlight = useRef(false);
  const historyRevision = useRef(0);
  const actionInFlight = useRef(false);
  const pickedHere = useRef(false);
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
    const revision = historyRevision.current;
    void getOrCreateSharedRequest(historyRequest, getStorageSnapshotHistory)
      .then(value => { if (alive.current && revision === historyRevision.current) setSnapshots(value); })
      .catch(cause => { if (alive.current && revision === historyRevision.current) setSnapshotError({ kind: "read", code: typeof cause === "string" ? cause : undefined }); });
  }, []);
  const needsVolumes = !volumes.length;
  useEffect(() => {
    if (!needsVolumes) return;
    let disposed = false;
    void getSystemSnapshotWithTimeout().then(value => { if (!disposed) setObservedVolumes(value.storage); }).catch(() => {});
    return () => { disposed = true; };
  }, [needsVolumes]);
  const persist = useCallback(async (id: string) => {
    if (saveInFlight.current) return;
    saveInFlight.current = true;
    historyRevision.current++;
    setSaving(true);
    setSaved(false);
    setSnapshotError(null);
    try {
      const snapshot = await saveStorageSnapshot(id);
      if (alive.current) {
        setSnapshots(current => [...current.filter(item => item.snapshotId !== snapshot.snapshotId), snapshot].slice(-20));
        setSaved(true);
        const revision = historyRevision.current;
        void getStorageSnapshotHistory().then(history => {
          if (alive.current && revision === historyRevision.current) setSnapshots(history);
        }).catch(cause => {
          if (alive.current && revision === historyRevision.current) setSnapshotError({ kind: "read", code: typeof cause === "string" ? cause : undefined });
        });
      }
    } catch (cause) {
      if (alive.current) setSnapshotError({ kind: "save", code: typeof cause === "string" ? cause : undefined });
    } finally {
      saveInFlight.current = false;
      if (alive.current) setSaving(false);
    }
  }, []);
  useEffect(() => {
    if (!android) return;
    let disposed = false;
    void getOrCreateSharedRequest(pickerRequest, pollAndroidScanScope).then(outcome => {
      if (disposed) return;
      if (outcome.scope) setScope(outcome.scope);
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
      if (outcome.status === "selected" && outcome.scope) {
        setScope(outcome.scope);
        if (pickedHere.current) setConfirmedSearchScope(outcome.scope);
      }
      else if (outcome.status === "cancelled") setPickerCancelled(true);
      else setError("picker_error");
      pickedHere.current = false;
      return true;
    }, () => { if (alive.current) { setPicking(false); setError("picker_error"); } }, 120000, pickerRequest);
  }, [picking]);
  const jobId = job?.jobId; const terminal = job ? isTerminal(job.status) : true;
  useEffect(() => {
    if (!jobId || terminal) return;
    return poll(() => getStorageScan(jobId), value => {
      publishJob(value);
      return isTerminal(value.status);
    }, () => { if (alive.current) setError("poll_error"); }, undefined, scanRequest);
  }, [jobId, terminal, pollEpoch]);
  const completedJob = job?.status === "completed" && job.result !== null ? job.jobId : null;
  useEffect(() => {
    if (completedJob && !fileSearch) void persist(completedJob);
  }, [completedJob, fileSearch, persist]);
  const choose = async () => {
    if (actionInFlight.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null); setPickerCancelled(false);
    try {
      await requestAndroidScanScope();
      if (alive.current) { pickedHere.current = true; setPicking(true); }
    }
    catch { if (alive.current) setError("picker_error"); }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const chooseWindowsFolder = async () => {
    if (actionInFlight.current) return;
    actionInFlight.current = true;
    setBusy(true); setError(null); setPickerCancelled(false);
    try {
      const selected = await requestWindowsScanScope(language);
      if (!alive.current) return;
      if (selected) { setScope(selected); setConfirmedSearchScope(selected); }
      else setPickerCancelled(true);
    } catch (cause) {
      if (alive.current) {
        setScope(null);
        setError(typeof cause === "string" ? cause : "picker_error");
      }
    }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const start = async (search?: FileSearchQuery, selected = scope) => {
    if (actionInFlight.current || !selected) return;
    actionInFlight.current = true;
    setBusy(true); setError(null);
    try {
      const started = await startStorageScan(selected.scopeId, 20, search);
      if (alive.current) { setSaved(false); setSnapshotError(null); publishJob(started, true); }
      else onJobChange?.(started);
    } catch (e) {
      if (alive.current) {
        const code = typeof e === "string" ? e : "scan_error";
        setError(code);
        if (["invalid_scope", "stale_scope", "stale_or_unsafe_scope"].includes(code)) {
          setScope(null);
          setConfirmedSearchScope(null);
        }
      }
    }
    finally { actionInFlight.current = false; if (alive.current) setBusy(false); }
  };
  const cancel = async () => {
    if (!job || actionInFlight.current) return;
    actionInFlight.current = true;
    try { const updated = await cancelStorageScan(job.jobId); if (alive.current) publishJob(updated); }
    catch { if (alive.current) setError("cancel_error"); }
    finally { actionInFlight.current = false; }
  };
  const disabled = busy || picking || !terminal || saving;
  return <div className="storage-page">
    <div className="storage-layout">
    <section className="atlas-card"><h2>{vi ? "Các ổ đĩa" : "Drives"}</h2><VolumeList volumes={needsVolumes ? observedVolumes : volumes} language={language} android={android} /></section>
    <section className="atlas-card analyzer" aria-labelledby="analyzer-title" aria-busy={busy || picking}>
    <div className="panel-heading"><h2 id="analyzer-title">{t.title}</h2><Badge>{vi ? "Chỉ đọc" : "Read-only"}</Badge></div>
    <p className="muted">{t.hint}</p>
    {fileSearch && <section className="storage-search">
      <h3>{vi ? "Bộ lọc từ Trợ lý" : "Filters from Assistant"}</h3>
      <StorageSearchCriteria query={fileSearch} language={language} />
    </section>}
    <div className="scan-controls">
      <output className="selected-scope" aria-label={t.path}>{fileSearch ? confirmedSearchScope?.displayName ?? t.idle : scope?.displayName ?? job?.result?.scope.displayName ?? t.idle}</output>
      <Button disabled={disabled} onClick={() => void (android ? choose() : chooseWindowsFolder())}>{t.choose}</Button>
      {fileSearch
        ? <Button tone="primary" disabled={disabled || !confirmedSearchScope} onClick={() => void start(fileSearch, confirmedSearchScope)}>{vi ? "Tìm theo bộ lọc" : "Search with these filters"}</Button>
        : <Button tone="primary" disabled={disabled || !scope} onClick={() => void start()}>{t.start}</Button>}
      {!terminal && <Button onClick={() => void cancel()}>{t.cancel}</Button>}
    </div>
    {scope && !fileSearch && <StorageSearch language={language} disabled={disabled} onSearch={query => void start(query)} />}
    {picking && <p role="status">{t.picking}</p>}{pickerCancelled && <p role="status">{t.pickerCancelled}</p>}
    {error && <div role="alert"><p>{errorText(error, language)}</p>{job && !terminal && <button type="button" onClick={() => { setError(null); setPollEpoch(value => value + 1); }}>{language === "vi" ? "Đọc lại trạng thái" : "Retry status query"}</button>}</div>}
    {snapshotError && <div className="notice error" role="alert"><span>{snapshotPersistenceMessage(snapshotError.kind, language, snapshotError.code)}</span>
      {completedJob && snapshotError.kind === "save" && <Button onClick={() => void persist(completedJob)}>{vi ? "Thử lưu lại" : "Retry saving"}</Button>}
      {snapshotError.code && <details><summary>{vi ? "Chi tiết lỗi" : "Error details"}</summary><code>{snapshotError.code}</code></details>}
    </div>}
    {saving && <p role="status">{vi ? "Đang lưu bản phân tích…" : "Saving scan summary…"}</p>}
    {saved && <p role="status" className="storage-saved"><AtlasIcon name="check"/> {vi ? "Đã lưu vào lịch sử" : "Saved to history"}</p>}
    {!job && <EmptyState icon="storage" title={vi ? "Chọn thư mục để bắt đầu" : "Choose a folder to start"} />}
    </section></div>
    {job && <section className="atlas-card"><h2>{vi ? "Kết quả phân tích" : "Analysis results"}</h2>
      {!terminal && <progress aria-label={vi ? "Đang quét thư mục" : "Scanning selected folder"} />}
      <ScanResultView key={job.jobId} job={job} language={language} snapshots={snapshots} /><details><summary>{vi ? "Cách tính kích thước" : "How sizes are counted"}</summary><p>{t.sizes}</p></details>
    </section>}
    <section className="atlas-card snapshot-history"><h2>{vi ? "Lịch sử phân tích" : "Scan history"}</h2>
      <p className="muted">{vi ? "Milan chỉ lưu số liệu tổng hợp. Tên và nội dung tệp không được lưu." : "History stores totals only. File names and contents are excluded."}</p>
      {snapshots.length ? <ul>{snapshots.slice(-5).reverse().map(snapshot => <li key={snapshot.snapshotId}><time>{new Date(Number(snapshot.createdAtMs)).toLocaleString(language)}</time><strong>{bytes(snapshot.bytesKnown, language)} · {snapshot.filesProcessed} {vi ? "tệp" : "files"}</strong></li>)}</ul>
        : <p className="muted">{vi ? "Chưa có bản phân tích để hiển thị." : "No saved scan summaries to show."}</p>}
    </section>
  </div>;
}
