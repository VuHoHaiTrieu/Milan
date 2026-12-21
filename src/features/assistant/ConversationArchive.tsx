import { useState } from "react";
import { Button } from "../../components/atlas";
import AssistantChatText from "./AssistantChatText";
import { archiveLimit, readArchive, validArchiveTitle, writeArchive, type ArchivedChat, type ArchivedTurn } from "./archiveStorage";

export default function ConversationArchive({ language, turns, disabled, activeId, onSaved, onResume, onNew }: {
  language: "vi" | "en";
  turns: ArchivedTurn[];
  disabled: boolean;
  activeId: string | null;
  onSaved: (id: string) => void;
  onResume: (chat: ArchivedChat) => void;
  onNew: () => void;
}) {
  const vi = language === "vi";
  const [chats, setChats] = useState<ArchivedChat[]>([]);
  const [message, setMessage] = useState<"saved" | "deleted" | "error" | "duplicate" | "renamed" | "full" | null>(null);
  const [query, setQuery] = useState("");
  const [rename, setRename] = useState<{ id: string; title: string } | null>(null);
  const active = chats.find(chat => chat.id === activeId);
  const needle = query.trim().normalize("NFC").toLocaleLowerCase(language);
  const visible = chats.filter(chat => !needle || [chat.title, ...chat.turns.flatMap(turn => [turn.question, turn.answer])]
    .some(text => text?.normalize("NFC").toLocaleLowerCase(language).includes(needle)));

  function update(transform: (items: ArchivedChat[]) => ArchivedChat[], success: "saved" | "deleted" | "renamed") {
    try {
      const current = readArchive(window.localStorage);
      const next = transform(current);
      if (next === current) {
        setMessage("duplicate");
        return false;
      }
      writeArchive(window.localStorage, next);
      setChats(next);
      setMessage(success);
      return true;
    } catch {
      setMessage("error");
      return false;
    }
  }

  function save() {
    if (disabled || !turns.length) return;
    let savedId: string | undefined;
    let full = false;
    const saved = update(items => {
      const current = items.find(chat => chat.id === activeId);
      if (!current && items.length >= archiveLimit) { full = true; return items; }
      if (!current && items.some(chat => JSON.stringify(chat.turns) === JSON.stringify(turns))) return items;
      savedId = current?.id ?? crypto.randomUUID();
      return [{ id: savedId, title: current?.title, savedAt: Date.now(), turns }, ...items.filter(chat => chat.id !== savedId)];
    }, "saved");
    if (saved && savedId) onSaved(savedId);
    if (full) setMessage("full");
  }

  return <details className="assistant-disclosure assistant-archive atlas-card" onToggle={event => {
    if (!event.currentTarget.open) return;
    try {
      setChats(readArchive(window.localStorage));
      setMessage(null);
    } catch { setMessage("error"); }
  }}>
    <summary>{vi ? "Hội thoại đã lưu" : "Saved conversations"}</summary>
    <p className="muted">{vi
      ? "Milan chỉ lưu văn bản khi bạn bấm lưu. Bạn có thể tiếp tục bản lưu trong vòng 30 ngày. Hãy tránh lưu nội dung nhạy cảm."
      : "Milan saves text when you choose Save. You can continue a saved chat within 30 days. Avoid saving sensitive content."}</p>
    <Button type="button" disabled={disabled || !turns.length || (!active && chats.length >= archiveLimit) || message === "error"} onClick={save}>
      {active ? (vi ? "Lưu cập nhật" : "Save changes") : vi ? "Lưu bản trò chuyện" : "Save chat copy"}
    </Button>
    {chats.length > 0 && <div className="assistant-archive-controls">
      <label htmlFor="assistant-saved-query">{vi ? "Tìm hội thoại" : "Find a conversation"}</label>
      <input id="assistant-saved-query" value={query} maxLength={100} onChange={event => setQuery(event.target.value)} />
      <Button type="button" disabled={disabled} onClick={onNew}>{vi ? "Hội thoại mới" : "New conversation"}</Button>
    </div>}
    {chats.length >= archiveLimit && <p>{vi ? "Đã đủ 8 bản lưu. Xóa một bản để lưu tiếp." : "All 8 slots are in use. Delete a copy to save another."}</p>}
    {message && <p role="status">{{
      saved: vi ? "Đã lưu trên thiết bị." : "Saved on this device.",
      deleted: vi ? "Đã xóa bản lưu." : "Saved copy deleted.",
      duplicate: vi ? "Bản trò chuyện này đã được lưu." : "This chat copy is already saved.",
      renamed: vi ? "Đã đổi tên hội thoại." : "Conversation renamed.",
      full: vi ? "Đã đủ 8 bản lưu." : "All 8 slots are in use.",
      error: vi ? "Không thể truy cập hội thoại đã lưu." : "Saved conversations could not be accessed.",
    }[message]}</p>}
    {needle && !visible.length && <p role="status">{vi ? "Không tìm thấy hội thoại phù hợp." : "No matching conversations."}</p>}
    <ol>{visible.map(chat => <li key={chat.id}>
      <details>
        <summary>{`${new Date(chat.savedAt).toLocaleString(language)} · ${chat.title ?? chat.turns[0].question}`}</summary>
        {chat.turns.map(({ question, answer }, index) => <div key={index}>
          <p dir="auto"><strong>{question}</strong></p>
          <AssistantChatText text={answer} language={language} />
        </div>)}
        <div className="button-row">
          <Button type="button" data-conversation-action="resume" disabled={disabled || activeId === chat.id} onClick={() => onResume(chat)}>{vi ? "Tiếp tục hội thoại" : "Continue conversation"}</Button>
          <Button type="button" onClick={() => setRename({ id: chat.id, title: chat.title ?? chat.turns[0].question.slice(0, 80) })}>{vi ? "Đổi tên" : "Rename"}</Button>
          <Button type="button" data-conversation-action="delete" disabled={disabled} onClick={() => update(items => items.filter(item => item.id !== chat.id), "deleted")}>{vi ? "Xóa bản lưu này" : "Delete this copy"}</Button>
        </div>
        {rename?.id === chat.id && <form onSubmit={event => {
          event.preventDefault();
          const title = rename.title.trim();
          if (validArchiveTitle(title) && update(items => items.map(item => item.id === chat.id ? { ...item, title } : item), "renamed")) setRename(null);
        }}>
          <label htmlFor={`assistant-title-${chat.id}`}>{vi ? "Tên hội thoại" : "Conversation name"}</label>
          <input id={`assistant-title-${chat.id}`} value={rename.title} maxLength={80} onChange={event => setRename({ id: chat.id, title: event.target.value })} />
          <Button type="submit" disabled={!validArchiveTitle(rename.title.trim())}>{vi ? "Lưu tên" : "Save name"}</Button>
        </form>}
      </details>
    </li>)}</ol>
  </details>;
}
