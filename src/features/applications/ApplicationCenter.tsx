import { useEffect, useMemo, useRef, useState } from "react";
import { formatBytes } from "../../app/format";
import { getApplicationReport, type ApplicationInfo, type ApplicationReport } from "../../app/device";
import { presentApplicationSource } from "../../app/presentation";

type Language = "vi" | "en";
type SortKey = "name" | "version" | "size";

export function filterAndSortApplications(applications: ApplicationInfo[], query: string, sort: SortKey): ApplicationInfo[] {
  const normalized = query.trim().toLocaleLowerCase();
  return applications
    .filter(item => !normalized || [item.name.value, item.version.value, item.publisher.value, item.identity].some(value => value?.toLocaleLowerCase().includes(normalized)))
    .sort((left, right) => {
      if (sort === "size") return (right.installedSizeBytes.value ?? -1) - (left.installedSizeBytes.value ?? -1);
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
  const [selected, setSelected] = useState<ApplicationInfo | null>(null);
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
      if (alive.current) { setError(true); setReport(null); }
    } finally {
      inFlight.current = false;
      if (alive.current) setLoading(false);
    }
  };
  useEffect(() => { alive.current = true; void refresh(); return () => { alive.current = false; }; }, []);
  useEffect(() => {
    if (!selected) return;
    const closeOnEscape = (event: KeyboardEvent) => { if (event.key === "Escape") setSelected(null); };
    document.addEventListener("keydown", closeOnEscape);
    return () => document.removeEventListener("keydown", closeOnEscape);
  }, [selected]);
  const applications = useMemo(() => filterAndSortApplications(report?.applications ?? [], query, sort), [report, query, sort]);
  const unavailable = vi ? "Không khả dụng" : "Unavailable";

  return <section className="panel application-center" aria-labelledby="application-center-title">
    <div className="panel-heading"><h2 id="application-center-title">{vi ? "Ứng dụng đã cài" : "Installed applications"}</h2><button type="button" onClick={() => void refresh()} disabled={loading}>{vi ? "Làm mới" : "Refresh"}</button></div>
    <p className="muted">{vi ? "Metadata chỉ đọc từ API nền tảng. Không có gỡ cài đặt hoặc thay đổi hệ thống." : "Read-only metadata from the platform API. Uninstall and system mutations are unavailable."}</p>
    {loading && <div className="notice" role="status">{vi ? "Đang đọc danh sách ứng dụng…" : "Reading applications…"}</div>}
    {error && <div className="notice error" role="alert">{vi ? "Không thể đọc danh sách ứng dụng." : "Unable to read applications."}<button type="button" onClick={() => void refresh()}>{vi ? "Thử lại" : "Retry"}</button></div>}
    {!loading && !error && report && <>
      <div className="application-coverage" role="status"><strong>{report.returnedCount}</strong> / {report.observedCount} {vi ? "mục quan sát được" : "observed entries"} · {report.status === "unsupported" ? (vi ? "Không hỗ trợ" : "Unsupported") : report.status === "partiallySupported" ? (vi ? "Phủ một phần" : "Partial coverage") : (vi ? "Sẵn sàng" : "Available")}{report.truncated && <span className="warning-text"> · {vi ? "Đã giới hạn ở 1.000 mục" : "Limited to 1,000 entries"}</span>}{report.inaccessibleCount > 0 && <span className="warning-text"> · {report.inaccessibleCount} {vi ? "nguồn bị từ chối" : "sources inaccessible"}</span>}</div>
      {report.reason && <p className="muted">{report.reason}</p>}
      {report.status === "unsupported" ? <div className="notice">{vi ? "Nền tảng này chưa cung cấp bộ đọc ứng dụng." : "This platform does not provide an application reader."}</div> : <>
        <div className="result-toolbar application-toolbar"><input value={query} onChange={event => setQuery(event.target.value)} placeholder={vi ? "Tìm ứng dụng" : "Search applications"} aria-label={vi ? "Tìm ứng dụng" : "Search applications"} /><select value={sort} onChange={event => setSort(event.target.value as SortKey)} aria-label={vi ? "Sắp xếp" : "Sort applications"}><option value="name">{vi ? "Tên" : "Name"}</option><option value="version">{vi ? "Phiên bản" : "Version"}</option><option value="size">{vi ? "Kích thước" : "Size"}</option></select></div>
        {applications.length === 0 ? <div className="notice">{vi ? "Không có ứng dụng phù hợp." : "No matching applications."}</div> : <ul className="application-list">{applications.map(item => <li key={item.identity}><button type="button" onClick={() => setSelected(item)}><strong>{metric(item.name, unavailable)}</strong><span>{metric(item.version, unavailable)} · {metric(item.publisher, unavailable)}</span><small>{item.installedSizeBytes.status === "available" && item.installedSizeBytes.value !== null ? formatBytes(item.installedSizeBytes.value) : unavailable}</small></button></li>)}</ul>}
      </>}
    </>}
    {selected && <div className="application-details" role="dialog" aria-modal="true" aria-labelledby="application-details-title"><div className="panel-heading"><h3 id="application-details-title">{metric(selected.name, unavailable)}</h3><button type="button" onClick={() => setSelected(null)} aria-label={vi ? "Đóng chi tiết" : "Close details"}>×</button></div><dl><dt>{vi ? "Package / identity" : "Package / identity"}</dt><dd>{selected.identity}</dd><dt>{vi ? "Phiên bản" : "Version"}</dt><dd>{metric(selected.version, unavailable)}</dd><dt>{vi ? "Nhà phát hành" : "Publisher"}</dt><dd>{metric(selected.publisher, unavailable)}</dd><dt>{vi ? "Kích thước cài đặt" : "Installed size"}</dt><dd>{selected.installedSizeBytes.value === null ? unavailable : formatBytes(selected.installedSizeBytes.value)}</dd><dt>{vi ? "Nguồn" : "Source"}</dt><dd>{presentApplicationSource(selected.source, language)}</dd></dl></div>}
  </section>;
}
