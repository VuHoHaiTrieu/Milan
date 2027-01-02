import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { withTimeout } from "../../app/asyncRequest";
import {
  cancelAssistantRequest, reconcileWorkbooks, saveRfcComparison,
  type SavedResearchReport, type WorkbookReconciliation,
} from "../../app/device";
import { Button } from "../../components/atlas";

const limitBytes = 512 * 1024;

function errorMessage(reason: string, vi: boolean) {
  switch (reason) {
    case "workbook_stopped": case "search_stopped":
      return vi ? "Đã dừng yêu cầu." : "Request stopped.";
    case "workbook_timeout": return vi ? "Đối soát đã hết thời gian." : "The reconciliation timed out.";
    case "workbook_sheet": return vi ? "Mỗi tệp cần đúng một trang tính hiển thị." : "Each file needs exactly one visible worksheet.";
    case "workbook_header": return vi ? "Hàng đầu của mỗi tệp cần hai tên cột đã chọn, mỗi tên chỉ xuất hiện một lần." : "Each first row must contain both selected headers exactly once.";
    case "workbook_key": return vi ? "Có hàng thiếu khóa hoặc khóa không hợp lệ. Dùng văn bản hoặc số nguyên an toàn." : "A row has a missing or invalid key. Use text or a safe whole number.";
    case "workbook_formula": return vi ? "Có công thức trong tiêu đề hoặc cột đã chọn. Hãy dùng bản sao chỉ chứa giá trị." : "A header or selected column contains a formula. Use a values-only copy.";
    case "workbook_cell_value": return vi ? "Cột đã chọn chứa ô lỗi, ngày giờ, hoặc chuỗi vượt giới hạn." : "A selected column contains an error, date/time or oversized text.";
    case "workbook_duplicate_key": return vi ? "Có khóa lặp trong một tệp. Hãy xử lý khóa trùng trước khi đối soát." : "A file contains duplicate keys. Resolve them before reconciling.";
    case "workbook_limits": return vi ? "Trang tính vượt giới hạn 1.024 dòng dữ liệu, 64 cột hoặc giới hạn giải nén." : "The worksheet exceeds 1,024 data rows, 64 columns or the expanded size limit.";
    case "workbook_empty": return vi ? "Các tệp không có dòng dữ liệu để đối soát." : "The workbooks contain no data rows to reconcile.";
    case "workbook_invalid_source": return vi ? "Chọn các XLSX hợp lệ có tên riêng, mỗi tệp tối đa 512 KiB." : "Choose valid XLSX files with distinct names, each up to 512 KiB.";
    case "workbook_unsupported": return vi ? "Đối soát XLSX hiện hỗ trợ Windows." : "XLSX reconciliation currently requires Windows.";
    case "report_already_exists": return vi ? "Tệp đã tồn tại. Đối soát lại rồi chọn tên mới." : "That file exists. Reconcile again and choose a new name.";
    case "report_expired": return vi ? "Bản xem trước đã hết hạn. Hãy đối soát lại." : "The preview expired. Reconcile again.";
    case "assistant_busy": return vi ? "Milan đang xử lý yêu cầu khác." : "Milan is working on another request.";
    default: return vi ? "Milan chưa xác minh được kết quả. Hãy thử lại." : "Milan could not verify the result. Try again.";
  }
}

