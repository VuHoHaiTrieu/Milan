import { useEffect, useRef, useState, type FormEvent } from "react";
import { listen } from "@tauri-apps/api/event";
import {
  cancelAssistantRequest, researchPublicTopic, saveRfcComparison, searchPublicEncyclopedia,
  type AssistantModelMode, type PublicResearchReport, type PublicResearchStep, type PublicSearchProvider, type PublicSearchResults, type ResearchCoverage,
} from "../../app/device";
import { withTimeout } from "../../app/asyncRequest";
import { Button } from "../../components/atlas";

const taskStateKey = "milan.public-research.phase.v1";
export default function PublicSearch({ language, modelMode, disabled }: {
  language: "vi" | "en"; modelMode: AssistantModelMode; disabled: boolean;
}) {
  const vi = language === "vi";
  const [query, setQuery] = useState("");
  const [provider, setProvider] = useState<PublicSearchProvider | "agent">("wikipedia");
  const [coverage, setCoverage] = useState<ResearchCoverage>("bothCatalogs");
  const [useLocalModel, setUseLocalModel] = useState(false);
  const [busy, setBusy] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [result, setResult] = useState<PublicSearchResults | null>(null);
  const [research, setResearch] = useState<PublicResearchReport | null>(null);
  const [steps, setSteps] = useState<PublicResearchStep[]>([]);
  const [saving, setSaving] = useState(false);
  const [savedName, setSavedName] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [checkpointUnavailable, setCheckpointUnavailable] = useState(false);
  const [interrupted, setInterrupted] = useState(() => {
    try { return ["running", "interrupted"].includes(localStorage.getItem(taskStateKey) ?? ""); } catch { return false; }
  });
  const active = useRef<{ id: string; cancelled: boolean } | null>(null);
  const limit = new TextEncoder().encode(query.trim()).length > 192;
  const direct = provider === "rfcEditor";
  const invalidInput = direct ? !/^https:\/\/www\.rfc-editor\.org\/rfc\/rfc[1-9][0-9]{0,4}\.txt$/.test(query.trim())
    : /[@/:\\\p{Cc}]/u.test(query.trim());
  const wikipediaHost = vi ? "vi.wikipedia.org" : "en.wikipedia.org";
  const hosts = wikipediaHost + " + api.crossref.org";
  const host = { wikipedia: wikipediaHost, crossref: "api.crossref.org", rfcEditor: "www.rfc-editor.org", compare: hosts, brave: "api.search.brave.com", agent: hosts }[provider];

  function rememberPhase(phase: "running" | "complete" | "partial" | "interrupted") {
    try { localStorage.setItem(taskStateKey, phase); } catch { setCheckpointUnavailable(true); }
  }

  useEffect(() => {
    let disposed = false;
    let unregister: (() => void) | undefined;
    void listen<{ requestId: string; step: PublicResearchStep }>("public-research-step", ({ payload }) => {
      if (!disposed && active.current?.id === payload.requestId && !active.current.cancelled) {
        setSteps(current => current.length < 6 ? [...current, payload.step] : current);
      }
    }).then(unlisten => {
      if (disposed) unlisten();
      else unregister = unlisten;
    }).catch(() => { /* the terminal report also carries the trace */ });
    return () => {
      disposed = true;
      unregister?.();
      if (active.current) {
        active.current.cancelled = true;
        void cancelAssistantRequest(active.current.id).catch(() => false);
        active.current = null;
      }
    };
  }, []);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const text = query.trim();
    if (disabled || saving || active.current || !text || limit || invalidInput) return;
    const request = { id: crypto.randomUUID(), cancelled: false };
    active.current = request;
    setBusy(true);
    setError(null);
    setResult(null);
    setResearch(null);
    setSteps([]);
    setSavedName(null);
    if (provider === "agent") {
      setInterrupted(false);
      rememberPhase("running");
    }
    try {
      if (provider === "agent") {
        const outcome = await withTimeout(researchPublicTopic(text, language, request.id, modelMode, coverage, useLocalModel), 82_000, "search_timeout");
        if (request.cancelled) return;
        setResearch(outcome);
        setSteps(outcome.steps);
        rememberPhase(outcome.complete ? "complete" : "partial");
      } else {
        const outcome = await withTimeout(searchPublicEncyclopedia(text, language, request.id, provider), provider === "compare" ? 28_000 : 18_000, "search_timeout");
        if (!request.cancelled) setResult(outcome);
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (code === "search_timeout") void cancelAssistantRequest(request.id).catch(() => false);
      if (provider === "agent" && !request.cancelled) rememberPhase("interrupted");
      if (!request.cancelled) setError(code);
    } finally {
      if (active.current === request) {
        active.current = null;
        setBusy(false);
        setStopping(false);
      }
    }
  }

  async function stop() {
    const request = active.current;
    if (!request || stopping || request.cancelled) return;
    request.cancelled = true;
    setStopping(true);
    setError("search_stopped");
    if (provider === "agent") rememberPhase("interrupted");
    try {
      const accepted = await withTimeout(cancelAssistantRequest(request.id), 3_000);
      if (!accepted) setStopping(false);
    } catch {
      setStopping(false);
    }
  }

  async function save() {
    const reportId = research?.reportId;
    if (!reportId || saving || busy || disabled) return;
    setSaving(true);
    setError(null);
    try {
      const receipt = await saveRfcComparison(reportId, language, crypto.randomUUID(), "markdown");
      if (receipt) {
        setSavedName(receipt.name);
        setResearch(current => current && { ...current, reportId: null });
      }
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (code !== "assistant_busy") setResearch(current => current && { ...current, reportId: null });
      setError(code);
    } finally {
      setSaving(false);
    }
  }

  const originName = { wikipedia: "Wikipedia", crossref: "Crossref" };
  const statusName = vi ? {
    found: "Tìm thấy ứng viên", empty: "Không có ứng viên", verified: "Đã đối chiếu bản ghi", failed: "Không thể xác minh",
  } : { found: "Candidates found", empty: "No candidates", verified: "Record verified", failed: "Could not verify" };
  const partialReason = research?.reason === "research_deadline" ? (vi ? "Đã hết thời gian tra cứu." : "The research timed out.")
    : research?.reason === "research_plan_invalid" ? (vi ? "Model không đưa ra bước hợp lệ." : "The model did not return a valid next step.")
    : research?.coverage === "bothCatalogs" ? (vi ? "Cần ba bản ghi đã xác minh, có ít nhất một bản ghi từ mỗi danh mục." : "This task requires three verified records, with at least one from each catalog.")
    : vi ? "Chưa thu được đủ ba bản ghi đã xác minh." : "Fewer than three records were verified.";
  const message = error === "search_stopped" ? (vi ? "Đã dừng tra cứu." : "Search stopped.")
    : error === "research_model_low_memory" ? (vi ? "RAM khả dụng chưa đủ để chạy model." : "There is not enough available memory to start the model.")
    : error === "research_model_unavailable" ? (vi ? "Chưa khởi động được model cục bộ." : "The local model could not start.")
    : error === "report_expired" ? (vi ? "Báo cáo đã hết hạn. Hãy tra cứu lại." : "The report expired. Research the topic again.")
    : error === "report_already_exists" ? (vi ? "Tên tệp đã tồn tại." : "The file already exists.")
    : error?.startsWith("report_") ? (vi ? "Chưa lưu được báo cáo." : "Could not save the report.")
    : error === "search_unsupported" ? (vi ? "Tra cứu công khai hiện hỗ trợ Windows." : "Public research currently supports Windows.")
    : error === "search_rate_limited" ? (vi ? "Nguồn đang giới hạn lượt truy vấn. Hãy thử lại sau." : "The source is rate limiting requests. Try again later.")
    : error === "search_provider_not_configured" ? (vi ? "Brave Search chưa được cấu hình cho tiến trình Milan." : "Brave Search is not configured for the Milan process.")
    : error === "search_provider_rejected" ? (vi ? "Brave Search từ chối xác thực hoặc gói truy cập." : "Brave Search rejected the credentials or plan.")
    : error === "search_timeout" ? (vi ? "Đã hết thời gian tra cứu. Hãy thử lại." : "The search timed out. Try again.")
    : error === "assistant_busy" ? (vi ? "Milan đang xử lý yêu cầu khác." : "Milan is working on another request.")
    : vi ? "Không thể lấy kết quả. Hãy kiểm tra kết nối và thử lại." : "Could not get results. Check your connection and retry.";

  return <details className="assistant-disclosure assistant-public-search atlas-card">
    <summary>{vi ? "Tra cứu nguồn công khai" : "Public research"}</summary>
    <form onSubmit={submit} aria-busy={busy}>
      <label htmlFor="milan-public-provider">{vi ? "Nguồn tra cứu" : "Research source"}</label>
      <select id="milan-public-provider" value={provider} disabled={busy || saving} onChange={event => {
        const value = event.target.value;
        if (value === "wikipedia" || value === "crossref" || value === "rfcEditor" || value === "compare" || value === "brave" || value === "agent") {
          if (direct !== (value === "rfcEditor")) setQuery("");
          setProvider(value);
          setError(null);
          setResult(null);
          setResearch(null);
          setSteps([]);
          setSavedName(null);
        }
      }}>
        <option value="wikipedia">Wikipedia</option>
        <option value="crossref">{vi ? "Ấn phẩm khoa học · Crossref" : "Scholarly publications · Crossref"}</option>
        <option value="compare">Wikipedia + Crossref</option>
        <option value="agent">{vi ? "Agent nghiên cứu · Wikipedia + Crossref" : "Research agent · Wikipedia + Crossref"}</option>
        <option value="brave">{vi ? "Tìm web · Brave Search (cần cấu hình)" : "Web search · Brave Search (configuration required)"}</option>
        <option value="rfcEditor">{vi ? "Đọc tài liệu kỹ thuật RFC" : "Read an RFC technical document"}</option>
      </select>
      {provider === "agent" && <>
        <label htmlFor="milan-research-coverage">{vi ? "Điều kiện hoàn thành" : "Completion criteria"}</label>
        <select id="milan-research-coverage" value={coverage} disabled={busy || saving}
          onChange={event => setCoverage(event.target.value === "bothCatalogs" ? "bothCatalogs" : "anyCatalog")}>
          <option value="bothCatalogs">{vi ? "Ba bản ghi từ cả hai danh mục" : "Three records across both catalogs"}</option>
          <option value="anyCatalog">{vi ? "Ba bản ghi từ danh mục bất kỳ" : "Three records from either catalog"}</option>
        </select>
        <label htmlFor="milan-research-ranking">{vi ? "Cách chọn bản ghi" : "Record selection"}</label>
        <select id="milan-research-ranking" value={useLocalModel ? "model" : "planner"} disabled={busy || saving}
          onChange={event => setUseLocalModel(event.target.value === "model")}>
          <option value="planner">{vi ? "Theo tiêu chí của tác vụ" : "Task criteria"}</option>
          <option value="model">{vi ? "Dùng mô hình cục bộ" : "Use a local model"}</option>
        </select>
      </>}
      <label htmlFor="milan-public-query">{direct ? (vi ? "Địa chỉ RFC dạng văn bản" : "Plain-text RFC address") : vi ? "Chủ đề công khai" : "Public topic"}</label>
      <input id="milan-public-query" value={query} onChange={event => setQuery(event.target.value)} maxLength={192}
        placeholder={direct ? "https://www.rfc-editor.org/rfc/rfc9110.txt" : undefined}
        disabled={busy || saving} aria-describedby="milan-public-disclosure" aria-invalid={!!query.trim() && (limit || invalidInput)} />
      <p className="muted" id="milan-public-disclosure">{provider === "agent" ? (vi
        ? "Gửi đúng chủ đề này đến " + hosts + ". Milan dùng tối đa sáu yêu cầu để xác minh ba bản ghi."
        : "Send this exact public topic to " + hosts + ". Milan uses up to six requests to verify three records.") : direct ? (vi ? "Milan đọc phần tóm tắt từ tài liệu văn bản của RFC Editor." : "Milan reads the abstract from a plain-text RFC Editor document.") : vi
        ? `Chỉ gửi nội dung của ô này đến ${host}. Hãy dùng chủ đề công khai và tránh thông tin cá nhân.`
        : `Only this field is sent to ${host}. Use a public topic and leave out personal information.`}</p>
      {provider === "brave" && <p className="muted">{vi ? "Mỗi lần gửi dùng một lượt truy vấn trong gói Brave đã cấu hình." : "Each submission uses one request from the configured Brave plan."}</p>}
      {query.trim() && (limit || invalidInput) && <p role="status">{direct
        ? (vi ? "Nhập địa chỉ .txt của RFC Editor như ví dụ phía trên." : "Enter an RFC Editor .txt address as shown above.")
        : vi ? "Nhập chủ đề tối đa 192 byte, tránh địa chỉ, đường dẫn và email." : "Use up to 192 bytes and omit addresses, paths, and email."}</p>}
      <Button type="submit" disabled={disabled || busy || saving || !query.trim() || limit || invalidInput}>
        {provider === "agent" ? (vi ? "Cho phép và nghiên cứu" : "Allow and research")
          : direct ? (vi ? "Đọc phần tóm tắt" : "Read abstract") : vi ? "Gửi truy vấn và tìm" : "Send query and search"}
      </Button>{" "}
      {busy && <Button type="button" disabled={stopping} onClick={() => void stop()}>{vi ? "Dừng tra cứu" : "Stop search"}</Button>}
    </form>
    {busy && <p role="status">{vi ? "Đang tra cứu…" : "Searching…"}</p>}
    {error && <p role="status">{message}</p>}
    {provider === "agent" && interrupted && !busy && <p role="status">{vi
      ? "Lượt trước bị gián đoạn. Nhập lại chủ đề để cấp quyền cho lượt mới."
      : "The previous run was interrupted. Enter the topic to approve a new run."}</p>}
    {provider === "agent" && checkpointUnavailable && <p role="status">{vi
      ? "Không lưu được trạng thái lượt này trong hồ sơ cục bộ."
      : "The local profile could not save the status of this run."}</p>}
    {steps.length > 0 && <ol aria-label={vi ? "Các bước đã thực hiện" : "Executed steps"}>
      {steps.map((step, index) => <li key={index}>{step.action === "search" ? (vi ? "Tìm" : "Search") : (vi ? "Đọc bản ghi" : "Read record")} · {originName[step.origin]} · {step.error === "research_topic_missing"
        ? (vi ? "Không thấy đủ từ khóa chủ đề" : "Too few topic keywords found")
        : step.error === "search_timeout" ? (vi ? "Nguồn phản hồi quá thời hạn" : "The source timed out") : statusName[step.result]}</li>)}
    </ol>}
    {research && <section aria-live="polite">
      <p role="status">{research.complete ? (research.coverage === "bothCatalogs"
        ? (vi ? "Đã xác minh ba bản ghi từ cả Wikipedia và Crossref." : "Three records verified across Wikipedia and Crossref.")
        : (vi ? "Đã xác minh ba bản ghi." : "Three records verified.")) : (vi
        ? "Nghiên cứu chưa hoàn tất. Chỉ hiển thị nguồn đã xác minh."
        : "Research is incomplete. Only verified sources are shown.")}{research.model && ` · ${research.model}`}</p>
      {!research.complete && <p>{partialReason}</p>}
      <ol>{research.sources.map(source => <li key={source.url}>
        <strong dir="auto">{source.title}</strong>
        <p dir="auto">{source.text}</p>
        <small dir="ltr">{source.url}</small>
        <p className="muted">{source.origin === "crossref" ? (vi ? "Thông tin ấn phẩm" : "Publication metadata") : (vi ? "Đoạn trích" : "Excerpt")}</p>
      </li>)}</ol>
      {research.reportId && <Button type="button" disabled={saving || busy || disabled} onClick={() => void save()}>{vi ? "Lưu báo cáo Markdown" : "Save Markdown report"}</Button>}
      {savedName && <p>{vi ? "Đã kiểm tệp" : "Verified file"} · {savedName}</p>}
    </section>}
    {result && <section aria-live="polite">
      <p>{result.sources.length === 0 ? (vi ? "Không tìm thấy bài viết." : "No articles found.") :
        `${vi ? "Truy xuất lúc" : "Retrieved at"} ${new Date(result.retrievedAtMs).toLocaleString(language)}`}</p>
      {!!result.failedProviders?.length && <p>{vi ? "Nguồn chưa phản hồi" : "Unavailable sources"} · {result.failedProviders.join(", ")}</p>}
      <ol>{result.sources.map(source => <li key={source.url}>
        <strong dir="auto">{source.title}</strong>
        {source.excerpt && <p dir="auto">{source.excerpt}</p>}
        <small dir="ltr">{source.url}</small>
        <p className="muted">{source.provider}{source.published ? ` · ${source.published}` : ""}</p>
      </li>)}</ol>
    </section>}
  </details>;
}
