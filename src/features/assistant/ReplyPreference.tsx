import { useState } from "react";
import { Button } from "../../components/atlas";
import type { AssistantReplyStyle } from "../../app/device";
import { writeReplyPreference } from "./replyPreferenceStorage";

export default function ReplyPreference({ language, style, disabled, onChange }: {
  language: "vi" | "en";
  style: AssistantReplyStyle | null;
  disabled: boolean;
  onChange: (style: AssistantReplyStyle | null) => void;
}) {
  const vi = language === "vi";
  const [draft, setDraft] = useState<AssistantReplyStyle | "">(style ?? "");
  const [error, setError] = useState(false);
  const brief = vi ? "Ngắn gọn" : "Brief";
  const detailed = vi ? "Chi tiết" : "Detailed";

  function save(next: AssistantReplyStyle | null) {
    try {
      writeReplyPreference(window.localStorage, next);
      onChange(next);
      setDraft(next ?? "");
      setError(false);
    } catch {
      setError(true);
    }
  }

  return <div className="assistant-reply-preference">
    <label htmlFor="assistant-reply-style">{vi ? "Cách Milan trả lời" : "Reply style"}
      <select id="assistant-reply-style" value={draft} disabled={disabled} onChange={event => {
        const value = event.target.value;
        if (value === "brief" || value === "detailed" || value === "") setDraft(value);
      }}>
        <option value="">{vi ? "Mặc định" : "Default"}</option>
        <option value="brief">{brief}</option>
        <option value="detailed">{detailed}</option>
      </select>
    </label>
    <Button disabled={disabled || (draft || null) === style} onClick={() => save(draft || null)}>{vi ? "Lưu sở thích" : "Save preference"}</Button>
    {style && <Button disabled={disabled} onClick={() => save(null)}>{vi ? "Xóa sở thích" : "Clear preference"}</Button>}
    <small role="status">{error ? (vi ? "Milan không ghi được sở thích." : "Milan could not save the preference.")
      : style ? `${vi ? "Đã lưu trên thiết bị" : "Saved on this device"} · ${style === "brief" ? brief : detailed}`
      : (vi ? "Dùng cách trả lời mặc định." : "Using the default reply style.")}</small>
  </div>;
}
