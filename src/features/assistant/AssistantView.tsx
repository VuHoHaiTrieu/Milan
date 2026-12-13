import { useEffect, useRef, useState, type FormEvent } from "react";
import { listen } from "@tauri-apps/api/event";
import { withTimeout } from "../../app/asyncRequest";
import type { ActivityAction, ActivityOutcome } from "../../app/activity";
import { askDeviceAssistant, getAssistantModelStatus, stopAssistantModel, cancelAssistantRequest, clearAssistantContext, confirmMilanAction, type AssistantDestination, type AssistantModelStatus, type AssistantNotice, type AssistantProgress, type AssistantProvider, type AssistantResponse, type AssistantStepStatus, type LocalChange, type LocalPreview } from "../../app/device";
import "./assistant.css";

type Language = "vi" | "en";
type Decision = "applied" | "declined" | "approvalUnavailable";
type Exchange = { id: number; query: string; response: AssistantResponse; decisions?: Record<string, Decision> };
const historyLimit = 12;
const inputLimit = 512;
const copy = {
  vi: {
    title: "Trợ lý Milan",
    subtitle: "Hỏi về thiết bị, xem bằng chứng và mở công cụ phù hợp.",
    prompt: "Bạn muốn kiểm tra điều gì?",
    placeholder: "Ví dụ: Kiểm tra RAM và pin",
    send: "Gửi yêu cầu",
    pending: "Đang xử lý yêu cầu…",
    loading: "Đang kiểm tra và nạp mô hình trên ổ D…",
    planning: "Đang lập hoặc xem lại kế hoạch…",
    modelOption: "Dùng mô hình cục bộ trong phiên này",
    modelPrivacy: "Milan nạp mô hình khi cần và giải phóng bộ nhớ sau khi không dùng.",
    stopModel: "Dừng mô hình",
    modelStatus: { unsupported: "Dùng quy tắc VI/EN trên thiết bị này.", missingRuntime: "Chưa có llama.cpp trên ổ D.", missingModel: "Chưa có Qwen trên ổ D.", lowMemory: "RAM khả dụng chưa đủ để nạp mô hình.", available: "Qwen sẵn sàng nạp khi cần.", running: "Qwen đang nằm trong bộ nhớ." },
    finished: "Bước đã xử lý",
    goal: "Mục tiêu",
    providers: { rules: "Quy tắc VI/EN", localModel: "Mô hình cục bộ", fallback: "Quy tắc dự phòng", context: "Ngữ cảnh cuộc trò chuyện" },
    notices: { modelUnavailable: "Milan chưa khởi động được mô hình tại chỗ.", inferenceFailed: "Lượt suy luận gặp lỗi hoặc hết thời gian.", lowMemory: "RAM khả dụng chưa đủ để nạp mô hình.", invalidPlan: "Kế hoạch không qua kiểm tra. Milan đã dừng.", limit: "Đã đến giới hạn thời gian hoặc số bước.", stopped: "Đã dừng các bước còn lại.", unsupported: "Các công cụ hiện có chưa đáp ứng được yêu cầu này." },
    history: "Cuộc trò chuyện",
    clear: "Xóa cuộc trò chuyện",
    session: "Lịch sử chỉ giữ trong phiên này.",
    error: "Không đọc được kết quả. Hãy thử lại.",
    busy: "Milan vẫn đang xử lý yêu cầu trước. Hãy thử lại sau.",
    timeout: "Đã hết thời gian chờ. Bộ thu có thể vẫn đang xử lý.",
    limit: "Câu hỏi vượt quá 512 byte. Hãy rút gọn rồi thử lại.",
    suggestions: ["Kiểm tra thiết bị", "Tại sao máy chạy chậm?", "Kiểm tra RAM và pin", "Tìm tệp có khả năng trùng lặp", "Phân tích dữ liệu có thể tối ưu", "Mở báo cáo thiết bị"],
    status: { completed: "Đã đọc", partial: "Dữ liệu một phần", unavailable: "Chưa khả dụng", failed: "Không đọc được", unsupported: "Không hỗ trợ", requiresScope: "Cần chọn thư mục", blocked: "Bị chặn", requiresApproval: "Cần xác nhận", cancelled: "Đã dừng", requiresInput: "Bạn cần kiểm tra" },
    stop: "Dừng các bước tiếp theo", stopping: "Đã yêu cầu dừng sau bước hiện tại.",
    stopUnavailable: "Yêu cầu đã kết thúc hoặc chưa thể dừng. Đang chờ kết quả.",
    approve: "Xác nhận thay đổi", decline: "Bỏ qua", applied: "Đã áp dụng trong Milan.",
    declined: "Đã bỏ qua thay đổi.", approvalUnavailable: "Không thể áp dụng. Hãy gửi lại yêu cầu để nhận xác nhận mới.",
    approvalLabel: "Xác nhận riêng cho thao tác này",
    scope: "Phạm vi: chỉ Milan. Rủi ro thấp, có thể đổi lại trong ứng dụng.",
    destinations: { overview: "Mở tổng quan", resources: "Mở tài nguyên", battery: "Mở pin", storage: "Mở lưu trữ", applications: "Xem danh sách ứng dụng", optimization: "Mở tối ưu hóa" },
  },
  en: {
    title: "Milan Assistant",
    subtitle: "Ask about your device, review the evidence and open the relevant tool.",
    prompt: "What would you like to check?",
    placeholder: "Example: Check memory and battery",
    send: "Send request",
    pending: "Processing your request…",
    loading: "Checking and loading the model from drive D…",
    planning: "Planning or reviewing the next steps…",
    modelOption: "Use the local model for this session",
    modelPrivacy: "Milan loads the model on demand and releases memory when idle.",
    stopModel: "Stop model",
    modelStatus: { unsupported: "This device uses VI/EN rules.", missingRuntime: "llama.cpp is missing on drive D.", missingModel: "Qwen is missing on drive D.", lowMemory: "Available memory is too low to load the model.", available: "Qwen is available to load on demand.", running: "Qwen is loaded in memory." },
    finished: "Steps processed",
    goal: "Goal",
    providers: { rules: "VI/EN rules", localModel: "Local model", fallback: "Fallback rules", context: "Recent conversation context" },
    notices: { modelUnavailable: "Milan could not start the local model.", inferenceFailed: "Inference failed or timed out.", lowMemory: "Available memory is too low to load the model.", invalidPlan: "Milan stopped when the plan failed validation.", limit: "The time or step limit was reached.", stopped: "The remaining steps were stopped.", unsupported: "The available tools cannot satisfy this request." },
    history: "Conversation",
    clear: "Clear conversation",
    session: "History stays in this session.",
    error: "Milan could not read the result. Try again.",
    busy: "Milan is still processing the previous request. Try again shortly.",
    timeout: "The wait timed out. The collector may still be working.",
    limit: "The request is over 512 bytes. Shorten it and try again.",
    suggestions: ["Check my device", "Why is my device slow?", "Check memory and battery", "Find potential duplicates", "Review optimization", "Open device report"],
    status: { completed: "Read", partial: "Partial evidence", unavailable: "Unavailable", failed: "Read failed", unsupported: "Unsupported", requiresScope: "Choose a folder", blocked: "Blocked", requiresApproval: "Confirm change", cancelled: "Cancelled", requiresInput: "Your review is needed" },
    stop: "Stop remaining steps", stopping: "Stop requested after the current step.",
    stopUnavailable: "This request has finished or cannot stop yet. Waiting for the result.",
    approve: "Confirm change", decline: "Skip", applied: "Applied in Milan.",
    declined: "Change skipped.", approvalUnavailable: "This change could not be applied. Send the request again for a new confirmation.",
    approvalLabel: "Confirmation for this action",
    scope: "Scope: Milan only. Low risk and reversible in the app.",
    destinations: { overview: "Open overview", resources: "Open resources", battery: "Open battery", storage: "Open storage", applications: "View the app list", optimization: "Open optimization" },
  },
} satisfies Record<Language, {
  title: string; subtitle: string; prompt: string; placeholder: string; send: string; pending: string;
  planning: string; loading: string; modelOption: string; modelPrivacy: string; stopModel: string; finished: string; goal: string;
  modelStatus: Record<AssistantModelStatus, string>;
  providers: Record<AssistantProvider, string>; notices: Record<AssistantNotice, string>;
  history: string; clear: string; session: string; error: string; busy: string; timeout: string; limit: string;
  stop: string; stopping: string; stopUnavailable: string; approve: string; decline: string;
  approvalLabel: string; scope: string; applied: string; declined: string; approvalUnavailable: string;
  suggestions: string[]; status: Record<AssistantStepStatus, string>; destinations: Record<AssistantDestination, string>;
}>;

