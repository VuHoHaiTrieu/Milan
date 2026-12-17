import { useId, useRef, useState, type FormEvent } from "react";
import {
  cancelAssistantRequest, compareRfcDocuments, inspectLocalDocuments, saveRfcComparison,
  type LocalReading, type RfcComparison, type SavedResearchReport, type SourcePassage,
} from "../../app/device";
import { withTimeout } from "../../app/asyncRequest";
import { Button } from "../../components/atlas";
import { readResearchArchive, researchArchiveLimit, rfcDocumentUrl, writeResearchArchive, type ArchivedResearch } from "./researchArchive";

const maxDocumentBytes = 96 * 1024;

function Passages({ items, source, vi }: { items: SourcePassage[]; source: number; vi: boolean }) {
  if (!items.length) return <p className="muted">{vi ? "Không tìm thấy đoạn khớp." : "No matching passage."}</p>;
  return <ul className="assistant-source-passages">{items.map((item, index) =>
    <li key={index}>
      <small className="muted">[{source}] {vi ? "Dòng" : "Lines"} {item.firstLine}–{item.lastLine}</small>
      <blockquote dir="auto">{item.text}</blockquote>
    </li>
  )}</ul>;
}

function message(reason: string, vi: boolean) {
  switch (reason) {
    case "search_stopped":
    case "knowledge_stopped": return vi ? "Đã dừng đọc tài liệu." : "Document reading stopped.";
    case "search_unsupported": return vi ? "Đối chiếu và lưu RFC hiện hỗ trợ Windows." : "RFC comparison and saving are currently available on Windows.";
    case "knowledge_invalid_question": return vi ? "Nhập câu hỏi có từ khóa cụ thể." : "Enter a question with specific terms.";
    case "knowledge_invalid_document": return vi ? "Chọn tối đa ba tệp TXT hoặc Markdown UTF-8, mỗi tệp tối đa 96 KiB." : "Choose up to three UTF-8 TXT or Markdown files, each up to 96 KiB.";
    case "report_expired": return vi ? "Báo cáo đã hết hạn hoặc đã dùng để lưu. Hãy đối chiếu lại." : "The report expired or was already used to save. Compare the documents again.";
    case "report_already_exists": return vi ? "Tên tệp đã tồn tại. Hãy đối chiếu lại và chọn tên mới." : "That file already exists. Compare again and choose a new name.";
    case "report_invalid_path": return vi ? "Chọn tên .md trong thư mục cục bộ có thể truy cập." : "Choose a .md name in an accessible local folder.";
    case "report_incomplete_file": return vi ? "Chưa xác minh được báo cáo. Tệp đích có thể chưa hoàn chỉnh." : "The report could not be verified. The destination file may be incomplete.";
    case "report_write_failed": return vi ? "Không thể tạo tệp tại vị trí đã chọn." : "Could not create a file at that location.";
    case "assistant_busy": return vi ? "Milan đang xử lý yêu cầu khác." : "Milan is working on another request.";
    default: return vi ? "Chưa đọc được tài liệu. Hãy kiểm tra nguồn và thử lại." : "Could not read the documents. Check the sources and retry.";
  }
}

