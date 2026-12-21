export default function AssistantChatText({ text, language }: { text: string; language: "vi" | "en" }) {
  return <>
    <p className="assistant-chat-source">
      {language === "vi" ? "Lời đáp Chat chưa được đối chiếu với dữ liệu thiết bị." : "Chat text is unverified against device data."}
    </p>
    <p className="assistant-chat-text" dir="auto">{text}</p>
  </>;
}