export function appendExchange(history: Exchange[], exchange: Exchange): Exchange[] {
  return [exchange, ...history].slice(0, historyLimit);
}

export function assistantInputFits(query: string): boolean {
  return new TextEncoder().encode(query.trim()).length <= inputLimit;
}

export function assistantOutcome(response: AssistantResponse): ActivityOutcome {
  const statuses = response.steps.map(step => step.status);
  if (statuses.includes("cancelled") || response.agent?.notice === "stopped") return "cancelled";
  if (response.agent?.notice === "invalidPlan") return statuses.includes("completed") ? "partial" : "blocked";
  if (response.agent?.notice === "limit" || response.agent?.notice === "unsupported"
    || (response.agent?.notice === "inferenceFailed" && response.agent.provider === "localModel")) {
    return statuses.some(status => status === "completed" || status === "partial") ? "partial" : "unavailable";
  }
  if (response.disposition === "blocked" || statuses.includes("blocked")) return "blocked";
  if (response.disposition === "clarification" || statuses.some(status =>
    status === "requiresScope" || status === "requiresApproval" || status === "requiresInput")) return "needsReview";
  if (statuses.includes("partial")) return "partial";
  if (statuses.includes("completed")) return statuses.every(status => status === "completed") ? "completed" : "partial";
  return "unavailable";
}

