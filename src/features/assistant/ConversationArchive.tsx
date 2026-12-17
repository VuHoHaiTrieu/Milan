import { useState } from "react";
import { Button } from "../../components/atlas";
import { archiveLimit, readArchive, writeArchive, type ArchivedChat, type ArchivedTurn } from "./archiveStorage";

export default function ConversationArchive({ language, turns, disabled }: { language: "vi" | "en"; turns: ArchivedTurn[]; disabled: boolean }) {
  const vi = language === "vi";
  const [chats, setChats] = useState<ArchivedChat[]>([]);
  const [message, setMessage] = useState<"saved" | "deleted" | "error" | "duplicate" | null>(null);

  function update(transform: (items: ArchivedChat[]) => ArchivedChat[], success: "saved" | "deleted") {
    try {
      const current = readArchive(window.localStorage);
      const next = transform(current);
      if (next === current) {
        setMessage("duplicate");
        return;
      }
      writeArchive(window.localStorage, next);
      setChats(next);
      setMessage(success);
    } catch {
      setMessage("error");
    }
  }

  function save() {
    if (disabled || !turns.length || chats.length >= archiveLimit) return;
    update(items => items.some(chat => JSON.stringify(chat.turns) === JSON.stringify(turns)) ? items : [
      { id: crypto.randomUUID(), savedAt: Date.now(), turns }, ...items,
    ], "saved");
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
      ? "Milan chỉ lưu khi bạn bấm nút bên dưới. Bản lưu giữ câu hỏi và câu trả lời trò chuyện trên thiết bị trong tối đa 30 ngày, dùng để đọc lại. Hãy tránh lưu thông tin nhạy cảm."
      : "Milan saves only when you use the button below. Copies keep chat questions and answers on this device for up to 30 days for review. Avoid saving sensitive information."}</p>
    <Button type="button" disabled={disabled || !turns.length || chats.length >= archiveLimit || message === "error"} onClick={save}>
      {vi ? "Lưu bản trò chuyện" : "Save chat copy"}
    </Button>
    {chats.length >= archiveLimit && <p>{vi ? "Đã đủ 8 bản lưu. Xóa một bản để lưu tiếp." : "All 8 slots are in use. Delete a copy to save another."}</p>}
    {message && <p role="status">{{
      saved: vi ? "Đã lưu trên thiết bị." : "Saved on this device.",
      deleted: vi ? "Đã xóa bản lưu." : "Saved copy deleted.",
      duplicate: vi ? "Bản trò chuyện này đã được lưu." : "This chat copy is already saved.",
      error: vi ? "Không thể truy cập hội thoại đã lưu." : "Saved conversations could not be accessed.",
    }[message]}</p>}
    <ol>{chats.map(chat => <li key={chat.id}>
      <details>
        <summary>{`${new Date(chat.savedAt).toLocaleString(language)} · ${chat.turns[0].question}`}</summary>
        {chat.turns.map(({ question, answer }, index) => <div key={index}>
          <p dir="auto"><strong>{question}</strong></p>
          <p dir="auto" className="assistant-chat-text">{answer}</p>
        </div>)}
        <Button type="button" onClick={() => update(items => items.filter(item => item.id !== chat.id), "deleted")}>
          {vi ? "Xóa bản lưu này" : "Delete this copy"}
        </Button>
      </details>
    </li>)}</ol>
  </details>;
}
