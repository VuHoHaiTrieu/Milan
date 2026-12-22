import { useEffect, useMemo, useRef, useState } from "react";
import { formatBytes } from "../../app/format";
import { getApplicationReport, saveApplicationWorkbook, type ApplicationInfo, type ApplicationReport } from "../../app/device";
import { presentApplicationSource } from "../../app/presentation";
import { AtlasIcon, Badge, Button, Dialog, EmptyState, Pagination } from "../../components/atlas";

type Language = "vi" | "en";
type SortKey = "name" | "version" | "size";

function reportedSize(item: ApplicationInfo) {
  return item.installedSizeBytes.status === "available" ? item.installedSizeBytes.value : null;
}

export function filterAndSortApplications(applications: ApplicationInfo[], query: string, sort: SortKey): ApplicationInfo[] {
  const normalized = query.trim().toLocaleLowerCase();
  return applications
    .filter(item => !normalized || [item.name.value, item.version.value, item.publisher.value, item.identity].some(value => value?.toLocaleLowerCase().includes(normalized)))
    .sort((left, right) => {
      if (sort === "size") return (reportedSize(right) ?? -1) - (reportedSize(left) ?? -1);
      return (sort === "version" ? right.version.value ?? "" : left.name.value ?? left.identity).localeCompare(sort === "version" ? left.version.value ?? "" : right.name.value ?? right.identity, undefined, { numeric: true, sensitivity: "base" });
    });
}

function metric(value: { value: string | number | null; status: string }, unavailable: string): string {
  return value.status === "available" && value.value !== null ? String(value.value) : unavailable;
}