export default function AssistantView({ active, language, onNavigate, onApply, onActivity }: {
  active: boolean;
  language: Language;
  onNavigate: (view: AssistantDestination, actionId: string) => void;
  onApply: (change: LocalChange) => boolean;
  onActivity: (action: ActivityAction, outcome: ActivityOutcome) => void;
}) {
  const t = copy[language];
  const [query, setQuery] = useState("");
  const [history, setHistory] = useState<Exchange[]>([]);
  const [waiting, setWaiting] = useState(false);
  const [modelStatus, setModelStatus] = useState<AssistantModelStatus | null>(null);
  const [useModel, setUseModel] = useState(false);
  const [progress, setProgress] = useState<AssistantProgress["progress"] | null>(null);
  const [clearing, setClearing] = useState(false);
  const [error, setError] = useState<"error" | "busy" | "timeout" | null>(null);
  const [stopState, setStopState] = useState<"stopping" | "stopUnavailable" | null>(null);
  const [approving, setApproving] = useState<string | null>(null);
  const inFlight = useRef(false);
  const approvalInFlight = useRef(false);
  const requestId = useRef<string | null>(null);
  const alive = useRef(false);
  const nextId = useRef(0);
  const input = useRef<HTMLInputElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const fits = assistantInputFits(query);
  const canUseModel = modelStatus === "available" || modelStatus === "running";

  useEffect(() => {
    alive.current = true;
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void listen<AssistantProgress>("milan-assistant-progress", ({ payload }) => {
      if (!disposed && payload.requestId === requestId.current) setProgress(payload.progress);
    }).then(stopListening => {
      if (disposed) stopListening();
      else unlisten = stopListening;
    }).catch(() => {});
    return () => {
      disposed = true;
      unlisten?.();
      alive.current = false;
      const current = requestId.current;
      if (current) void cancelAssistantRequest(current).catch(() => false);
    };
  }, []);
  useEffect(() => {
    if (active) heading.current?.focus();
  }, [active]);
  useEffect(() => {
    if (!active) return;
    let disposed = false;
    const refresh = () => void getAssistantModelStatus().then(status => {
      if (!disposed) setModelStatus(status);
    }).catch(() => {});
    refresh();
    const id = window.setInterval(refresh, 3500);
    return () => { disposed = true; window.clearInterval(id); };
  }, [active, waiting]);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const submitted = query.trim();
    if (!submitted || !fits || inFlight.current || approvalInFlight.current || clearing) return;
    inFlight.current = true;
    const idForRequest = crypto.randomUUID();
    requestId.current = idForRequest;
    const id = ++nextId.current;
    setWaiting(true);
    setError(null);
    setStopState(null);
    setProgress(null);
    try {
      const response = await withTimeout(askDeviceAssistant({ query: submitted, language }, idForRequest, useModel), useModel ? 55_000 : 15_000, "assistant_timeout");
      if (!alive.current) return;
      setHistory(current => appendExchange(current, { id, query: submitted, response }));
      onActivity("assistant", assistantOutcome(response));
      setQuery(current => current.trim() === submitted ? "" : current);
    } catch (reason) {
      if (reason instanceof Error && reason.message === "assistant_timeout") {
        void cancelAssistantRequest(idForRequest).catch(() => false);
      }
      if (alive.current) setError(reason === "assistant_busy" ? "busy" :
        reason instanceof Error && reason.message === "assistant_timeout" ? "timeout" : "error");
      if (alive.current) onActivity("assistant", "unavailable");
    } finally {
      inFlight.current = false;
      requestId.current = null;
      if (alive.current) setWaiting(false);
    }
  }

  async function unloadModel() {
    try {
      await withTimeout(stopAssistantModel(), 3000);
      if (alive.current) setModelStatus(await getAssistantModelStatus());
    } catch {
      if (alive.current) setError("error");
    }
  }

  async function stop() {
    const current = requestId.current;
    if (!current) return;
    const accepted = await cancelAssistantRequest(current).catch(() => false);
    if (alive.current && requestId.current === current) setStopState(accepted ? "stopping" : "stopUnavailable");
  }

  async function decide(exchangeId: number, preview: LocalPreview, accept: boolean) {
    if (approvalInFlight.current) return;
    approvalInFlight.current = true;
    setApproving(preview.id);
    let decision: Decision = "approvalUnavailable";
    try {
      const change = await withTimeout(confirmMilanAction(preview.id, accept), 5_000);
      if (alive.current) {
        if (!accept && change === null) decision = "declined";
        if (accept && change === preview.change && onApply(change)) decision = "applied";
      }
    } catch {
      decision = "approvalUnavailable";
    } finally {
      approvalInFlight.current = false;
      if (alive.current) {
        const action = preview.change.startsWith("theme") ? "appearance"
          : preview.change.startsWith("language") ? "language" : "monitoring";
        onActivity(action, decision === "approvalUnavailable" ? "unavailable" : decision);
        setHistory(current => current.map(entry => entry.id === exchangeId ? {
          ...entry, decisions: { ...entry.decisions, [preview.id]: decision },
        } : entry));
        setApproving(null);
      }
    }
  }

  async function clearConversation() {
    if (inFlight.current || approvalInFlight.current || clearing) return;
    setClearing(true);
    setError(null);
    try {
      await withTimeout(clearAssistantContext(), 5_000);
      if (alive.current) {
        setHistory([]);
        input.current?.focus();
      }
    } catch (reason) {
      if (alive.current) setError(reason === "assistant_busy" ? "busy" : "error");
    } finally {
      if (alive.current) setClearing(false);
    }
  }

  return <section className="assistant-page" hidden={!active} aria-labelledby="milan-assistant-title">
    <header className="assistant-heading">
      <h1 id="milan-assistant-title" ref={heading} tabIndex={-1}>{t.title}</h1>
      <p>{t.subtitle}</p>
    </header>
    <form className="panel assistant-composer" onSubmit={submit} aria-busy={waiting}>
      <label htmlFor="assistant-query">{t.prompt}</label>
      <div className="assistant-field">
        <input ref={input} id="assistant-query" value={query} maxLength={inputLimit}
          placeholder={t.placeholder} aria-invalid={!fits} aria-describedby={!fits ? "assistant-limit" : undefined}
          onChange={event => setQuery(event.target.value)} />
        <button type="submit" disabled={clearing || waiting || approving !== null || !query.trim() || !fits}>{t.send}</button>
      </div>
      {!fits && <p id="assistant-limit" className="muted">{t.limit}</p>}
      {modelStatus && <div className="assistant-model">
        {canUseModel && <label><input type="checkbox" checked={useModel} disabled={waiting} onChange={event => {
          setUseModel(event.target.checked);
          if (!event.target.checked && modelStatus === "running") void unloadModel();
        }} />{t.modelOption}</label>}
        <small>{t.modelStatus[modelStatus]}{canUseModel && <> {t.modelPrivacy}</>}</small>
        {modelStatus === "running" && !waiting && <button type="button" onClick={() => void unloadModel()}>{t.stopModel}</button>}
      </div>}
      <div className="assistant-suggestions">
        {t.suggestions.map(suggestion => <button key={suggestion} type="button" onClick={() => {
          setQuery(suggestion);
          input.current?.focus();
        }}>{suggestion}</button>)}
      </div>
    </form>
    {waiting && <div className="notice assistant-waiting">
      <span role="status">{stopState ? t[stopState] : progress?.title ?? (progress?.stage === "planning" ? t.planning : progress?.stage === "loading" ? t.loading : t.pending)}
        {progress && <small> · {t.finished} {progress.completed}</small>}</span>
      <button type="button" disabled={stopState !== null} onClick={() => void stop()}>{t.stop}</button>
    </div>}
    {error && <p className="notice error" role="alert">{t[error]}</p>}
    <div className="assistant-history-heading">
      <div><h2>{t.history}</h2><small>{t.session}</small></div>
      <button type="button" disabled={clearing || waiting || approving !== null} onClick={() => void clearConversation()}>{t.clear}</button>
    </div>
    <ol className="assistant-history" aria-live="polite" aria-relevant="additions">
      {history.map(({ id, query: asked, response, decisions }) => <li key={id}>
        <p className="assistant-question" dir="auto">{asked}</p>
        <article className="panel assistant-answer">
          <h3>{response.title}</h3>
          {response.agent && <p>{t.providers[response.agent.provider]}{response.agent.goal && <> · {t.goal} {response.agent.goal}</>}</p>}
          <p>{response.explanation}</p>
          {response.agent?.notice && <p role="status">{t.notices[response.agent.notice]}</p>}
          <ol className="assistant-steps">
            {response.steps.map((step, index) => <li key={`${step.actionId}-${index}`}>
              <div className="assistant-step-heading">
                <h4>{step.title}</h4>
                <span className="assistant-step-status" data-status={step.status}>{!step.preview || !decisions?.[step.preview.id] ? t.status[step.status] : t[decisions[step.preview.id]]}</span>
              </div>
              {step.collectedAtMs !== null && <time dateTime={new Date(step.collectedAtMs).toISOString()}>
                {new Date(step.collectedAtMs).toLocaleString(language)}
              </time>}
              <ul>{step.evidence.map((item, index) => <li key={index} dir="auto">{item}</li>)}</ul>
              {step.nativePreview && <div className="assistant-approval">
                <strong>{step.nativePreview.target}</strong>
                <p>{step.nativePreview.effect}</p>
              </div>}
              {step.preview && !decisions?.[step.preview.id] && <fieldset className="assistant-approval" disabled={approving !== null}>
                <legend>{t.approvalLabel}</legend>
                <p>{t.scope}</p>
                <button type="button" onClick={() => void decide(id, step.preview!, true)}>{t.approve}</button>
                <button type="button" onClick={() => void decide(id, step.preview!, false)}>{t.decline}</button>
              </fieldset>}
              {step.relatedView && <button type="button" onClick={() => {
                if (step.relatedView) onNavigate(step.relatedView, step.actionId);
              }}>{t.destinations[step.relatedView]}</button>}
            </li>)}
          </ol>
        </article>
      </li>)}
    </ol>
  </section>;
}
