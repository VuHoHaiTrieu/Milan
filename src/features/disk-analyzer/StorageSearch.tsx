import { useId, useState, type FormEvent } from "react";
import type { FileSearchKind, FileSearchQuery, FileSearchReport } from "../../app/device";
import { formatBytes } from "../../app/format";
import { AtlasIcon, Button } from "../../components/atlas";

const kinds: Record<FileSearchKind, [string, string]> = {
  images: ["Hình ảnh", "Images"],
  videos: ["Video", "Videos"],
  audio: ["Âm thanh", "Audio"],
  documents: ["Tài liệu", "Documents"],
  archives: ["Tệp nén", "Archives"],
  installers: ["Bộ cài", "Installers"],
  apk: ["Gói Android", "Android packages"],
};

export function StorageSearchCriteria({ query, language }: { query: FileSearchQuery; language: "vi" | "en" }) {
  const vi = language === "vi";
  const number = new Intl.NumberFormat(language);
  const date = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" });
  const sort = query.sort === "recent" ? (vi ? "Sửa gần đây trước" : "Recently modified first")
    : query.sort === "name" ? (vi ? "Đường dẫn A–Z" : "Path A–Z") : (vi ? "Lớn nhất trước" : "Largest first");
  return <ul>
    {query.nameContains && <li>{vi ? "Tên chứa" : "Name contains"} <bdi>{query.nameContains}</bdi></li>}
    {query.extension && <li>{vi ? "Phần mở rộng" : "Extension"} <bdi>.{query.extension}</bdi></li>}
    {query.kind && <li>{kinds[query.kind][vi ? 0 : 1]}</li>}
    {query.minBytes != null && <li>{vi ? "Tối thiểu" : "At least"} {number.format(query.minBytes)} byte</li>}
    {query.maxBytes != null && <li>{vi ? "Tối đa" : "At most"} {number.format(query.maxBytes)} byte</li>}
    {query.modifiedAfterMs != null && query.modifiedAfterMs <= 8.64e15 && <li>{vi ? "Sửa từ" : "Modified from"} {date.format(query.modifiedAfterMs)}</li>}
    {query.modifiedBeforeMs != null && query.modifiedBeforeMs <= 8.64e15 && <li>{vi ? "Sửa đến" : "Modified through"} {date.format(query.modifiedBeforeMs)}</li>}
    <li>{sort}</li>
  </ul>;
}

function dayBoundary(value: string, end = false) {
  if (!value) return undefined;
  const date = new Date(value + "T00:00:00");
  if (end) {
    date.setDate(date.getDate() + 1);
    return date.getTime() - 1;
  }
  return date.getTime();
}