export default function DocumentResearch({ language, disabled }: { language: "vi" | "en"; disabled: boolean }) {
  const vi = language === "vi";
  const id = useId();
  const [mode, setMode] = useState<"local" | "rfc">("local");
  const [question, setQuestion] = useState("");
  const [urls, setUrls] = useState<[string, string]>(["", ""]);
  const [files, setFiles] = useState<File[]>([]);
  const [comparison, setComparison] = useState<(RfcComparison & { question: string; archived?: boolean }) | null>(null);
  const [reading, setReading] = useState<LocalReading[] | null>(null);
  const [saved, setSaved] = useState<SavedResearchReport | null>(null);
  const [status, setStatus] = useState<"reading" | "saving" | null>(null);
  const [stopping, setStopping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [archive, setArchive] = useState<ArchivedResearch[]>([]);
  const [archiveStatus, setArchiveStatus] = useState<"saved" | "deleted" | "error" | "full" | null>(null);
  const active = useRef<{ id: string; cancelled: boolean } | null>(null);
  const filePicker = useRef<HTMLInputElement>(null);
  const invalidFiles = files.length > 3 || files.some(file => !/\.(txt|md)$/i.test(file.name) || file.size === 0 || file.size > maxDocumentBytes);
  const invalidQuestion = !question.trim() || new TextEncoder().encode(question.trim()).length > 512;
  const validUrls = urls.every(url => rfcDocumentUrl.test(url.trim())) && urls[0].trim() !== urls[1].trim();
  const busy = status !== null;

  function clearResults() {
    setComparison(null);
    setReading(null);
    setSaved(null);
    setError(null);
    setArchiveStatus(null);
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled || active.current || invalidQuestion || (mode === "local" ? invalidFiles || !files.length : !validUrls)) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    clearResults();
    setStatus("reading");
    try {
      if (mode === "rfc") {
        const result = await withTimeout(compareRfcDocuments([urls[0].trim(), urls[1].trim()], question.trim(), request.id), 25_000, "document_timeout");
        if (!request.cancelled) setComparison({ ...result, question: question.trim() });
      } else {
        let docs: { name: string; text: string }[];
        try {
          const decoder = new TextDecoder("utf-8", { fatal: true });
          docs = await Promise.all(files.map(async file => ({ name: file.name, text: decoder.decode(await file.arrayBuffer()) })));
        } catch {
          throw new Error("knowledge_invalid_document");
        }
        if (request.cancelled) return;
        const result = await withTimeout(inspectLocalDocuments(docs, question.trim(), request.id), 8_000, "document_timeout");
        if (!request.cancelled) setReading(result);
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (code === "document_timeout") void cancelAssistantRequest(request.id).catch(() => false);
      if (!request.cancelled) setError(code);
    } finally {
      active.current = null;
      setStatus(null);
      setStopping(false);
    }
  }

  async function stop() {
    const request = active.current;
    if (!request || stopping || status !== "reading") return;
    request.cancelled = true;
    setStopping(true);
    setError("knowledge_stopped");
    await withTimeout(cancelAssistantRequest(request.id), 3000).catch(() => false);
  }

  async function save() {
    const reportId = comparison?.reportId;
    if (!reportId || disabled || active.current) return;
    active.current = { id: crypto.randomUUID(), cancelled: false };
    setStatus("saving");
    setError(null);
    try {
      const receipt = await saveRfcComparison(reportId, language, active.current.id);
      if (receipt) {
        setSaved(receipt);
        setComparison(current => current && { ...current, reportId: null });
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      setError(code);
      if (code !== "assistant_busy") setComparison(current => current && { ...current, reportId: null });
    } finally {
      active.current = null;
      setStatus(null);
    }
  }

  function pin() {
    if (!comparison || comparison.archived || !comparison.sources.some(source => source.passages.length)) return;
    try {
      const current = readResearchArchive(window.localStorage);
      if (current.length >= researchArchiveLimit) {
        setArchiveStatus("full");
        return;
      }
      const next = [{ id: crypto.randomUUID(), savedAt: Date.now(), question: comparison.question, comparison }, ...current];
      writeResearchArchive(window.localStorage, next);
      setArchive(readResearchArchive(window.localStorage));
      setComparison({ ...comparison, archived: true });
      setArchiveStatus("saved");
    } catch {
      setArchiveStatus("error");
    }
  }

  function remove(id: string) {
    try {
      const next = readResearchArchive(window.localStorage).filter(item => item.id !== id);
      writeResearchArchive(window.localStorage, next);
      setArchive(next);
      setArchiveStatus("deleted");
    } catch {
      setArchiveStatus("error");
    }
  }

  function reopen(item: ArchivedResearch) {
    clearResults();
    setMode("rfc");
    setUrls([item.comparison.sources[0].url, item.comparison.sources[1].url]);
    setQuestion(item.question);
    setComparison({ ...item.comparison, reportId: null, question: item.question, archived: true });
  }

  return <details className="assistant-disclosure assistant-public-search assistant-documents atlas-card" onToggle={event => {
    if (!event.currentTarget.open) return;
    try {
      setArchive(readResearchArchive(window.localStorage));
    } catch {
      setArchiveStatus("error");
    }
  }}>
    <summary>{vi ? "Đọc và đối chiếu tài liệu" : "Read and compare documents"}</summary>
    <form onSubmit={submit} aria-busy={busy}>
      <label htmlFor={id + "-mode"}>{vi ? "Nguồn tài liệu" : "Document source"}</label>
      <select id={id + "-mode"} value={mode} disabled={busy} onChange={event => {
        setMode(event.target.value === "rfc" ? "rfc" : "local");
        setFiles([]);
        clearResults();
      }}>
        <option value="local">{vi ? "Tệp trên thiết bị" : "Files on this device"}</option>
        <option value="rfc">{vi ? "Hai tài liệu RFC công khai · Windows" : "Two public RFC documents · Windows"}</option>
      </select>
      {mode === "local" ? <>
        <Button disabled={disabled || busy} aria-describedby={id + "-scope"} onClick={() => filePicker.current?.click()}>
          {vi ? "Chọn tệp TXT hoặc Markdown…" : "Choose TXT or Markdown files…"}
        </Button>
        <input ref={filePicker} type="file" accept=".txt,.md" multiple hidden disabled={disabled || busy} onChange={event => {
          setFiles(Array.from(event.target.files ?? []));
          clearResults();
        }} />
        {files.length > 0 && <p role="status" className="assistant-file-selection" dir="auto">
          {files.slice(0, 3).map(file => file.name).join(" · ")}
        </p>}
        <p id={id + "-scope"} className="muted">{vi ? "Tối đa 3 tệp UTF-8, 96 KiB mỗi tệp. Milan chỉ đọc tệp đã chọn và giữ kết quả trong phiên này." : "Up to 3 UTF-8 files, 96 KiB each. Milan reads only the selected files and keeps results in this session."}</p>
      </> : <>
        {urls.map((url, index) => <div key={index}>
          <label htmlFor={id + "-rfc-" + index}>{vi ? "Địa chỉ RFC" : "RFC address"} {index + 1}</label>
          <input id={id + "-rfc-" + index} type="url" maxLength={64} value={url} disabled={busy}
            aria-invalid={!!url.trim() && (!rfcDocumentUrl.test(url.trim()) || urls[0].trim() === urls[1].trim())}
            placeholder={`https://www.rfc-editor.org/rfc/rfc${9110 + index}.txt`}
            onChange={event => setUrls(current => index === 0 ? [event.target.value, current[1]] : [current[0], event.target.value])} />
        </div>)}
        <p className="muted">{vi ? "Milan chỉ gửi hai địa chỉ RFC. Câu hỏi được xử lý trên thiết bị." : "Milan requests the two RFC addresses. Your question stays on this device."}</p>
      </>}
      <label htmlFor={id + "-question"}>{vi ? "Nội dung cần tìm trong tài liệu" : "What to find in the documents"}</label>
      <input id={id + "-question"} value={question} maxLength={512} disabled={busy} onChange={event => setQuestion(event.target.value)} />
      {invalidFiles && <p role="status">{message("knowledge_invalid_document", vi)}</p>}
      <Button type="submit" disabled={disabled || busy || invalidQuestion || (mode === "local" ? invalidFiles || !files.length : !validUrls)}>
        {mode === "rfc" ? (vi ? "Đọc và đối chiếu" : "Read and compare") : (vi ? "Tìm đoạn liên quan" : "Find relevant passages")}
      </Button>{" "}
      {status === "reading" && <Button disabled={stopping} onClick={() => void stop()}>{vi ? "Dừng đọc" : "Stop reading"}</Button>}
    </form>
    {status === "reading" && !stopping && <p role="status">{vi ? "Đang đọc tài liệu…" : "Reading documents…"}</p>}
    {error && <p role="status">{message(error, vi)}</p>}
    {reading && <ol aria-live="polite">{reading.map((doc, index) => <li key={index}>
      <strong dir="auto">{doc.name}</strong>
      <Passages items={doc.passages} source={index + 1} vi={vi} />
    </li>)}</ol>}
    {comparison && <section aria-live="polite">
      {!!comparison.sharedTerms.length && <p>{vi ? "Từ khóa khớp trong cả hai nguồn" : "Matching terms in both sources"} · {comparison.sharedTerms.join(", ")}</p>}
      {!!comparison.sources.filter(source => source.error).length && <p>{vi ? "Một số nguồn chưa đọc được." : "Some sources could not be read."}</p>}
      <ol>{comparison.sources.map((source, index) => <li key={source.url}>
        {source.title && <strong dir="auto">{source.title}</strong>}
        <p dir="ltr"><small>{source.url}</small></p>
        {source.published && <p className="muted">{vi ? "Công bố" : "Published"} · {source.published}</p>}
        {source.retrievedAtMs !== null && <p className="muted">{vi ? "Truy xuất lúc" : "Retrieved at"} {new Date(source.retrievedAtMs).toLocaleString(language)}</p>}
        {source.error ? <p className="muted">{vi ? "Không đọc được nguồn này." : "This source could not be read."}</p> : <Passages items={source.passages} source={index + 1} vi={vi} />}
      </li>)}</ol>
      {comparison.reportId && <Button disabled={disabled || busy} onClick={() => void save()}>
        {status === "saving" ? (vi ? "Đang lưu…" : "Saving…") : (vi ? "Lưu báo cáo Markdown…" : "Save Markdown report…")}
      </Button>}
      {!comparison.archived && comparison.sources.some(source => source.passages.length > 0) && <Button
        disabled={disabled || busy} onClick={pin}>{vi ? "Ghim đối chiếu trên thiết bị" : "Keep comparison on device"}</Button>}
      {saved && <p role="status">{vi ? "Đã lưu và đọc lại" : "Saved and read back"} · {saved.name} · {saved.bytes.toLocaleString(language)} byte</p>}
    </section>}
    {archiveStatus && <p role="status">{{
      saved: vi ? "Đã ghim đối chiếu trong tối đa 30 ngày." : "Comparison saved for up to 30 days.",
      deleted: vi ? "Đã xóa bản đối chiếu đã ghim." : "Saved comparison deleted.",
      error: vi ? "Không thể truy cập bản đối chiếu đã ghim." : "Could not access saved comparisons.",
      full: vi ? "Đã đủ 5 bản đối chiếu. Xóa một bản để lưu tiếp." : "All five comparison slots are in use. Delete one to save another.",
    }[archiveStatus]}</p>}
    {archive.length > 0 && <details className="assistant-research-archive">
      <summary>{vi ? "Đối chiếu đã ghim" : "Saved comparisons"}</summary>
      <ol>{archive.map(item => <li key={item.id}>
        <p dir="auto">{item.question}</p>
        <Button disabled={disabled || busy} onClick={() => reopen(item)}>{vi ? "Xem lại ngoại tuyến" : "Review offline"}</Button>{" "}
        <Button disabled={disabled || busy} onClick={() => remove(item.id)}>{vi ? "Xóa bản ghim" : "Delete saved copy"}</Button>
      </li>)}</ol>
    </details>}
  </details>;
}
