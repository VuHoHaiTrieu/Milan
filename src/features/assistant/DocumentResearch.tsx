import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import {
  cancelAssistantRequest, compareRfcDocuments, getImageOcrLanguages, inspectImageText, inspectLocalDocuments, inspectPdfPage, saveRfcComparison,
  type DocumentDraft, type LocalReading, type OcrLanguage, type OcrReading, type PdfPageReading, type ResearchReportFormat, type RfcComparison, type RfcDraft, type SavedResearchReport, type SourcePassage,
} from "../../app/device";
import { withTimeout } from "../../app/asyncRequest";
import { Button } from "../../components/atlas";
import { candidatePng, decodeOcrImage } from "./ocrImage";
import OcrTextLines from "./OcrTextLines";
import { readResearchArchive, researchArchiveLimit, rfcDocumentUrl, writeResearchArchive, type ArchivedResearch } from "./researchArchive";
import { readResearchCheckpoint, writeResearchCheckpoint, type ResearchCheckpoint } from "./researchCheckpoint";

const maxDocumentBytes = 96 * 1024;
const maxPdfBytes = 8 * 1024 * 1024;
const maxPdfPage = 10_000;

function Passages({ items, source, vi, fromRecognition = false }: {
  items: SourcePassage[]; source: number; vi: boolean; fromRecognition?: boolean;
}) {
  if (!items.length) return <p className="muted">{vi ? "Không tìm thấy đoạn khớp." : "No matching passage."}</p>;
  const label = fromRecognition ? (vi ? "Dòng nhận dạng" : "Recognized lines") : (vi ? "Dòng" : "Lines");
  return <ul className="assistant-source-passages">{items.map((item, index) =>
    <li key={index}>
      <small className="muted">[{source}] {label} {item.firstLine}{item.lastLine !== item.firstLine && `–${item.lastLine}`}</small>
      <blockquote dir="auto">{item.text}</blockquote>
    </li>
  )}</ul>;
}

function message(reason: string, vi: boolean) {
  switch (reason) {
    case "search_stopped":
    case "stopped":
    case "ocr_stopped":
    case "knowledge_stopped": return vi ? "Đã dừng đọc tài liệu." : "Document reading stopped.";
    case "ocr_unsupported": return vi ? "Nhận dạng chữ trong ảnh và PDF hiện hỗ trợ Windows." : "Image and PDF text recognition currently requires Windows.";
    case "ocr_invalid_image": return vi ? "Chọn một ảnh PNG hợp lệ, tối đa 8 MiB và 2 triệu điểm ảnh." : "Choose one valid PNG up to 8 MiB and 2 million pixels.";
    case "ocr_language_unavailable": return vi ? "Windows thiếu bộ nhận dạng cho ngôn ngữ đã chọn." : "Windows has no recognizer for the selected language.";
    case "ocr_unavailable": return vi ? "Chưa khởi động được bộ nhận dạng Windows." : "The Windows OCR engine could not start.";
    case "ocr_timeout": return vi ? "Bộ nhận dạng hết thời gian xử lý. Hãy thử với ảnh nhỏ hơn." : "The OCR engine timed out. Try a smaller image.";
    case "ocr_failed": return vi ? "Không đọc được chữ trong ảnh này." : "The image text could not be read.";
    case "pdf_invalid_document": return vi ? "Chọn một tệp PDF hợp lệ tối đa 8 MiB." : "Choose one valid PDF up to 8 MiB.";
    case "pdf_invalid_page": return vi ? "Chọn số trang có trong PDF, từ 1 đến 10.000." : "Choose a page in the PDF from 1 to 10,000.";
    case "pdf_read_failed": return vi ? "Không đọc được PDF. Kiểm tra tệp và chọn bản không cần mật khẩu." : "Could not read the PDF. Check the file and choose a copy without password protection.";
    case "pdf_timeout": return vi ? "Hết thời gian đọc trang PDF. Hãy thử trang khác." : "Reading this PDF page timed out. Try another page.";
    case "search_unsupported": return vi ? "Đối chiếu và lưu RFC hiện hỗ trợ Windows." : "RFC comparison and saving are currently available on Windows.";
    case "knowledge_invalid_question": return vi ? "Nhập câu hỏi có từ khóa cụ thể." : "Enter a question with specific terms.";
    case "knowledge_invalid_document": return vi ? "Chọn tối đa ba tệp TXT, Markdown hoặc CSV UTF-8, mỗi tệp tối đa 96 KiB." : "Choose up to three UTF-8 TXT, Markdown or CSV files, each up to 96 KiB.";
    case "knowledge_unreadable_source": return vi ? "Tệp trống hoặc không đọc được dưới dạng UTF-8." : "The file is empty or could not be read as UTF-8.";
    case "knowledge_invalid_csv": return vi ? "Chọn CSV phân cách bằng dấu phẩy, có dòng tiêu đề và cùng số cột ở mỗi bản ghi. Giới hạn 128 cột và 2.048 bản ghi." : "Choose a comma-separated CSV with headers and consistent columns. The limit is 128 columns and 2,048 records.";
    case "approval_unavailable":
    case "report_expired": return vi ? "Báo cáo đã hết hạn hoặc đã dùng để lưu. Hãy đọc lại tài liệu." : "The report expired or was already used to save. Read the documents again.";
    case "report_already_exists": return vi ? "Tên tệp đã tồn tại. Hãy đối chiếu lại và chọn tên mới." : "That file already exists. Compare again and choose a new name.";
    case "report_invalid_path": return vi ? "Chọn tên đúng định dạng báo cáo trong thư mục cục bộ có thể truy cập." : "Choose a matching file extension in an accessible local folder.";
    case "report_encode_failed": return vi ? "Không thể tạo tài liệu Word từ báo cáo này." : "Could not create a Word document from this report.";
    case "report_incomplete_file": return vi ? "Chưa xác minh được báo cáo. Tệp đích có thể chưa hoàn chỉnh." : "The report could not be verified. The destination file may be incomplete.";
    case "report_write_failed": return vi ? "Không thể tạo tệp tại vị trí đã chọn." : "Could not create a file at that location.";
    case "assistant_busy": return vi ? "Milan đang xử lý yêu cầu khác." : "Milan is working on another request.";
    default: return vi ? "Chưa đọc được tài liệu. Hãy kiểm tra nguồn và thử lại." : "Could not read the documents. Check the sources and retry.";
  }
}