export function StorageSearch({ language, disabled, onSearch }: {
  language: "vi" | "en"; disabled: boolean; onSearch: (query: FileSearchQuery) => void;
}) {
  const vi = language === "vi";
  const errorId = useId();
  const [invalid, setInvalid] = useState(false);
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled) return;
    const form = new FormData(event.currentTarget);
    const text = (name: string) => String(form.get(name) ?? "").trim();
    const size = (name: string) => text(name) ? Math.round(Number(text(name)) * 1_000_000) : undefined;
    const minBytes = size("min");
    const maxBytes = size("max");
    const modifiedAfterMs = dayBoundary(text("after"));
    const modifiedBeforeMs = dayBoundary(text("before"), true);
    const outOfRange = [minBytes, maxBytes, modifiedAfterMs, modifiedBeforeMs].some(value =>
      value !== undefined && (!Number.isSafeInteger(value) || value < 0));
    if (outOfRange || (minBytes !== undefined && maxBytes !== undefined && minBytes > maxBytes)
        || (modifiedAfterMs !== undefined && modifiedBeforeMs !== undefined && modifiedAfterMs > modifiedBeforeMs)) {
      setInvalid(true);
      return;
    }
    setInvalid(false);
    onSearch({
      nameContains: text("name") || undefined,
      extension: text("extension") || undefined,
      kind: (text("kind") || undefined) as FileSearchKind | undefined,
      minBytes, maxBytes, modifiedAfterMs, modifiedBeforeMs,
      sort: text("sort") as FileSearchQuery["sort"],
    });
  }
  return <details className="storage-search">
    <summary><AtlasIcon name="filter" /> {vi ? "Tìm trong toàn bộ thư mục đã chọn" : "Search the entire selected folder"}</summary>
    <form onSubmit={submit} onChange={() => setInvalid(false)} aria-describedby={invalid ? errorId : undefined}>
      <fieldset className="storage-search-fields" disabled={disabled}>
        <label>{vi ? "Tên chứa" : "Name contains"}<input name="name" type="search" maxLength={85} /></label>
        <label>{vi ? "Phần mở rộng" : "Extension"}<input name="extension" placeholder=".zip" maxLength={25} pattern="\.?[a-zA-Z0-9_\-]{1,24}" /></label>
        <label>{vi ? "Loại tệp" : "File type"}<select name="kind"><option value="">{vi ? "Mọi loại" : "All types"}</option>
          {Object.entries(kinds).map(([kind, labels]) => <option key={kind} value={kind}>{labels[vi ? 0 : 1]}</option>)}
        </select></label>
        <label>{vi ? "Sắp xếp" : "Sort"}<select name="sort" defaultValue="largest">
          <option value="largest">{vi ? "Lớn nhất trước" : "Largest first"}</option>
          <option value="recent">{vi ? "Sửa gần đây trước" : "Recently modified first"}</option>
          <option value="name">{vi ? "Đường dẫn A–Z" : "Path A–Z"}</option>
        </select></label>
        <label>{vi ? "Tối thiểu (MB)" : "Minimum (MB)"}<input name="min" type="number" min="0" step="any" /></label>
        <label>{vi ? "Tối đa (MB)" : "Maximum (MB)"}<input name="max" type="number" min="0" step="any" /></label>
        <label>{vi ? "Sửa từ ngày" : "Modified from"}<input name="after" type="date" /></label>
        <label>{vi ? "Sửa đến ngày" : "Modified through"}<input name="before" type="date" /></label>
        {invalid && <p id={errorId} role="alert">{vi ? "Kiểm tra lại khoảng dung lượng hoặc ngày sửa." : "Check the file size or date range."}</p>}
        <Button type="submit" tone="primary">{vi ? "Tìm tệp" : "Find files"}</Button>
      </fieldset>
    </form>
  </details>;
}

export function StorageSearchResults({ report, language }: { report: FileSearchReport; language: "vi" | "en" }) {
  const [page, setPage] = useState(0);
  const vi = language === "vi";
  const count = new Intl.NumberFormat(language);
  const date = new Intl.DateTimeFormat(language, { dateStyle: "medium" });
  const perPage = 10;
  const pages = Math.max(1, Math.ceil(report.entries.length / perPage));
  const visible = report.entries.slice(page * perPage, (page + 1) * perPage);
  return <section className="storage-search-results">
    <h3>{vi ? "Kết quả tìm tệp" : "File search results"}</h3>
    <p role="status">{vi ? "Đã thấy " : "Matches observed "}<strong>{count.format(report.matched)}</strong>
      {vi ? " tệp khớp" : ""}{report.entries.length < report.matched && <> · {vi ? "Giữ " : "Retained "}{count.format(report.entries.length)}</>}</p>
    {report.unknownMetadata > 0 && <p className="notice">{vi ? "Thiếu thông tin để so điều kiện ở " : "Missing metadata for "}{count.format(report.unknownMetadata)} {vi ? "tệp." : "files."}</p>}
    {visible.length ? <ul>{visible.map((entry, index) => <li key={index}>
      <bdi>{entry.relativePath}</bdi>
      <span>{entry.sizeBytes === null ? (vi ? "Không rõ kích thước" : "Unknown size") : formatBytes(entry.sizeBytes, language)}</span>
      {entry.modifiedAtMs != null && entry.modifiedAtMs <= 8.64e15 && <time>{date.format(entry.modifiedAtMs)}</time>}
    </li>)}</ul> : <p>{vi ? "Chưa thấy tệp khớp trong các mục đã đọc." : "No matches in the entries read."}</p>}
    {pages > 1 && <div className="pagination">
      <Button disabled={page === 0} onClick={() => setPage(page - 1)}>{vi ? "Trước" : "Previous"}</Button>
      <span aria-live="polite">{page + 1} / {pages}</span>
      <Button disabled={page + 1 >= pages} onClick={() => setPage(page + 1)}>{vi ? "Sau" : "Next"}</Button>
    </div>}
  </section>;
}