export default function ApplicationCenter({ language }: { language: Language }) {
  const vi = language === "vi";
  const [report, setReport] = useState<ApplicationReport | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(false);
  const [query, setQuery] = useState("");
  const [sort, setSort] = useState<SortKey>("name");
  const [source, setSource] = useState("");
  const [page, setPage] = useState(0);
  const [selected, setSelected] = useState<ApplicationInfo | null>(null);
  const [exportPreview, setExportPreview] = useState(false);
  const [saving, setSaving] = useState(false);
  const [exportError, setExportError] = useState<string | null>(null);
  const [savedName, setSavedName] = useState<string | null>(null);
  const alive = useRef(true);
  const inFlight = useRef(false);

  const refresh = async () => {
    if (inFlight.current || !alive.current) return;
    inFlight.current = true;
    setLoading(true); setError(false);
    try {
      const next = await getApplicationReport();
      if (alive.current) setReport(next);
    } catch {
      if (alive.current) setError(true);
    } finally {
      inFlight.current = false;
      if (alive.current) setLoading(false);
    }
  };
  useEffect(() => { alive.current = true; void refresh(); return () => { alive.current = false; }; }, []);
  const applications = useMemo(() => filterAndSortApplications((report?.applications ?? []).filter(item => !source || item.source === source), query, sort), [report, query, sort, source]);
  const sources = [...new Set(report?.applications.map(item => item.source) ?? [])];
  const pageSize = 16;
  const pages = Math.max(1, Math.ceil(applications.length / pageSize));
  const current = Math.min(page, pages - 1);
  const rows = applications.slice(current * pageSize, (current + 1) * pageSize);
  const sizeCount = report?.applications.filter(item => reportedSize(item) !== null).length ?? 0;
  const exportTitle = vi ? "Xuất dung lượng ứng dụng (.xlsx)" : "Export application sizes (.xlsx)";
  const unavailable = vi ? "Không khả dụng" : "Unavailable";
  const appName = vi ? "Ứng dụng" : "Application";
  const publisher = vi ? "Nhà phát hành" : "Publisher";
  const version = vi ? "Phiên bản" : "Version";
  const size = vi ? "Dung lượng cài đặt" : "Installed size";
  const estimated = vi ? "Ước tính từ bộ cài" : "Installer estimate";
  const installedSize = (item: ApplicationInfo) => {
    const value = reportedSize(item);
    if (value === null) return <><span aria-hidden="true">—</span><span className="sr-only">{unavailable}</span></>;
    return <span title={item.installedSizeEstimated ? estimated : undefined}>
      {item.installedSizeEstimated && <><span aria-hidden="true">≈ </span><span className="sr-only">{estimated} </span></>}
      {formatBytes(value, language)}
    </span>;
  };

  async function saveWorkbook() {
    if (report?.workbookId === undefined || saving) return;
    setExportPreview(false);
    setSaving(true);
    setSavedName(null);
    setExportError(null);
    try {
      const receipt = await saveApplicationWorkbook(report.workbookId, crypto.randomUUID(), language);
      if (alive.current && receipt) setSavedName(receipt.name);
    } catch (reason) {
      if (alive.current) setExportError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      if (alive.current) setSaving(false);
    }
  }

  function workbookError(code: string) {
    if (code === "report_expired") return vi ? "Danh sách đã hết hạn. Hãy làm mới và thử lại." : "The inventory has expired. Refresh it and try again.";
    if (code === "report_already_exists") return vi ? "Tệp đã tồn tại. Hãy chọn tên mới." : "The file already exists. Choose a new name.";
    if (code === "report_incomplete_file") return vi ? "Chưa xác minh được tệp. Tệp đích có thể chưa hoàn chỉnh." : "The file could not be verified. It may be incomplete.";
    if (code === "report_invalid_path") return vi ? "Chọn tên .xlsx mới trong thư mục cục bộ có thể truy cập." : "Choose a new .xlsx file in an accessible local folder.";
    if (code === "assistant_busy") return vi ? "Milan đang xử lý yêu cầu khác." : "Milan is handling another request.";
    return vi ? "Không thể lưu bảng tính." : "Could not save the workbook.";
  }

  return <section className="panel application-center" aria-labelledby="application-center-title">
    <div className="panel-heading"><h2 id="application-center-title">{vi ? "Ứng dụng đã cài" : "Installed applications"}</h2><Button onClick={() => void refresh()} disabled={loading || saving}>{vi ? "Làm mới" : "Refresh"}</Button></div>
    {loading && !report && <div className="notice atlas-skeleton" role="status">{vi ? "Đang đọc danh sách ứng dụng…" : "Reading applications…"}</div>}
    {error && <div className="notice error" role="alert">{vi ? "Không thể đọc danh sách ứng dụng." : "Unable to read applications."}<button type="button" onClick={() => void refresh()}>{vi ? "Thử lại" : "Retry"}</button></div>}
    {report && <>
      <div className="application-coverage" role="status"><span><strong>{report.returnedCount}</strong> / {report.observedCount} {vi ? "mục quan sát được" : "observed entries"}</span>{report.status === "partiallySupported" && <Badge state="warning">{vi ? "Dữ liệu một phần" : "Partial coverage"}</Badge>}{report.truncated && <Badge>{vi ? "Đã giới hạn ở 1.000 mục" : "Limited to 1,000 entries"}</Badge>}{report.inaccessibleCount > 0 && <Badge state="warning">{report.inaccessibleCount} {vi ? "nguồn bị từ chối" : "sources inaccessible"}</Badge>}</div>
      {report.status === "unsupported" ? <div className="notice">{vi ? "Nền tảng này chưa cung cấp bộ đọc ứng dụng." : "This platform does not provide an application reader."}</div> : <>
        {report.returnedCount > 0 && <p className="muted">
          {vi ? `${sizeCount}/${report.returnedCount} mục có thông tin dung lượng cài đặt.` : `${sizeCount}/${report.returnedCount} entries report an installed size.`}
          {report.applications.some(item => item.installedSizeEstimated && reportedSize(item) !== null) &&
            <> {vi ? "≈ Dung lượng do bộ cài ước tính." : "≈ Size estimated by the installer."}</>}
        </p>}
        {report.workbookId !== undefined && <div className="button-row">
          <Button disabled={loading || saving} onClick={() => setExportPreview(true)}>{exportTitle}</Button>
          {saving && <span role="status">{vi ? "Đang lưu bảng tính…" : "Saving the workbook…"}</span>}
          {savedName && <span role="status">{vi ? "Đã lưu và kiểm tra tệp" : "Saved and verified"} <strong dir="auto">{savedName}</strong></span>}
          {exportError && <span className="notice error" role="alert">{workbookError(exportError)}</span>}
        </div>}
        <div className="result-toolbar application-toolbar"><input value={query} onChange={event => { setQuery(event.target.value); setPage(0); }} placeholder={vi ? "Tìm ứng dụng" : "Search applications"} aria-label={vi ? "Tìm ứng dụng" : "Search applications"} />
          <select value={sort} onChange={event => { setSort(event.target.value as SortKey); setPage(0); }} aria-label={vi ? "Sắp xếp" : "Sort applications"}><option value="name">{vi ? "Tên" : "Name"}</option><option value="version">{version}</option><option value="size">{size}</option></select>
          {sources.length > 1 && <select value={source} onChange={event => { setSource(event.target.value); setPage(0); }} aria-label={vi ? "Nguồn ứng dụng" : "Application source"}><option value="">{vi ? "Mọi nguồn" : "All sources"}</option>{sources.map(value => <option key={value} value={value}>{presentApplicationSource(value, language)}</option>)}</select>}
        </div>
        {rows.length === 0 ? <EmptyState icon="applications" title={vi ? "Không có ứng dụng phù hợp" : "No matching applications"} /> : <>
          <table className="application-table"><thead><tr><th scope="col" className="app-name-column">{appName}</th><th scope="col" className="app-publisher-column">{publisher}</th><th scope="col" className="app-version-column">{version}</th><th scope="col" className="app-size-column">{size}</th></tr></thead>
            <tbody>{rows.map(item => <tr key={item.identity}><td><Button tone="quiet" onClick={() => setSelected(item)}>
              <span className="app-fallback"><AtlasIcon name="applications" /></span><span><strong>{metric(item.name, unavailable)}</strong><small className="app-mobile-publisher">{metric(item.publisher, "—")}</small></span></Button></td>
              <td className="app-publisher-column">{metric(item.publisher, "—")}</td><td className="app-version-column">{metric(item.version, "—")}</td><td>{installedSize(item)}</td></tr>)}</tbody></table>
          <Pagination page={current} pages={pages} count={applications.length} language={language} onPage={setPage} />
        </>}
      </>}
    </>}
    {exportPreview && report && <Dialog label={exportTitle} closeLabel={vi ? "Đóng" : "Close"} onClose={() => setExportPreview(false)}>
      <p>{vi
        ? `Xuất toàn bộ ${report.returnedCount} mục trong lần đọc hiện tại, gồm ${sizeCount} mục có dung lượng. Bảng sắp xếp theo dung lượng giảm dần và tính tổng phần đã báo cáo, gồm cả ước tính từ bộ cài.`
        : `Export all ${report.returnedCount} entries from the current inventory, including ${sizeCount} with reported sizes. The workbook sorts by size and totals reported values, including installer estimates.`}</p>
      <Button tone="primary" onClick={() => void saveWorkbook()}>{vi ? "Chọn vị trí lưu tệp mới" : "Choose where to save a new file"}</Button>
    </Dialog>}
    {selected && <Dialog label={metric(selected.name, unavailable)} closeLabel={vi ? "Đóng chi tiết" : "Close details"} onClose={() => setSelected(null)}>
      <dl className="detail-facts"><dt>{version}</dt><dd>{metric(selected.version, unavailable)}</dd><dt>{publisher}</dt><dd>{metric(selected.publisher, unavailable)}</dd><dt>{size}</dt><dd>{installedSize(selected)}</dd><dt>{vi ? "Nguồn" : "Source"}</dt><dd>{presentApplicationSource(selected.source, language)}</dd></dl>
      <details><summary>{vi ? "Chi tiết kỹ thuật" : "Technical details"}</summary><code className="break-value">{selected.identity}</code></details>
    </Dialog>}
  </section>;
}
