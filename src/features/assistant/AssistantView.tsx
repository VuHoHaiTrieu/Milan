import { useEffect, useRef, useState, type FormEvent } from "react";
import { withTimeout } from "../../app/asyncRequest";
import { askDeviceAssistant, type AssistantDestination, type AssistantResponse, type AssistantStepStatus } from "../../app/device";
import "./assistant.css";

type Language = "vi" | "en";
type Exchange = { id: number; query: string; response: AssistantResponse };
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
    history: "Cuộc trò chuyện",
    clear: "Xóa cuộc trò chuyện",
    session: "Lịch sử chỉ giữ trong phiên này.",
    error: "Không đọc được kết quả. Hãy thử lại.",
    busy: "Milan vẫn đang xử lý yêu cầu trước. Hãy thử lại sau.",
    timeout: "Đã hết thời gian chờ. Bộ thu có thể vẫn đang xử lý.",
    limit: "Câu hỏi vượt quá 512 byte. Hãy rút gọn rồi thử lại.",
    suggestions: ["Kiểm tra thiết bị", "Tại sao máy chạy chậm?", "Kiểm tra RAM và pin", "Tìm tệp có khả năng trùng lặp", "Phân tích dữ liệu có thể tối ưu", "Mở báo cáo thiết bị"],
    status: { completed: "Đã đọc", partial: "Dữ liệu một phần", unavailable: "Chưa khả dụng", failed: "Không đọc được", unsupported: "Không hỗ trợ", requiresScope: "Cần chọn thư mục", blocked: "Bị chặn" },
    destinations: { overview: "Mở tổng quan", resources: "Mở tài nguyên", battery: "Mở pin", storage: "Mở lưu trữ", applications: "Mở ứng dụng", optimization: "Mở tối ưu hóa" },
  },
  en: {
    title: "Milan Assistant",
    subtitle: "Ask about your device, review the evidence and open the relevant tool.",
    prompt: "What would you like to check?",
    placeholder: "Example: Check memory and battery",
    send: "Send request",
    pending: "Processing your request…",
    history: "Conversation",
    clear: "Clear conversation",
    session: "History stays in this session.",
    error: "Milan could not read the result. Try again.",
    busy: "Milan is still processing the previous request. Try again shortly.",
    timeout: "The wait timed out. The collector may still be working.",
    limit: "The request is over 512 bytes. Shorten it and try again.",
    suggestions: ["Check my device", "Why is my device slow?", "Check memory and battery", "Find potential duplicates", "Review optimization", "Open device report"],
    status: { completed: "Read", partial: "Partial evidence", unavailable: "Unavailable", failed: "Read failed", unsupported: "Unsupported", requiresScope: "Choose a folder", blocked: "Blocked" },
    destinations: { overview: "Open overview", resources: "Open resources", battery: "Open battery", storage: "Open storage", applications: "Open applications", optimization: "Open optimization" },
  },
} satisfies Record<Language, {
  title: string; subtitle: string; prompt: string; placeholder: string; send: string; pending: string;
  history: string; clear: string; session: string; error: string; busy: string; timeout: string; limit: string;
  suggestions: string[]; status: Record<AssistantStepStatus, string>; destinations: Record<AssistantDestination, string>;
}>;

export function appendExchange(history: Exchange[], exchange: Exchange): Exchange[] {
  return [exchange, ...history].slice(0, historyLimit);
}

export function assistantInputFits(query: string): boolean {
  return new TextEncoder().encode(query.trim()).length <= inputLimit;
}

export default function AssistantView({ active, language, onNavigate }: {
  active: boolean;
  language: Language;
  onNavigate: (view: AssistantDestination, actionId: string) => void;
}) {
  const t = copy[language];
  const [query, setQuery] = useState("");
  const [history, setHistory] = useState<Exchange[]>([]);
  const [waiting, setWaiting] = useState(false);
  const [error, setError] = useState<"error" | "busy" | "timeout" | null>(null);
  const inFlight = useRef(false);
  const alive = useRef(false);
  const nextId = useRef(0);
  const input = useRef<HTMLInputElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const fits = assistantInputFits(query);

  useEffect(() => {
    alive.current = true;
    return () => { alive.current = false; };
  }, []);
  useEffect(() => {
    if (active) heading.current?.focus();
  }, [active]);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const submitted = query.trim();
    if (!submitted || !fits || inFlight.current) return;
    inFlight.current = true;
    const id = ++nextId.current;
    setWaiting(true);
    setError(null);
    try {
      const response = await withTimeout(askDeviceAssistant({ query: submitted, language }), 15_000, "assistant_timeout");
      if (!alive.current) return;
      setHistory(current => appendExchange(current, { id, query: submitted, response }));
      setQuery(current => current.trim() === submitted ? "" : current);
    } catch (reason) {
      if (alive.current) setError(reason === "assistant_busy" ? "busy" :
        reason instanceof Error && reason.message === "assistant_timeout" ? "timeout" : "error");
    } finally {
      inFlight.current = false;
      if (alive.current) setWaiting(false);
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
        <button type="submit" disabled={waiting || !query.trim() || !fits}>{t.send}</button>
      </div>
      {!fits && <p id="assistant-limit" className="muted">{t.limit}</p>}
      <div className="assistant-suggestions">
        {t.suggestions.map(suggestion => <button key={suggestion} type="button" onClick={() => {
          setQuery(suggestion);
          input.current?.focus();
        }}>{suggestion}</button>)}
      </div>
    </form>
    {waiting && <p className="notice" role="status">{t.pending}</p>}
    {error && <p className="notice error" role="alert">{t[error]}</p>}
    <div className="assistant-history-heading">
      <div><h2>{t.history}</h2><small>{t.session}</small></div>
      <button type="button" disabled={waiting || history.length === 0} onClick={() => {
        input.current?.focus();
        setHistory([]);
      }}>{t.clear}</button>
    </div>
    <ol className="assistant-history" aria-live="polite" aria-relevant="additions">
      {history.map(({ id, query: asked, response }) => <li key={id}>
        <p className="assistant-question" dir="auto">{asked}</p>
        <article className="panel assistant-answer">
          <h3>{response.title}</h3>
          <p>{response.explanation}</p>
          <ol className="assistant-steps">
            {response.steps.map(step => <li key={step.actionId}>
              <div className="assistant-step-heading">
                <h4>{step.title}</h4>
                <span className="assistant-step-status" data-status={step.status}>{t.status[step.status]}</span>
              </div>
              {step.collectedAtMs !== null && <time dateTime={new Date(step.collectedAtMs).toISOString()}>
                {new Date(step.collectedAtMs).toLocaleString(language)}
              </time>}
              <ul>{step.evidence.map((item, index) => <li key={index} dir="auto">{item}</li>)}</ul>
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