export default function DocumentResearch({ language, disabled, draft, documentDraft, imageRequest = 0 }: {
  language: "vi" | "en"; disabled: boolean; draft?: RfcDraft | null; documentDraft?: DocumentDraft | null; imageRequest?: number;
}) {
  const vi = language === "vi";
  const id = useId();
  const [mode, setMode] = useState<"local" | "rfc" | "ocr" | "pdf">("local");
  const [wordGoal, setWordGoal] = useState(false);
  const [question, setQuestion] = useState("");
  const [urls, setUrls] = useState<[string, string]>(["", ""]);
  const [files, setFiles] = useState<File[]>([]);
  const [comparison, setComparison] = useState<(RfcComparison & { question: string; archived?: boolean }) | null>(null);
  const [reading, setReading] = useState<LocalReading[] | null>(null);
  const [image, setImage] = useState<(OcrReading & { name: string; bitmap: Awaited<ReturnType<typeof decodeOcrImage>> }) | null>(null);
  const [pdfPage, setPdfPage] = useState("1");
  const [pdf, setPdf] = useState<(PdfPageReading & { name: string }) | null>(null);
  const [ocrLanguages, setOcrLanguages] = useState<OcrLanguage[] | null>(null);
  const [ocrLanguage, setOcrLanguage] = useState<OcrLanguage>(language);
  const [ocrError, setOcrError] = useState<string | null>(null);
  const [saved, setSaved] = useState<SavedResearchReport | null>(null);
  const [status, setStatus] = useState<"reading" | "saving" | null>(null);
  const [stopping, setStopping] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [archive, setArchive] = useState<ArchivedResearch[]>([]);
  const [archiveStatus, setArchiveStatus] = useState<"saved" | "deleted" | "error" | "full" | null>(null);
  const [checkpoint, setCheckpoint] = useState<ResearchCheckpoint | null>(null);
  const [checkpointError, setCheckpointError] = useState(false);
  const active = useRef<{ id: string; cancelled: boolean } | null>(null);
  const disclosure = useRef<HTMLDetailsElement>(null);
  const reviewedDraft = useRef<RfcDraft | null>(null);
  const reviewedDocument = useRef<DocumentDraft | null>(null);
  const reviewedImageRequest = useRef(0);
  const filePicker = useRef<HTMLInputElement>(null);
  const optical = mode === "ocr" || mode === "pdf";
  const validPdfPage = /^\d{1,5}$/.test(pdfPage) && Number(pdfPage) >= 1 && Number(pdfPage) <= maxPdfPage;
  const invalidFiles = mode === "ocr" ? files.length > 1 || files.some(file => !candidatePng(file))
    : mode === "pdf" ? files.length > 1 || files.some(file => !/\.pdf$/i.test(file.name) || file.size === 0 || file.size > maxPdfBytes)
    : mode === "local" && (files.length > 3 || files.some(file => !/\.(txt|md|csv)$/i.test(file.name) || file.size === 0 || file.size > maxDocumentBytes));
  const invalidQuestion = (!optical && !question.trim()) || new TextEncoder().encode(question.trim()).length > 512;
  const validUrls = urls.every(url => rfcDocumentUrl.test(url.trim())) && urls[0].trim() !== urls[1].trim();
  const validSource = mode === "rfc" ? validUrls : files.length > 0 && !invalidFiles
    && (!optical || ocrLanguages?.includes(ocrLanguage) === true)
    && (mode !== "pdf" || validPdfPage);
  const busy = status !== null;

  function openDocumentPanel() {
    if (!disclosure.current) return;
    disclosure.current.open = true;
    disclosure.current.querySelector("summary")?.focus();
    disclosure.current.scrollIntoView({ block: "nearest" });
  }

  useEffect(() => {
    if (!draft || draft === reviewedDraft.current || busy || disabled) return;
    reviewedDraft.current = draft;
    setWordGoal(false);
    setMode("rfc");
    setUrls(draft.urls);
    setQuestion(draft.question);
    setFiles([]);
    clearResults();
    openDocumentPanel();
  }, [draft, busy, disabled]);

  useEffect(() => {
    if (!documentDraft || documentDraft === reviewedDocument.current || busy || disabled) return;
    reviewedDocument.current = documentDraft;
    setWordGoal(true);
    setMode("local");
    setQuestion(documentDraft.question);
    setFiles([]);
    clearResults();
    openDocumentPanel();
  }, [documentDraft, busy, disabled]);

  useEffect(() => {
    if (!imageRequest || imageRequest === reviewedImageRequest.current || disabled || busy) return;
    reviewedImageRequest.current = imageRequest;
    setWordGoal(false);
    if (mode !== "ocr") {
      setMode("ocr");
      setQuestion("");
      setFiles([]);
      clearResults();
    }
    openDocumentPanel();
  }, [imageRequest, disabled, busy, mode]);

  useEffect(() => {
    if (!optical) return;
    let disposed = false;
    void withTimeout(getImageOcrLanguages(), 5000, "ocr_unavailable").then(supported => {
      if (disposed) return;
      setOcrLanguages(supported);
      setOcrLanguage(current => supported.includes(current) ? current : supported[0] ?? current);
    }, reason => {
      if (!disposed) setOcrError(reason instanceof Error ? reason.message : String(reason));
    });
    return () => { disposed = true; };
  }, [mode, optical]);

  useEffect(() => () => {
    const request = active.current;
    if (request) {
      request.cancelled = true;
      void cancelAssistantRequest(request.id).catch(() => false);
    }
  }, []);

  function clearResults() {
    setComparison(null);
    setReading(null);
    setImage(null);
    setPdf(null);
    setSaved(null);
    setError(null);
    setArchiveStatus(null);
  }

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (disabled || active.current || invalidQuestion || !validSource) return;
    void runReading();
  }

  function persistCheckpoint(task: ResearchCheckpoint | null) {
    try {
      writeResearchCheckpoint(window.localStorage, task);
      setCheckpoint(task);
      setCheckpointError(false);
      return true;
    } catch {
      setCheckpointError(true);
      return false;
    }
  }

  function saveCheckpoint() {
    if (mode !== "rfc" || disabled || busy || invalidQuestion || !validUrls) return;
    persistCheckpoint({ id: crypto.randomUUID(), createdAt: Date.now(), question: question.trim(),
      urls: [urls[0].trim(), urls[1].trim()], phase: "ready" });
  }

  function continueCheckpoint(task: ResearchCheckpoint) {
    if (disabled || active.current) return;
    if (task.result) {
      reopen(task.result);
      return;
    }
    if (!persistCheckpoint({ ...task, phase: "running" })) return;
    setMode("rfc");
    setUrls(task.urls);
    setQuestion(task.question);
    void runReading(task);
  }

  async function runReading(task?: ResearchCheckpoint) {
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    clearResults();
    setStatus("reading");
    let completed: ArchivedResearch | undefined;
    try {
      if (task || mode === "rfc") {
        const sourceUrls = task?.urls ?? [urls[0].trim(), urls[1].trim()];
        const requestedQuestion = task?.question ?? question.trim();
        const result = await withTimeout(compareRfcDocuments(sourceUrls, requestedQuestion, request.id), 25_000, "document_timeout");
        if (!request.cancelled) {
          setComparison({ ...result, question: requestedQuestion });
          if (task && result.sources.some(source => !source.error)) {
            completed = { id: task.id, savedAt: Date.now(), question: requestedQuestion, comparison: result };
          }
        }
      } else if (mode === "ocr" || mode === "pdf") {
        const [file] = files;
        let lines: string[];
        if (mode === "pdf") {
          const bytes = new Uint8Array(await file.arrayBuffer());
          if (request.cancelled) return;
          const result = await withTimeout(inspectPdfPage(bytes, Number(pdfPage), ocrLanguage, request.id), 18_000, "pdf_timeout");
          if (request.cancelled) return;
          setPdf({ ...result, name: file.name });
          lines = result.text.lines;
        } else {
          const bitmap = await decodeOcrImage(file);
          if (request.cancelled) return;
          const result = await withTimeout(inspectImageText(bitmap, ocrLanguage, request.id), 16_000, "ocr_timeout");
          if (request.cancelled) return;
          setImage({ ...result, name: file.name, bitmap });
          lines = result.lines;
        }
        const transcript = lines.join("\n");
        if (question.trim() && transcript.trim()) {
          const docs = [{ name: "ocr-transcript.txt", text: transcript }];
          const matches = await withTimeout(inspectLocalDocuments(docs, question.trim(), request.id), 8000, "document_timeout");
          if (!request.cancelled) setReading(matches.map(doc => ({ ...doc, name: file.name })));
        }
      } else {
        let docs: { name: string; text: string }[];
        try {
          const decoder = new TextDecoder("utf-8", { fatal: true });
          docs = await Promise.all(files.map(async file => {
            try { return { name: file.name, text: decoder.decode(await file.arrayBuffer()) }; }
            catch {
              if (wordGoal) return { name: file.name, text: "" };
              throw new Error("knowledge_invalid_document");
            }
          }));
        } catch {
          throw new Error("knowledge_invalid_document");
        }
        if (request.cancelled) return;
        const result = await withTimeout(inspectLocalDocuments(docs, question.trim(), request.id, language, wordGoal), 8_000, "document_timeout");
        if (!request.cancelled) setReading(result);
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (["document_timeout", "ocr_timeout", "pdf_timeout"].includes(code)) void cancelAssistantRequest(request.id).catch(() => false);
      if (!request.cancelled) setError(code);
    } finally {
      if (task) {
        try {
          if (readResearchCheckpoint(window.localStorage)?.id === task.id) {
            persistCheckpoint(completed ? { ...task, phase: "complete", result: completed } : { ...task, phase: "interrupted" });
          }
        } catch {
          setCheckpointError(true);
        }
      }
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

  async function save(format: ResearchReportFormat) {
    const reportId = comparison?.reportId ?? reading?.[0]?.reportId;
    if (!reportId || disabled || active.current) return;
    active.current = { id: crypto.randomUUID(), cancelled: false };
    setStatus("saving");
    setError(null);
    try {
      const receipt = await saveRfcComparison(reportId, language, active.current.id, format);
      if (receipt) {
        setSaved(receipt);
        clearReportPermission();
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      setError(code);
      if (code !== "assistant_busy") clearReportPermission();
    } finally {
      active.current = null;
      setStatus(null);
    }
  }

  function clearReportPermission() {
    setComparison(current => current && { ...current, reportId: null });
    setReading(current => current?.map(entry => ({ ...entry, reportId: undefined })) ?? null);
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

  return <details ref={disclosure} className="assistant-disclosure assistant-public-search assistant-documents atlas-card" onToggle={event => {
    if (!event.currentTarget.open) return;
    try {
      setArchive(readResearchArchive(window.localStorage));
    } catch {
      setArchiveStatus("error");
    }
    try {
      setCheckpoint(readResearchCheckpoint(window.localStorage));
      setCheckpointError(false);
    } catch {
      setCheckpointError(true);
    }
  }}>
    <summary>{vi ? "Đọc và đối chiếu tài liệu" : "Read and compare documents"}</summary>
    <form onSubmit={submit} aria-busy={busy}>
      <label htmlFor={id + "-mode"}>{vi ? "Nguồn tài liệu" : "Document source"}</label>
      <select id={id + "-mode"} value={mode} disabled={busy} onChange={event => {
        const next = event.target.value;
        setWordGoal(false);
        setMode(next === "rfc" || next === "ocr" || next === "pdf" ? next : "local");
        setOcrLanguages(null);
        setOcrError(null);
        setFiles([]);
        clearResults();
      }}>
        <option value="local">{vi ? "Tệp trên thiết bị" : "Files on this device"}</option>
        <option value="ocr">{vi ? "Chữ trong ảnh PNG · Windows" : "Text in a PNG image · Windows"}</option>
        <option value="pdf">{vi ? "Chữ trong trang PDF · Windows" : "Text on a PDF page · Windows"}</option>
        <option value="rfc">{vi ? "Hai tài liệu RFC công khai · Windows" : "Two public RFC documents · Windows"}</option>
      </select>
      {mode !== "rfc" ? <>
        <Button disabled={disabled || busy || (optical && !ocrLanguages?.length)} aria-describedby={id + "-scope"} onClick={() => filePicker.current?.click()}>
          {mode === "ocr" ? (vi ? "Chọn ảnh PNG…" : "Choose a PNG image…")
            : mode === "pdf" ? (vi ? "Chọn tệp PDF…" : "Choose a PDF…")
            : (vi ? "Chọn tệp TXT, Markdown hoặc CSV…" : "Choose TXT, Markdown or CSV files…")}
        </Button>
        <input key={mode} ref={filePicker} type="file" accept={mode === "ocr" ? ".png" : mode === "pdf" ? ".pdf" : ".txt,.md,.csv"} multiple={mode === "local"} hidden disabled={disabled || busy} onChange={event => {
          setFiles(Array.from(event.target.files ?? []));
          setPdfPage("1");
          clearResults();
        }} />
        {files.length > 0 && <p role="status" className="assistant-file-selection" dir="auto">
          {files.slice(0, 3).map(file => file.name).join(" · ")}
        </p>}
        <p id={id + "-scope"} className="muted">{mode === "ocr"
          ? (vi ? "Một ảnh PNG tối đa 8 MiB và 2 triệu điểm ảnh. Chữ nhận dạng được giữ trong phiên trên thiết bị này." : "One PNG up to 8 MiB and 2 million pixels. Recognized text stays in this session on this device.")
          : mode === "pdf" ? (vi ? "Một PDF tối đa 8 MiB. Milan nhận dạng trang đã chọn và giữ kết quả trong phiên này." : "One PDF up to 8 MiB. Milan recognizes the selected page and keeps the result in this session.")
          : (vi ? "Tối đa 3 tệp UTF-8, 96 KiB mỗi tệp. Milan chỉ đọc tệp đã chọn và giữ kết quả trong phiên này." : "Up to 3 UTF-8 files, 96 KiB each. Milan reads only the selected files and keeps results in this session.")}</p>
        {mode === "pdf" && <>
          <label htmlFor={id + "-pdf-page"}>{vi ? "Trang cần đọc" : "Page to read"}</label>
          <input id={id + "-pdf-page"} type="number" min={1} max={maxPdfPage} step={1} value={pdfPage}
            aria-invalid={!validPdfPage} disabled={busy} onChange={event => {
              setPdfPage(event.target.value);
              clearResults();
            }} />
        </>}
        {optical && <>
          <label htmlFor={id + "-ocr-language"}>{vi ? "Ngôn ngữ nhận dạng" : "Recognition language"}</label>
          <select id={id + "-ocr-language"} value={ocrLanguage} disabled={busy || !ocrLanguages?.length} onChange={event => {
            setOcrLanguage(event.target.value === "vi" ? "vi" : "en");
            clearResults();
          }}>
            <option value="vi" disabled={!ocrLanguages?.includes("vi")}>{vi ? "Tiếng Việt" : "Vietnamese"}{ocrLanguages && !ocrLanguages.includes("vi") ? (vi ? " · chưa có bộ nhận dạng" : " · recognizer unavailable") : ""}</option>
            <option value="en" disabled={!ocrLanguages?.includes("en")}>{vi ? "Tiếng Anh" : "English"}{ocrLanguages && !ocrLanguages.includes("en") ? (vi ? " · chưa có bộ nhận dạng" : " · recognizer unavailable") : ""}</option>
          </select>
          {(ocrError || ocrLanguages?.length === 0) && <p role="status">{message(ocrError ?? "ocr_language_unavailable", vi)}</p>}
          {!ocrError && !ocrLanguages && <p role="status">{vi ? "Đang kiểm tra bộ nhận dạng Windows…" : "Checking installed Windows recognizers…"}</p>}
        </>}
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
      <label htmlFor={id + "-question"}>{optical ? (vi ? "Từ khóa cần tìm trong chữ nhận dạng (không bắt buộc)" : "Search recognized text (optional)") : (vi ? "Nội dung cần tìm trong tài liệu" : "What to find in the documents")}</label>
      <input id={id + "-question"} value={question} maxLength={512} disabled={busy} onChange={event => setQuestion(event.target.value)} />
      {invalidFiles && <p role="status">{message(mode === "ocr" ? "ocr_invalid_image" : mode === "pdf" ? "pdf_invalid_document" : "knowledge_invalid_document", vi)}</p>}
      <Button type="submit" disabled={disabled || busy || invalidQuestion || !validSource}>
        {mode === "rfc" ? (vi ? "Đọc và đối chiếu" : "Read and compare")
          : mode === "ocr" ? (vi ? "Đọc chữ trong ảnh" : "Read image text")
          : mode === "pdf" ? (vi ? "Đọc trang PDF" : "Read PDF page")
          : (vi ? "Tìm đoạn liên quan" : "Find relevant passages")}
      </Button>{" "}
      {status === "reading" && <Button disabled={stopping} onClick={() => void stop()}>{vi ? "Dừng đọc" : "Stop reading"}</Button>}
      {mode === "rfc" && <Button disabled={disabled || busy || invalidQuestion || !validUrls} onClick={saveCheckpoint}>
        {checkpoint ? (vi ? "Thay việc RFC đã lưu" : "Replace saved RFC task") : (vi ? "Lưu việc đối chiếu RFC" : "Save RFC task")}
      </Button>}
    </form>
    {checkpoint && <section className="assistant-approval" aria-label={vi ? "Việc RFC đã lưu" : "Saved RFC task"}>
      <p dir="auto"><strong>{checkpoint.question}</strong></p>
      <p className="muted">{checkpoint.result ? (vi ? "Có kết quả đã lưu trên thiết bị." : "Results are stored on this device.")
        : checkpoint.phase === "ready" ? (vi ? "Đã lưu câu hỏi và hai nguồn trong tối đa 30 ngày." : "The question and its two sources are stored for up to 30 days.")
        : busy ? (vi ? "Đang đối chiếu các nguồn đã lưu…" : "Comparing the saved sources…")
        : (vi ? "Lượt trước chưa có kết quả đã lưu. Tiếp tục sẽ đọc lại hai nguồn." : "The previous run has no saved result. Continuing will read both sources again.")}</p>
      <div className="button-row">
        <Button disabled={disabled || busy} onClick={() => continueCheckpoint(checkpoint)}>
          {checkpoint.result ? (vi ? "Mở lại kết quả đã lưu" : "Reopen saved result") : (vi ? "Tiếp tục đối chiếu RFC" : "Continue RFC comparison")}
        </Button>
        <Button disabled={busy} onClick={() => persistCheckpoint(null)}>{vi ? "Bỏ việc đã lưu" : "Remove saved task"}</Button>
      </div>
    </section>}
    {checkpointError && <p role="status">{vi ? "Không truy cập được việc RFC đã lưu." : "The saved RFC task could not be accessed."}</p>}
    {status === "reading" && !stopping && <p role="status">{vi ? "Đang đọc tài liệu…" : "Reading documents…"}</p>}
    {error && <p role="status">{message(error, vi)}</p>}
    {image && <div className="assistant-file-selection" aria-live="polite">
      <p dir="auto"><strong>{image.name}</strong> · Windows OCR · {image.recognizer}</p>
      {image.lines.length ? <details open={!reading}><summary>{vi ? "Chữ nhận dạng được" : "Recognized text"}</summary>
        <OcrTextLines reading={image} bitmap={image.bitmap} language={language} />
      </details> : <p>{vi ? "Bộ nhận dạng không tìm thấy chữ." : "The recognizer found no text."}</p>}
      {image.truncated && <p role="status">{vi ? "Kết quả đã đạt giới hạn hiển thị. Chọn một ảnh nhỏ hơn để đọc phần còn lại." : "The result reached the output limit. Use a smaller image to read the remainder."}</p>}
    </div>}
    {pdf && <section className="assistant-file-selection" aria-live="polite">
      <p dir="auto"><strong>{pdf.name}</strong> · {vi ? "Trang" : "Page"} {pdf.page}/{pdf.pageCount} · Windows OCR · {pdf.text.recognizer}</p>
      {pdf.text.lines.length > 0 ? <details open={!reading}><summary>{vi ? "Chữ nhận dạng được trên trang này" : "Recognized text on this page"}</summary>
        <ol>{pdf.text.lines.map((line, index) => <li key={index} dir="auto">{line}</li>)}</ol>
      </details> : <p>{vi ? "Bộ nhận dạng không tìm thấy chữ trên trang này." : "The recognizer found no text on this page."}</p>}
      {pdf.text.truncated && <p role="status">{vi ? "Kết quả đã đạt giới hạn hiển thị." : "The page reached the output limit."}</p>}
    </section>}
    {reading?.some(doc => doc.error) && <p role="status">{vi ? "Kết quả một phần. Một số tài liệu chưa đọc được." : "Partial result. Some documents could not be read."}</p>}
    {reading && <ol aria-live="polite">{reading.map((doc, index) => <li key={index}>
      <strong dir="auto">{doc.name}{pdf && ` · ${vi ? "Trang" : "Page"} ${pdf.page}`}</strong>
      {doc.error ? <p>{message(doc.error, vi)}</p>
        : <Passages items={doc.passages} source={index + 1} vi={vi} fromRecognition={!!pdf || !!image} />}
    </li>)}</ol>}
    {reading?.[0]?.reportId && <div className="button-row">
      {!wordGoal && <Button disabled={disabled || busy} onClick={() => void save("markdown")}>
        {vi ? "Lưu kết quả Markdown…" : "Save Markdown findings…"}
      </Button>}
      <Button disabled={disabled || busy} onClick={() => void save("docx")}>
        {vi ? "Lưu kết quả Word…" : "Save Word findings…"}
      </Button>
    </div>}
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
      {comparison.reportId && <div className="button-row">
        <Button disabled={disabled || busy} onClick={() => void save("markdown")}>
          {vi ? "Lưu báo cáo Markdown…" : "Save Markdown report…"}
        </Button>
        <Button disabled={disabled || busy} onClick={() => void save("docx")}>
          {vi ? "Lưu báo cáo Word…" : "Save Word report…"}
        </Button>
      </div>}
      {!comparison.archived && comparison.sources.some(source => source.passages.length > 0) && <Button
        disabled={disabled || busy} onClick={pin}>{vi ? "Ghim đối chiếu trên thiết bị" : "Keep comparison on device"}</Button>}
    </section>}
    {status === "saving" && <p role="status">{vi ? "Đang lưu báo cáo…" : "Saving report…"}</p>}
    {saved && <p role="status">{vi ? "Đã lưu và đọc lại" : "Saved and read back"} · {saved.name} · {saved.bytes.toLocaleString(language)} byte</p>}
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
