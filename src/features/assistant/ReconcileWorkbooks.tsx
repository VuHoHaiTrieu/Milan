import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { withTimeout } from "../../app/asyncRequest";
import {
  cancelAssistantRequest, composeLocalTask, reconcileWorkbooks, saveRfcComparison,
  type LocalTaskPreview, type SavedResearchReport, type WorkbookReconciliation,
} from "../../app/device";
import { Button } from "../../components/atlas";

const limitBytes = 512 * 1024;
const documentLimit = 96 * 1024;

function errorMessage(reason: string, vi: boolean) {
  switch (reason) {
    case "workbook_stopped": case "search_stopped":
      return vi ? "Đã dừng yêu cầu." : "Request stopped.";
    case "agent_no_document_evidence":
      return vi ? "Chưa có đoạn phù hợp để tạo báo cáo Word. Hãy thử từ khóa khác." : "No matching passages for the Word report. Try a different query.";
    case "agent_document_source_failed": case "knowledge_invalid_document":
      return vi ? "Có tài liệu chưa đọc được. Hãy kiểm tra định dạng và nội dung UTF-8." : "A document could not be read. Check its format and UTF-8 text.";
    case "knowledge_invalid_question":
      return vi ? "Hãy nhập nội dung cần tìm rõ hơn." : "Enter a more specific search query.";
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
  const [documents, setDocuments] = useState<File[]>([]);
  const [query, setQuery] = useState("");
  const [combined, setCombined] = useState<LocalTaskPreview | null>(null);
  const [result, setResult] = useState<WorkbookReconciliation | null>(null);
  const [saved, setSaved] = useState<SavedResearchReport | null>(null);
  const [state, setState] = useState<"reading" | "saving" | null>(null);
  const [stopping, setStopping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const active = useRef<{ id: string; cancelled: boolean } | null>(null);
  const busy = state !== null;
  const validFiles = files.length >= 2 && files.length <= 3 && files.every(file => /\.xlsx$/i.test(file.name) && file.size > 0 && file.size <= limitBytes);
  const canSubmit = validFiles && key.trim() && field.trim() && key.trim().toLowerCase() !== field.trim().toLowerCase();
  const wantsWord = documents.length > 0;
  const validDocuments = documents.length <= 3 && documents.every(file => /\.(txt|md|csv)$/i.test(file.name) && file.size > 0 && file.size <= documentLimit);
  const reportId = combined?.reportId ?? result?.reportId;
  const format = combined ? "docx" : "xlsx";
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
    setCombined(null);
    setSaved(null);
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled || active.current || !canSubmit || (wantsWord && (!validDocuments || !query.trim()))) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    clearPreview();
    setState("reading");
    try {
      const [sources, texts] = await Promise.all([
        Promise.all(files.map(async file => ({ name: file.name, bytes: Array.from(new Uint8Array(await file.arrayBuffer())) }))),
        Promise.all(documents.map(async file => {
          const bytes = await file.arrayBuffer();
          try {
            return { name: file.name, text: new TextDecoder("utf-8", { fatal: true }).decode(bytes) };
          } catch {
            throw new Error("knowledge_invalid_document");
          }
        })),
      ]);
      if (request.cancelled) return;
      if (wantsWord) {
        const preview = await withTimeout(composeLocalTask(
          texts, sources, query.trim(), { key: key.trim(), field: field.trim() }, language, request.id,
        ), 30_000, "workbook_timeout");
        if (!request.cancelled) {
          setCombined(preview);
          setResult(preview.observations.reconciliation ?? null);
          const failure = preview.receipts.find(receipt => !receipt.verified);
          if (failure?.error) setError(failure.error);
        }
        return;
      }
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
    if (disabled || active.current || !reportId) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    setState("saving");
    setError(null);
    try {
      const receipt = await saveRfcComparison(reportId, language, request.id, format);
      if (receipt) {
        setSaved(receipt);
        setResult(current => current && { ...current, reportId: "" });
        setCombined(current => current && { ...current, reportId: null });
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (!request.cancelled) setError(code);
      if (code !== "assistant_busy") {
        setResult(current => current && { ...current, reportId: "" });
        setCombined(current => current && { ...current, reportId: null });
      }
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
      <label htmlFor={`${id}-documents`}>{vi ? "Tài liệu cho báo cáo Word (tùy chọn)" : "Documents for a Word report (optional)"}</label>
      <input id={`${id}-documents`} type="file" accept=".txt,.md,.csv" multiple disabled={disabled || busy}
        aria-describedby={`${id}-document-limits`} onChange={event => { setDocuments(Array.from(event.target.files ?? [])); clearPreview(); }} />
      <p className="muted" id={`${id}-document-limits`}>{vi
        ? "Tối đa 3 tệp TXT, MD hoặc CSV mã UTF-8, mỗi tệp tối đa 96 KiB. Báo cáo Word gồm đoạn trích và kết quả đối soát."
        : "Up to 3 UTF-8 TXT, MD or CSV files, 96 KiB each. The Word report combines excerpts with the reconciliation."}</p>
      {wantsWord && <><label htmlFor={`${id}-query`}>{vi ? "Nội dung cần tìm trong tài liệu" : "What to find in the documents"}</label>
        <input id={`${id}-query`} value={query} maxLength={512} required disabled={disabled || busy}
          onChange={event => { setQuery(event.target.value); clearPreview(); }} />
        {!validDocuments && <p role="status">{vi ? "Hãy chọn tài liệu trong giới hạn trên." : "Choose documents within the limits above."}</p>}</>}
      <Button type="submit" disabled={disabled || busy || !canSubmit || (wantsWord && (!validDocuments || !query.trim()))}>
        {wantsWord ? (vi ? "Chuẩn bị báo cáo Word" : "Prepare Word report") : (vi ? "Đối soát" : "Reconcile")}
      </Button>{" "}
      {busy && <Button type="button" onClick={stop} disabled={stopping}>{vi ? "Dừng" : "Stop"}</Button>}
    </form>
    {state === "reading" && <p role="status">{vi ? "Đang đối soát bảng…" : "Reconciling workbooks…"}</p>}
    {error && <p role="status">{errorMessage(error, vi)}</p>}
    {result && <section aria-live="polite">
      <p>{result.keys} {vi ? "khóa" : "keys"} · {labels.match} {result.matched} · {labels.different} {result.different} · {labels.missingRow} {result.missingRows} · {labels.missingValue} {result.missingValues}</p>
      {result.sample.length > 0 && <><p className="muted">{vi ? "Tối đa 16 khóa cần kiểm tra." : "Up to 16 flagged keys."}</p>
        <ul>{result.sample.map(row => <li key={row.key}><strong dir="auto">{row.key}</strong> · {labels[row.outcome]}
          <ul>{row.values.map((value, index) => <li key={index}><span dir="auto">{result.sources[index]}</span> · <span dir="auto">{value ?? (vi ? "Trống" : "Blank")}</span></li>)}</ul>
        </li>)}</ul></>}
    </section>}
    {combined?.observations.findings && <section aria-live="polite">
      <p>{vi ? "Đoạn trích từ tài liệu đã chọn" : "Excerpts from selected documents"}</p>
      <ul>{combined.observations.findings.map((source, index) => <li key={index}>
        <strong dir="auto">{source.name}</strong>
        {source.error
          ? <p>{vi ? "Chưa đọc được tài liệu." : "Document could not be read."}</p>
          : <ul>{source.passages.map((passage, index) => <li key={index}>
            <span>{vi ? "Dòng" : "Lines"} {passage.firstLine}–{passage.lastLine}</span> · <span dir="auto">{passage.text}</span>
          </li>)}</ul>}
      </li>)}</ul>
    </section>}
    {reportId && <Button type="button" onClick={() => void save()} disabled={disabled || busy}>
      {vi ? `Lưu tệp ${format.toUpperCase()} mới` : `Save new ${format.toUpperCase()}`}
    </Button>}
    {saved && <p role="status">{vi ? "Đã xác minh tệp" : "Verified file"} · <span dir="auto">{saved.name}</span></p>}
  </details>;
}
