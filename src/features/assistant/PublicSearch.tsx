import { useRef, useState, type FormEvent } from "react";
import { cancelAssistantRequest, searchPublicEncyclopedia, type PublicSearchResults } from "../../app/device";
import { withTimeout } from "../../app/asyncRequest";
import { Button } from "../../components/atlas";

export default function PublicSearch({ language, disabled }: { language: "vi" | "en"; disabled: boolean }) {
  const vi = language === "vi";
  const [query, setQuery] = useState("");
  const [busy, setBusy] = useState(false);
  const [stopping, setStopping] = useState(false);
  const [result, setResult] = useState<PublicSearchResults | null>(null);
  const [error, setError] = useState<string | null>(null);
  const active = useRef<string | null>(null);
  const limit = new TextEncoder().encode(query.trim()).length > 192;
  const suspectedPrivate = /[@/:\\\p{Cc}]/u.test(query.trim());
  const host = vi ? "vi.wikipedia.org" : "en.wikipedia.org";

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const text = query.trim();
    if (disabled || active.current || !text || limit || suspectedPrivate) return;
    const request = crypto.randomUUID();
    active.current = request;
    setBusy(true);
    setError(null);
    setResult(null);
    try {
      setResult(await withTimeout(searchPublicEncyclopedia(text, language, request), 18_000, "search_unavailable"));
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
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
    : error === "search_unsupported" ? (vi ? "Tra cứu Wikipedia hiện hỗ trợ Windows." : "Wikipedia search currently supports Windows.")
    : error === "assistant_busy" ? (vi ? "Milan đang xử lý yêu cầu khác." : "Milan is working on another request.")
    : vi ? "Không thể lấy kết quả. Hãy kiểm tra kết nối và thử lại." : "Could not get results. Check your connection and retry.";

  return <details className="assistant-disclosure assistant-public-search atlas-card">
    <summary>{vi ? "Tra cứu Wikipedia" : "Search Wikipedia"}</summary>
    <form onSubmit={submit} aria-busy={busy}>
      <label htmlFor="milan-public-query">{vi ? "Chủ đề công khai" : "Public topic"}</label>
      <input id="milan-public-query" value={query} onChange={event => setQuery(event.target.value)} maxLength={192}
        disabled={busy} aria-describedby="milan-public-disclosure" aria-invalid={limit || suspectedPrivate} />
      <p className="muted" id="milan-public-disclosure">{vi
        ? `Chỉ gửi nội dung của ô này đến ${host}. Hãy dùng chủ đề công khai và tránh thông tin cá nhân.`
        : `Only this field is sent to ${host}. Use a public topic and leave out personal information.`}</p>
      {(limit || suspectedPrivate) && <p role="status">{vi ? "Nhập chủ đề tối đa 192 byte, tránh địa chỉ, đường dẫn và email." : "Use up to 192 bytes and omit addresses, paths, and email."}</p>}
      <Button type="submit" disabled={disabled || busy || !query.trim() || limit || suspectedPrivate}>{vi ? "Gửi truy vấn và tìm" : "Send query and search"}</Button>{" "}
      {busy && <Button type="button" disabled={stopping} onClick={() => void stop()}>{vi ? "Dừng tra cứu" : "Stop search"}</Button>}
    </form>
    {busy && <p role="status">{vi ? "Đang tra cứu…" : "Searching…"}</p>}
    {error && <p role="status">{message}</p>}
    {result && <section aria-live="polite">
      <p>{result.sources.length === 0 ? (vi ? "Không tìm thấy bài viết." : "No articles found.") :
        `${vi ? "Truy xuất lúc" : "Retrieved at"} ${new Date(result.retrievedAtMs).toLocaleString(language)}`}</p>
      <ol>{result.sources.map(source => <li key={source.url}>
        <strong dir="auto">{source.title}</strong>
        {source.excerpt && <p dir="auto">{source.excerpt}</p>}
        <small dir="ltr">{source.url}</small>
      </li>)}</ol>
    </section>}
  </details>;
}
