import { useRef, useState, type FormEvent } from "react";
import { cancelAssistantRequest, searchPublicEncyclopedia, type PublicSearchProvider, type PublicSearchResults } from "../../app/device";
import { withTimeout } from "../../app/asyncRequest";
import { Button } from "../../components/atlas";

export default function PublicSearch({ language, disabled }: { language: "vi" | "en"; disabled: boolean }) {
  const vi = language === "vi";
  const [query, setQuery] = useState("");
  const [provider, setProvider] = useState<PublicSearchProvider>("wikipedia");
  const [busy, setBusy] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [result, setResult] = useState<PublicSearchResults | null>(null);
  const [error, setError] = useState<string | null>(null);
  const active = useRef<string | null>(null);
  const limit = new TextEncoder().encode(query.trim()).length > 192;
  const direct = provider === "rfcEditor";
  const invalidInput = direct ? !/^https:\/\/www\.rfc-editor\.org\/rfc\/rfc[1-9][0-9]{0,4}\.txt$/.test(query.trim())
    : /[@/:\\\p{Cc}]/u.test(query.trim());
  const wikipediaHost = vi ? "vi.wikipedia.org" : "en.wikipedia.org";
  const host = { wikipedia: wikipediaHost, crossref: "api.crossref.org", rfcEditor: "www.rfc-editor.org", compare: `${wikipediaHost} + api.crossref.org`, brave: "api.search.brave.com" }[provider];

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const text = query.trim();
    if (disabled || active.current || !text || limit || invalidInput) return;
    const request = crypto.randomUUID();
    active.current = request;
    setBusy(true);
    setError(null);
    setResult(null);
    try {
      setResult(await withTimeout(searchPublicEncyclopedia(text, language, request, provider), provider === "compare" ? 28_000 : 18_000, "search_timeout"));
    } catch (reason) {
      const code = reason instanceof Error ? reason.message : String(reason);
      if (code === "search_timeout") void cancelAssistantRequest(request).catch(() => false);
      setError(code);
    } finally {
      active.current = null;
      setBusy(false);
      setStopping(false);
    }
  }

  async function stop() {
    if (!active.current || stopping) return;
    setStopping(true);
    try {
      const accepted = await withTimeout(cancelAssistantRequest(active.current), 3_000);
      if (!accepted) setStopping(false);
    } catch {
      setStopping(false);
    }
  }

  const message = error === "search_stopped" ? (vi ? "Đã dừng tra cứu." : "Search stopped.")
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
      <select id="milan-public-provider" value={provider} disabled={busy} onChange={event => {
        const value = event.target.value;
        if (value === "wikipedia" || value === "crossref" || value === "rfcEditor" || value === "compare" || value === "brave") {
          if (direct !== (value === "rfcEditor")) setQuery("");
          setProvider(value);
          setError(null);
          setResult(null);
        }
      }}>
        <option value="wikipedia">Wikipedia</option>
        <option value="crossref">{vi ? "Ấn phẩm khoa học · Crossref" : "Scholarly publications · Crossref"}</option>
        <option value="compare">Wikipedia + Crossref</option>
        <option value="brave">{vi ? "Tìm web · Brave Search (cần cấu hình)" : "Web search · Brave Search (configuration required)"}</option>
        <option value="rfcEditor">{vi ? "Đọc tài liệu kỹ thuật RFC" : "Read an RFC technical document"}</option>
      </select>
      <label htmlFor="milan-public-query">{direct ? (vi ? "Địa chỉ RFC dạng văn bản" : "Plain-text RFC address") : vi ? "Chủ đề công khai" : "Public topic"}</label>
      <input id="milan-public-query" value={query} onChange={event => setQuery(event.target.value)} maxLength={192}
        placeholder={direct ? "https://www.rfc-editor.org/rfc/rfc9110.txt" : undefined}
        disabled={busy} aria-describedby="milan-public-disclosure" aria-invalid={!!query.trim() && (limit || invalidInput)} />
      <p className="muted" id="milan-public-disclosure">{direct ? (vi ? "Milan đọc phần tóm tắt từ tài liệu văn bản của RFC Editor." : "Milan reads the abstract from a plain-text RFC Editor document.") : vi
        ? `Chỉ gửi nội dung của ô này đến ${host}. Hãy dùng chủ đề công khai và tránh thông tin cá nhân.`
        : `Only this field is sent to ${host}. Use a public topic and leave out personal information.`}</p>
      {provider === "brave" && <p className="muted">{vi ? "Mỗi lần gửi dùng một lượt truy vấn trong gói Brave đã cấu hình." : "Each submission uses one request from the configured Brave plan."}</p>}
      {query.trim() && (limit || invalidInput) && <p role="status">{direct
        ? (vi ? "Nhập địa chỉ .txt của RFC Editor như ví dụ phía trên." : "Enter an RFC Editor .txt address as shown above.")
        : vi ? "Nhập chủ đề tối đa 192 byte, tránh địa chỉ, đường dẫn và email." : "Use up to 192 bytes and omit addresses, paths, and email."}</p>}
      <Button type="submit" disabled={disabled || busy || !query.trim() || limit || invalidInput}>{direct ? (vi ? "Đọc phần tóm tắt" : "Read abstract") : vi ? "Gửi truy vấn và tìm" : "Send query and search"}</Button>{" "}
      {busy && <Button type="button" disabled={stopping} onClick={() => void stop()}>{vi ? "Dừng tra cứu" : "Stop search"}</Button>}
    </form>
    {busy && <p role="status">{vi ? "Đang tra cứu…" : "Searching…"}</p>}
    {error && <p role="status">{message}</p>}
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