export default function ReconcileWorkbooks({ language, disabled }: {language: "vi" | "en"; disabled: boolean}) {
  const vi = language === "vi";
  const id = useId();
  const [files, setFiles] = useState<File[]>([]);
  const [key, setKey] = useState("");
  const [field, setField] = useState("");
  const [result, setResult] = useState<WorkbookReconciliation | null>(null);
  const [saved, setSaved] = useState<SavedResearchReport | null>(null);
  const [state, setState] = useState<"reading" | "saving" | null>(null);
  const [stopping, setStopping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const active = useRef<{ id: string; cancelled: boolean } | null>(null);
  const busy = state !== null;
  const validFiles = files.length >= 2 && files.length <= 3 && files.every(file => /\.xlsx$/i.test(file.name) && file.size > 0 && file.size <= limitBytes);
  const canSubmit = validFiles && key.trim() && field.trim() && key.trim().toLowerCase() !== field.trim().toLowerCase();
  const labels = vi ? { match: "Khớp", different: "Khác giá trị", missingRow: "Thiếu khóa", missingValue: "Thiếu giá trị" }
    : { match: "Match", different: "Different values", missingRow: "Missing row", missingValue: "Missing value" };

  useEffect(() => () => {
    if (!active.current) return;
    active.current.cancelled = true;
    void cancelAssistantRequest(active.current.id).catch(() => false);
  }, []);

  function clearPreview() {
    setError(null);
    setResult(null);
    setSaved(null);
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled || active.current || !canSubmit) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    clearPreview();
    setState("reading");
    try {
      const sources = await Promise.all(files.map(async file => ({name: file.name, bytes: Array.from(new Uint8Array(await file.arrayBuffer()))})));
      if (request.cancelled) return;
      const preview = await withTimeout(reconcileWorkbooks(sources, key.trim(), field.trim(), language, request.id), 30_000, "workbook_timeout");
      if (!request.cancelled) setResult(preview);
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (code === "workbook_timeout") void cancelAssistantRequest(request.id).catch(() => false);
      if (!request.cancelled) setError(code);
    } finally {
      active.current = null;
      setState(null);
      setStopping(false);
    }
  }

  async function save() {
    if (disabled || active.current || !result?.reportId) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    setState("saving");
    setError(null);
    try {
      const receipt = await saveRfcComparison(result.reportId, language, request.id, "xlsx");
      if (receipt) {
        setSaved(receipt);
        setResult(current => current && { ...current, reportId: "" });
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (!request.cancelled) setError(code);
      if (code !== "assistant_busy") setResult(current => current && { ...current, reportId: "" });
    } finally {
      active.current = null;
      setState(null);
      setStopping(false);
    }
  }

  function stop() {
    const request = active.current;
    if (!request || request.cancelled) return;
    request.cancelled = true;
    setStopping(true);
    void cancelAssistantRequest(request.id).then(accepted => {
      if (accepted && active.current === request && state === "reading") setError("workbook_stopped");
    }).catch(() => false);
  }

  return <details className="assistant-disclosure assistant-public-search assistant-reconcile-workbooks atlas-card">
    <summary>{vi ? "Đối soát bảng Excel" : "Reconcile Excel workbooks"}</summary>
    <form onSubmit={submit} aria-busy={busy}>
      <label htmlFor={`${id}-files`}>{vi ? "Chọn 2 hoặc 3 tệp XLSX" : "Choose 2 or 3 XLSX files"}</label>
      <input id={`${id}-files`} type="file" accept=".xlsx" multiple disabled={disabled || busy} aria-describedby={`${id}-scope`}
        onChange={event => { setFiles(Array.from(event.target.files ?? [])); clearPreview(); }} />
      <p className="muted" id={`${id}-scope`}>{vi
        ? "Mỗi tệp tối đa 512 KiB, một trang tính, tên cột ở hàng đầu. Hai cột phải có tên giống nhau trong mọi tệp."
        : "Up to 512 KiB per file, with one worksheet and headers in the first row. Use the same two headers in every file."}</p>
      {files.length > 0 && <ul>{files.map((file, index) => <li key={index} dir="auto">{file.name}</li>)}</ul>}
      <label htmlFor={`${id}-key`}>{vi ? "Cột khóa" : "Key column"}</label>
      <input id={`${id}-key`} value={key} maxLength={128} required disabled={disabled || busy}
        onChange={event => { setKey(event.target.value); clearPreview(); }} />
      <label htmlFor={`${id}-field`}>{vi ? "Cột cần so sánh" : "Column to compare"}</label>
      <input id={`${id}-field`} value={field} maxLength={128} required disabled={disabled || busy}
        onChange={event => { setField(event.target.value); clearPreview(); }} />
      <Button type="submit" disabled={disabled || busy || !canSubmit}>{vi ? "Đối soát" : "Reconcile"}</Button>{" "}
      {busy && <Button type="button" onClick={stop} disabled={stopping}>{vi ? "Dừng" : "Stop"}</Button>}
    </form>
    {state === "reading" && <p role="status">{vi ? "Đang đối soát bảng…" : "Reconciling workbooks…"}</p>}
    {error && <p role="status">{errorMessage(error, vi)}</p>}
    {result && <section aria-live="polite">
      <p>{result.keys} {vi ? "khóa" : "keys"} · {labels.match} {result.matched} · {labels.different} {result.different} · {labels.missingRow} {result.missingRows} · {labels.missingValue} {result.missingValues}</p>
      {result.sample.length > 0 && <><p className="muted">{vi ? "Tối đa 16 khóa cần kiểm tra. Tệp xuất chứa toàn bộ kết quả." : "Up to 16 flagged keys. The exported workbook contains all results."}</p>
        <ul>{result.sample.map(row => <li key={row.key}><strong dir="auto">{row.key}</strong> · {labels[row.outcome]}
          <ul>{row.values.map((value, index) => <li key={index}><span dir="auto">{result.sources[index]}</span> · <span dir="auto">{value ?? (vi ? "Trống" : "Blank")}</span></li>)}</ul>
        </li>)}</ul></>}
      {result.reportId && <Button type="button" onClick={() => void save()} disabled={disabled || busy}>{vi ? "Lưu tệp XLSX mới" : "Save new XLSX"}</Button>}
      {saved && <p role="status">{vi ? "Đã xác minh tệp" : "Verified file"} · <span dir="auto">{saved.name}</span></p>}
    </section>}
  </details>;
}
