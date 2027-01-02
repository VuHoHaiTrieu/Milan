import { useEffect, useLayoutEffect, useRef, useState, type FormEvent } from "react";
import { listen } from "@tauri-apps/api/event";
import { withTimeout } from "../../app/asyncRequest";
import type { ActivityAction, ActivityOutcome } from "../../app/activity";
import { AtlasIcon, Badge, Button, EmptyState, IconButton } from "../../components/atlas";
import { askDeviceAssistant, getAssistantModelCatalog, getAssistantModelStatus, stopAssistantModel, cancelAssistantRequest, clearAssistantContext, confirmMilanAction, type AssistantChatDelta, type AssistantDestination, type AssistantMode, type AssistantModelInstallation, type AssistantModelMode, type AssistantModelStatus, type AssistantNotice, type AssistantProgress, type AssistantProvider, type AssistantResponse, type AssistantStepStatus, type LocalChange, type LocalPreview } from "../../app/device";
import { confirmMilanTask, getMilanTimer, replayDeviceInspection, stopMilanExecution, type NativePlanner, type RfcDraft, type TaskPreview, type TimerSnapshot } from "../../app/device";
import { listAssistantWindows, saveRfcComparison, type DesktopChoices, type DocumentDraft, type FileSearchQuery } from "../../app/device";
import PublicSearch from "./PublicSearch";
import DocumentResearch from "./DocumentResearch";
import ReconcileWorkbooks from "./ReconcileWorkbooks";
import StorageReview from "./StorageReview";
import ConversationArchive from "./ConversationArchive";
import SavedInspection from "./SavedInspection";
import AssistantChatText from "./AssistantChatText";
import ApplicationWorkbookExport from "../applications/ApplicationWorkbookExport";
import type { ArchivedChat } from "./archiveStorage";
import ReplyPreference from "./ReplyPreference";
import { readReplyPreference } from "./replyPreferenceStorage";
import "./assistant.css";

type Language = "vi" | "en";
type Decision = "applied" | "declined" | "approvalUnavailable" | "nativeVerified" | "nativePartial" | "nativeStopped" | "nativeUnavailable" | "scratchpadOpen" | "hostVerified" | "hostReview" | "hostUnavailable" | "editorVerified" | "editorReview" | "editorUnavailable" | "launchVerified" | "launchPageUnverified" | "launchRequested" | "launchUnavailable" | "launchStopped";
type Exchange = { id: number; query: string; response: AssistantResponse; decisions?: Record<string, Decision>; taskFacts?: Record<string, string>; editorDrafts?: Record<string, string> };
function countdown(ms: number) {
  const seconds = Math.ceil(ms / 1000);
  const parts = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60, seconds % 60];
  return (parts[0] ? parts : parts.slice(1)).map(value => String(value).padStart(2, "0")).join(":");
}
const historyLimit = 12;
const inputLimit = 512;
const chatInputLimit = 1024;
function nativePlannerFact(planner: NativePlanner, vi: boolean) {
  if (planner.provider === "fallback") {
    return vi ? "Qwen chưa sẵn sàng. Milan dùng quy tắc cục bộ." : "Qwen was unavailable. Milan used local rules.";
  }
  if (planner.provider === "rules") return vi ? "Milan dùng quy tắc cục bộ." : "Milan used local rules.";
  const labels = vi
    ? { set_text: "Nhập văn bản", invoke: "Áp dụng", stop: "Dừng" }
    : { set_text: "Enter text", invoke: "Apply", stop: "Stop" };
  return [planner.model ?? "Qwen", ...planner.choices.map(choice => labels[choice])].join(" · ");
}
function nativeModelError(error: string | null, vi: boolean) {
  if (error === "model_choice_timed_out") return vi ? "Qwen hết thời gian chọn bước." : "Qwen took too long to choose a step.";
  if (error === "model_choice_invalid" || error === "model_choice_unavailable") {
    return vi ? "Không nhận được lựa chọn hợp lệ từ Qwen." : "Milan received no valid choice from Qwen.";
  }
  return "";
}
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
    providers: { rules: "Quy tắc VI/EN", localModel: "Mô hình cục bộ", fallback: "Quy tắc dự phòng", context: "Ngữ cảnh cuộc trò chuyện", chat: "Trò chuyện cục bộ" },
    notices: { modelUnavailable: "Milan chưa khởi động được mô hình tại chỗ.", inferenceFailed: "Lượt suy luận gặp lỗi hoặc hết thời gian.", lowMemory: "RAM khả dụng chưa đủ để nạp mô hình.", invalidPlan: "Kế hoạch không qua kiểm tra. Milan đã dừng.", limit: "Đã đến giới hạn thời gian hoặc số bước.", stopped: "Đã dừng các bước còn lại.", unsupported: "Các công cụ hiện có chưa đáp ứng được yêu cầu này.", languageUnverified: "Bản nháp chưa đạt yêu cầu tiếng Việt có dấu." },
    history: "Cuộc trò chuyện",
    clear: "Xóa cuộc trò chuyện",
    session: "Cuộc trò chuyện hiện tại giữ tạm trong phiên này.",
    error: "Không đọc được kết quả. Hãy thử lại.",
    busy: "Milan vẫn đang xử lý yêu cầu trước. Hãy thử lại sau.",
    timeout: "Đã hết thời gian chờ. Bộ thu có thể vẫn đang xử lý.",
    limit: "Câu hỏi vượt quá 512 byte. Hãy rút gọn rồi thử lại.",
    suggestions: ["Kiểm tra RAM và âm lượng", "Đặt bộ đếm giờ 5 phút", "Kiểm tra thiết bị", "Tìm tệp có khả năng trùng lặp"],
    status: { completed: "Đã đọc", partial: "Dữ liệu một phần", unavailable: "Chưa khả dụng", failed: "Không đọc được", unsupported: "Không hỗ trợ", requiresScope: "Cần chọn thư mục", blocked: "Bị chặn", requiresApproval: "Cần xác nhận", cancelled: "Đã dừng", requiresInput: "Bạn cần kiểm tra", skipped: "Đã bỏ qua theo điều kiện" },
    stop: "Dừng các bước tiếp theo", stopping: "Đã yêu cầu dừng sau bước hiện tại.",
    stopUnavailable: "Yêu cầu đã kết thúc hoặc chưa thể dừng. Đang chờ kết quả.",
    approve: "Xác nhận thay đổi", decline: "Bỏ qua", applied: "Đã áp dụng trong Milan.",
    declined: "Đã bỏ qua thay đổi.", approvalUnavailable: "Không thể áp dụng. Hãy gửi lại yêu cầu để nhận xác nhận mới.",
    approvalLabel: "Xác nhận riêng cho thao tác này",
    nativeVerified: "Đã đọc lại nội dung trong cửa sổ ghi chú.",
    nativePartial: "Cửa sổ đã mở. Milan chưa xác minh được nội dung cuối. Hãy kiểm tra cửa sổ ghi chú.",
    nativeStopped: "Đã dừng các bước còn lại. Hãy kiểm tra cửa sổ ghi chú nếu đã mở.",
    nativeUnavailable: "Chưa mở được cửa sổ ghi chú. Hãy đưa Milan lên tiền cảnh và thử lại.",
    scratchpadOpen: "Hãy đóng cửa sổ ghi chú hiện tại trước khi mở cửa sổ mới.",
    executingNative: "Đang thực hiện các bước đã duyệt.",
    hostVerified: "Đã xác minh kết quả thử.",
    hostReview: "Cần kiểm tra trạng thái sau lượt thử.",
    hostUnavailable: "Lượt thử đã dừng trước khi xác minh được hiệu lực.",
    editorVerified: "Đã đọc lại đúng nội dung trong tài liệu Notepad chưa lưu.",
    editorReview: "Hãy kiểm tra cửa sổ Notepad vừa mở.",
    editorUnavailable: "Không thể mở tài liệu Notepad mới.",
    launchVerified: "Đã xác minh cửa sổ ứng dụng.",
    launchPageUnverified: "Đã xác minh cửa sổ. Trang Âm thanh cần kiểm tra.",
    launchRequested: "Đã gửi yêu cầu mở. Hãy kiểm tra cửa sổ.",
    launchUnavailable: "Không xác minh được việc mở ứng dụng.",
    launchStopped: "Đã dừng trước khi mở ứng dụng.",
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
    providers: { rules: "VI/EN rules", localModel: "Local model", fallback: "Fallback rules", context: "Recent conversation context", chat: "Local chat" },
    notices: { modelUnavailable: "Milan could not start the local model.", inferenceFailed: "Inference failed or timed out.", lowMemory: "Available memory is too low to load the model.", invalidPlan: "Milan stopped when the plan failed validation.", limit: "The time or step limit was reached.", stopped: "The remaining steps were stopped.", unsupported: "The available tools cannot satisfy this request.", languageUnverified: "This draft did not meet the requested Vietnamese diacritics check." },
    history: "Conversation",
    clear: "Clear conversation",
    session: "The current chat stays in this session.",
    error: "Milan could not read the result. Try again.",
    busy: "Milan is still processing the previous request. Try again shortly.",
    timeout: "The wait timed out. The collector may still be working.",
    limit: "The request is over 512 bytes. Shorten it and try again.",
    suggestions: ["Check memory and volume", "Set a timer for 5 minutes", "Check my device", "Find potential duplicates"],
    status: { completed: "Read", partial: "Partial evidence", unavailable: "Unavailable", failed: "Read failed", unsupported: "Unsupported", requiresScope: "Choose a folder", blocked: "Blocked", requiresApproval: "Confirm change", cancelled: "Cancelled", requiresInput: "Your review is needed", skipped: "Skipped by condition" },
    stop: "Stop remaining steps", stopping: "Stop requested after the current step.",
    stopUnavailable: "This request has finished or cannot stop yet. Waiting for the result.",
    approve: "Confirm change", decline: "Skip", applied: "Applied in Milan.",
    declined: "Change skipped.", approvalUnavailable: "This change could not be applied. Send the request again for a new confirmation.",
    approvalLabel: "Confirmation for this action",
    nativeVerified: "Verified the text in the scratchpad window.",
    nativePartial: "The window opened. Milan could not verify the final text. Check the scratchpad.",
    nativeStopped: "Remaining steps stopped. Check the scratchpad if it opened.",
    nativeUnavailable: "The scratchpad could not open. Bring Milan to the foreground and try again.",
    scratchpadOpen: "Close the current scratchpad before opening another.",
    executingNative: "Running the approved steps.",
    hostVerified: "Trial result verified.",
    hostReview: "Check the state after the trial.",
    hostUnavailable: "The trial stopped before an effect could be verified.",
    editorVerified: "Verified the text in the unsaved Notepad document.",
    editorReview: "Check the Notepad window that opened.",
    editorUnavailable: "Could not open a new Notepad document.",
    launchVerified: "App window verified.",
    launchPageUnverified: "Window verified. Check the Sound page.",
    launchRequested: "Launch requested. Check the window.",
    launchUnavailable: "Could not verify that the app opened.",
    launchStopped: "Stopped before opening the app.",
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
  approvalLabel: string; scope: string; executingNative: string;
  suggestions: string[]; status: Record<AssistantStepStatus, string>; destinations: Record<AssistantDestination, string>;

} & Record<Decision, string>>;
export function appendExchange(history: Exchange[], exchange: Exchange): Exchange[] {
  return [exchange, ...history].slice(0, historyLimit);
}

export function assistantInputFits(query: string, mode: AssistantMode = "device"): boolean {
  return new TextEncoder().encode(query.trim()).length <= (mode === "device" ? inputLimit : chatInputLimit);
}

export function canSendOnEnter(key: string, shiftKey: boolean, isComposing: boolean, keyCode: number): boolean {
  return key === "Enter" && !shiftKey && !isComposing && keyCode !== 229;
}

export function assistantOutcome(response: AssistantResponse): ActivityOutcome {
  const statuses = response.steps.map(step => step.status);
  if (statuses.includes("cancelled") || response.agent?.notice === "stopped") return "cancelled";
  if (response.workflow) {
    if (response.workflow.verification === "verified") return "completed";
    if (response.workflow.verification === "cancelled") return "cancelled";
    return response.workflow.verification === "partial" ? "partial" : "unavailable";
  }
  if (response.calculation) return "completed";
  if (response.chat) {
    if (response.chat.status === "stopped") return "cancelled";
    if (response.chat.status === "needsDevice") return "needsReview";
    if (response.chat.status === "complete") return statuses.every(status => status === "completed") ? "completed" : "partial";
    if (statuses.some(status => status === "completed" || status === "partial")) return "partial";
    return response.chat.status;
  }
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

export default function AssistantView({ active, language, onNavigate, onApply, onActivity, useModel, onUseModel, modelStatus, onModelStatus }: {
  active: boolean;
  language: Language;
  onNavigate: (view: AssistantDestination, actionId: string, search?: FileSearchQuery) => void;
  onApply: (change: LocalChange) => boolean;
  onActivity: (action: ActivityAction, outcome: ActivityOutcome) => void;
  useModel: boolean;
  onUseModel: (enabled: boolean) => void;
  modelStatus: AssistantModelStatus | null;
  onModelStatus: (status: AssistantModelStatus) => void;
}) {
  const t = copy[language];
  const vi = language === "vi";
  const [query, setQuery] = useState("");
  const [history, setHistory] = useState<Exchange[]>([]);
  const [activeConversation, setActiveConversation] = useState<string | null>(null);
  const [documentSession, setDocumentSession] = useState(0);
  const [researchDraft, setResearchDraft] = useState<RfcDraft | null>(null);
  const [documentDraft, setDocumentDraft] = useState<DocumentDraft | null>(null);
  const [imageRequest, setImageRequest] = useState(0);
  const [waiting, setWaiting] = useState(false);
  const [pendingQuery, setPendingQuery] = useState<string | null>(null);
  const [chatText, setChatText] = useState("");
  const [interactionMode, setInteractionMode] = useState<AssistantMode>("auto");
  const [windowChoices, setWindowChoices] = useState<DesktopChoices | null>(null);
  const [chosenWindow, setChosenWindow] = useState("");
  const [allowVisualOcr, setAllowVisualOcr] = useState(false);
  const [inferDesktop, setInferDesktop] = useState(true);
  const [secondWindow, setSecondWindow] = useState("");
  const [windowStatus, setWindowStatus] = useState<"loading" | "unavailable" | "expired" | "changed" | "memory" | "stopped" | null>(null);
  const [desktopExport, setDesktopExport] = useState<{ id: string; status: "saving" | "saved" | "error"; name?: string } | null>(null);
  const [modelControls, setModelControls] = useState(false);
  const [replyStyle, setReplyStyle] = useState(() => {
    try { return readReplyPreference(window.localStorage); } catch { return null; }
  });
  const [modelMode, setModelMode] = useState<AssistantModelMode>("auto");
  const [models, setModels] = useState<AssistantModelInstallation[]>([]);
  const [awayFromEnd, setAwayFromEnd] = useState(false);
  const [progress, setProgress] = useState<AssistantProgress["progress"] | null>(null);
  const [clearing, setClearing] = useState(false);
  const [error, setError] = useState<"error" | "busy" | "timeout" | null>(null);
  const [stopState, setStopState] = useState<"stopping" | "stopUnavailable" | null>(null);
  const [approving, setApproving] = useState<string | null>(null);
  const [launchConsent, setLaunchConsent] = useState<string | null>(null);
  const [nativeExecution, setNativeExecution] = useState<{ id: string; stopping: boolean } | null>(null);
  const [timer, setTimer] = useState<TimerSnapshot | null>(null);
  const [timerReadFailed, setTimerReadFailed] = useState(false);
  const timerVersion = useRef(0);
  const inFlight = useRef(false);
  const changingConversation = useRef(false);
  const approvalInFlight = useRef(false);
  const requestId = useRef<string | null>(null);
  const alive = useRef(false);
  const nextId = useRef(0);
  const input = useRef<HTMLTextAreaElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);
  const conversation = useRef<HTMLDivElement>(null);
  const stickToEnd = useRef(true);
  const composing = useRef(false);
  const isChat = interactionMode === "chat";
  const isAuto = interactionMode === "auto";
  const canChat = isChat || isAuto;
  const fits = assistantInputFits(query, interactionMode);
  const selectedModel = models.find(item => item.mode === modelMode);
  const selectedStatus = selectedModel?.status ?? modelStatus;
  const canUseModel = selectedStatus === "available" || selectedStatus === "running";
  const blocked = clearing || waiting || approving !== null || !query.trim() || !fits || windowStatus === "loading" || desktopExport?.status === "saving";

  async function saveDesktopReport(reportId: string, format: "markdown" | "text" = "markdown") {
    if (desktopExport?.status === "saving" || waiting || clearing || approving !== null) return;
    setDesktopExport({ id: reportId, status: "saving" });
    try {
      const receipt = await saveRfcComparison(reportId, language, crypto.randomUUID(), format);
      if (alive.current) setDesktopExport(receipt ? { id: reportId, status: "saved", name: receipt.name } : null);
    } catch {
      if (alive.current) setDesktopExport({ id: reportId, status: "error" });
    }
  }

  async function chooseWindow(goal?: string) {
    setWindowStatus("loading");
    setAllowVisualOcr(false);
    setInferDesktop(true);
    setWindowChoices(null);
    setChosenWindow("");
    setSecondWindow("");
    if (goal !== undefined) setQuery(goal);
    try {
      const choices = await withTimeout(listAssistantWindows(), 5000);
      if (!alive.current) return;
      setWindowChoices(choices);
      setWindowStatus(null);
    } catch {
      if (alive.current) setWindowStatus("unavailable");
    }
  }

  function jumpToEnd() {
    const viewport = conversation.current;
    if (!viewport) return;
    viewport.scrollTop = viewport.scrollHeight;
    stickToEnd.current = true;
    setAwayFromEnd(false);
  }

  useLayoutEffect(() => {
    const field = input.current;
    if (!active || !field) return;
    field.style.height = "auto";
    field.style.height = `${field.scrollHeight}px`;
  }, [active, query]);
  useLayoutEffect(() => {
    if (!active || !stickToEnd.current) return;
    const viewport = conversation.current;
    const latest = !pendingQuery && history[0]?.response.workflow
      ? viewport?.querySelector(".assistant-history > li:last-child") : null;
    if (viewport && latest) {
      viewport.scrollTop += latest.getBoundingClientRect().top - viewport.getBoundingClientRect().top;
      return;
    }
    jumpToEnd();
  }, [active, history, pendingQuery, progress, chatText, error, stopState]);

  useEffect(() => {
    alive.current = true;
    let disposed = false;
    const unlisteners: (() => void)[] = [];
    const register = (pending: Promise<() => void>) => void pending.then(stopListening => {
      if (disposed) stopListening();
      else unlisteners.push(stopListening);
    }).catch(() => {});
    register(listen<AssistantProgress>("milan-assistant-progress", ({ payload }) => {
      if (!disposed && payload.requestId === requestId.current) setProgress(payload.progress);
    }));
    register(listen<AssistantChatDelta>("milan-assistant-chat-delta", ({ payload }) => {
      if (!disposed && payload.requestId === requestId.current) setChatText(text => text + payload.text);
    }));
    return () => {
      disposed = true;
      unlisteners.forEach(stopListening => stopListening());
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
    void getAssistantModelStatus().then(status => {
      if (!disposed) onModelStatus(status);
    }).catch(() => {});
    return () => { disposed = true; };
  }, [active, waiting, onModelStatus]);
  useEffect(() => {
    if (!active || !modelControls) return;
    let disposed = false;
    function refresh() {
      void getAssistantModelCatalog().then(catalog => {
        if (!disposed) setModels(catalog);
      }).catch(() => { if (!disposed) setModels([]); });
    }
    refresh();
    const timer = window.setInterval(refresh, 4000);
    return () => { disposed = true; window.clearInterval(timer); };
  }, [active, modelControls, waiting, modelStatus]);

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const submitted = query.trim();
    if (!submitted || blocked) return;
    const desktopSelection = isAuto && windowChoices && chosenWindow !== ""
      ? { pickerId: windowChoices.id, index: Number(chosenWindow),
        secondIndex: secondWindow === "" ? undefined : Number(secondWindow), allowVisualOcr } : undefined;
    const useInference = desktopSelection ? inferDesktop && canUseModel : canChat || useModel;
    if (desktopSelection) {
      setAllowVisualOcr(false);
      setWindowChoices(null);
      setChosenWindow("");
      setSecondWindow("");
      setWindowStatus(null);
    }
    const handled = await runRequest(submitted, useInference || desktopSelection ? 55_000 : 15_000, id =>
      askDeviceAssistant({ query: submitted, language, replyStyle: canChat ? replyStyle ?? undefined : undefined },
        id, useInference, modelMode, interactionMode, desktopSelection));
    if (handled && alive.current) setQuery(current => current.trim() === submitted ? "" : current);
  }

  async function runRequest(submitted: string, timeout: number, start: (id: string) => Promise<AssistantResponse>) {
    if (inFlight.current || approvalInFlight.current || clearing) return false;
    inFlight.current = true;
    stickToEnd.current = true;
    const idForRequest = crypto.randomUUID();
    requestId.current = idForRequest;
    const id = ++nextId.current;
    setWaiting(true);
    setPendingQuery(submitted);
    setChatText("");
    setError(null);
    setStopState(null);
    setProgress(null);
    try {
      const response = await withTimeout(start(idForRequest), timeout, "assistant_timeout");
      if (!alive.current) return false;
      setHistory(current => appendExchange(current, { id, query: submitted, response }));
      onActivity("assistant", assistantOutcome(response));
      return true;
    } catch (reason) {
      if (reason instanceof Error && reason.message === "assistant_timeout") {
        void cancelAssistantRequest(idForRequest).catch(() => false);
      }
      const windowError = reason === "window_selection_expired" ? "expired" : reason === "target_changed" ? "changed"
        : reason === "low_memory" ? "memory" : reason === "stopped" ? "stopped"
        : reason === "window_picker_unavailable" || reason === "automation_unavailable" || reason === "model_unavailable" ? "unavailable" : null;
      if (alive.current && windowError) setWindowStatus(windowError);
      if (alive.current && !windowError) setError(reason === "assistant_busy" ? "busy" :
        reason instanceof Error && reason.message === "assistant_timeout" ? "timeout" : "error");
      if (alive.current) onActivity("assistant", "unavailable");
      return false;
    } finally {
      inFlight.current = false;
      requestId.current = null;
      if (alive.current) {
        setWaiting(false);
        setPendingQuery(null);
        setChatText("");
      }
    }
  }

  async function unloadModel() {
    try {
      await withTimeout(stopAssistantModel(), 3000);
      if (alive.current) onModelStatus(await getAssistantModelStatus());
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

  useEffect(() => {
    if (!active || timer?.elapsed || timerReadFailed) return;
    let disposed = false;
    const version = timerVersion.current;
    const id = window.setTimeout(() => {
      void withTimeout(getMilanTimer(), 5_000).then(snapshot => {
        if (!disposed && timerVersion.current === version) setTimer(snapshot);
      }).catch(() => {
        if (!disposed && timerVersion.current === version && timer) setTimerReadFailed(true);
      });
    }, timer ? Math.min(1000, Math.max(50, timer.remainingMs)) : 0);
    return () => { disposed = true; window.clearTimeout(id); };
  }, [active, timer, timerReadFailed]);

  async function decide(exchangeId: number, preview: LocalPreview | TaskPreview, accept: boolean) {
    if (approvalInFlight.current) return;
    approvalInFlight.current = true;
    setApproving(preview.id);
    let decision: Decision = "approvalUnavailable";
    let fact = "";
    let draftId: string | null = null;
    let canConfirmAgain = false;
    const kind = "operation" in preview ? preview.operation.kind : null;
    const hostTrial = kind === "notepadTrial" || kind === "volumeTrial";
    const launch = kind === "launchNavigation";
    const isNative = kind === "scratchpad" || kind === "editorDraft" || hostTrial || launch;
    if (isNative && accept) setNativeExecution({ id: preview.id, stopping: false });
    try {
      if ("operation" in preview) {
        const consent = launch && accept && launchConsent === preview.id ? "oneTimeLaunch" : undefined;
        const receipt = await withTimeout(confirmMilanTask(preview.id, accept, consent), isNative ? 50_000 : 5_000);
        if (alive.current) {
          if (receipt.status === "declined") decision = "declined";
          else if (receipt.status === "launchNavigation") {
            const { stage, pageRequested, observationStopped } = receipt.outcome;
            decision = stage === "windowVerified" ? (pageRequested ? "launchPageUnverified" : "launchVerified") : stage === "requested" ? "launchRequested"
              : stage === "stopped" ? "launchStopped" : "launchUnavailable";
            if (stage === "targetChanged") fact = vi ? "Đích hoặc cửa sổ hiện tại đã thay đổi. Hãy quay lại Milan và gửi lại yêu cầu."
              : "The target or foreground window changed. Return to Milan and send the request again.";
            else if (observationStopped) fact = vi ? "Milan đã dừng kiểm tra. Yêu cầu mở đã được gửi tới Windows."
              : "Milan stopped checking. Windows already received the launch request.";
          }
          else if (receipt.status === "scratchpad") {
            const { stage, error } = receipt.outcome;
            const uncertain = stage === "textDispatched" || stage === "applyDispatched";
            decision = stage === "applied" ? "nativeVerified" : uncertain ? "nativePartial" : error === "stopped" ? "nativeStopped"
              : error === "scratchpad_open" ? "scratchpadOpen" : stage === "ready" ? "nativeUnavailable" : "nativePartial";
            if (uncertain) fact = vi ? "Milan đã gọi thao tác trên cửa sổ và chưa xác minh được hiệu lực. Hãy kiểm tra nội dung trước khi thử lại."
              : "Milan called the window action and could not verify its effect. Check the contents before retrying.";
            else if (error === "user_interrupted") fact = vi ? "Phát hiện thao tác của người dùng. Milan đã dừng." : "Milan stopped when it detected user input.";
            fact = [fact, nativeModelError(error, vi), nativePlannerFact(receipt.planner, vi)].filter(Boolean).join(" ");
          } else if (receipt.status === "notepadTrial") {
            const { stage, error } = receipt.outcome;
            if (stage === "textVerified") {
              decision = "hostVerified";
              fact = vi ? "Đã đọc lại đúng nội dung trong tài liệu thử." : "Read back the exact text in the trial document.";
            } else {
              decision = stage === "ready" ? "hostUnavailable" : "hostReview";
              if (stage === "textDispatched") fact = vi ? "Milan đã gọi thao tác nhập. Hãy kiểm tra tài liệu vì chưa đọc lại được nội dung." : "Milan called the text-entry action. Check the document because read-back was incomplete.";
              else if (error === "document_not_empty") fact = vi ? "Tài liệu có nội dung. Milan dừng thao tác nhập." : "The document has content. Milan stopped before entering text.";
              else if (error === "user_interrupted") fact = vi ? "Phát hiện thao tác của người dùng. Milan đã dừng." : "Milan stopped when it detected user input.";
              else if (error === "stopped") fact = vi ? "Milan đã dừng các bước còn lại." : "Milan stopped the remaining steps.";
              else if (stage === "windowOpened") fact = vi ? "Kiểm tra cửa sổ Notepad vừa mở." : "Check the Notepad window that opened.";
            }
            fact = [fact, nativeModelError(error, vi), nativePlannerFact(receipt.planner, vi)].filter(Boolean).join(" ");
          } else if (receipt.status === "editorDraft") {
            const { stage, error } = receipt.outcome;
            draftId = receipt.draftId;
            decision = stage === "textVerified" ? "editorVerified" : stage === "ready" ? "editorUnavailable" : "editorReview";
            if (stage === "textDispatched") fact = vi ? "Đã yêu cầu nhập văn bản. Hãy kiểm tra nội dung trước khi thử lại."
              : "Milan requested text entry. Check the document before retrying.";
            else if (error === "document_not_empty") fact = vi ? "Tài liệu có nội dung. Milan đã dừng trước khi nhập."
              : "The document already had content. Milan stopped before entering text.";
            else if (error === "user_interrupted" || error === "stopped") fact = vi ? "Milan đã dừng các bước còn lại." : "Milan stopped the remaining steps.";
            else if (error === "notepad_trial_already_open") fact = vi ? "Hãy đóng cửa sổ Notepad do Milan mở trước đó." : "Close the previous Notepad window opened by Milan.";
          } else if (receipt.status === "volumeTrial") {
            const { result, initialPercent, verifiedPercent, restoredPercent } = receipt.outcome;
            if (result === "restored") {
              decision = "hostVerified";
              fact = vi ? `Đã đọc lại ${verifiedPercent}% và xác minh khôi phục ${restoredPercent}%.`
                : `Read back ${verifiedPercent}% and verified restoration to ${restoredPercent}%.`;
            } else if (result === "alreadyAtTarget") {
              decision = "hostVerified";
              fact = vi ? `Đầu ra đang ở ${initialPercent}%. Lượt thử không cần ghi âm lượng.`
                : `The output was already at ${initialPercent}%. No volume write was needed.`;
            } else if (result === "restoreSkipped" || result === "restoreUnverified" || result === "changeUnverified") {
              decision = "hostReview";
              fact = vi ? `Mức ban đầu là ${initialPercent}%. Hãy kiểm tra âm lượng hiện tại.`
                : `The original level was ${initialPercent}%. Check the current volume.`;
            } else {
              decision = result === "stopped" ? "nativeStopped" : "hostUnavailable";
              if (result === "stateChanged") fact = vi ? "Đầu ra hoặc âm lượng đã thay đổi kể từ lúc xem trước."
                : "The output or volume changed after the preview.";
            }
          } else {
            timerVersion.current += 1;
            setTimerReadFailed(false);
            setTimer(receipt.status === "started" ? receipt.timer : null);
            decision = "applied";
          }
        }
      } else {
        const change = await withTimeout(confirmMilanAction(preview.id, accept), 5_000);
        if (alive.current) {
          if (!accept && change === null) decision = "declined";
          if (accept && change === preview.change && onApply(change)) decision = "applied";
        }
      }
    } catch (reason) {
      decision = "approvalUnavailable";
      if (reason === "foreground_required") {
        canConfirmAgain = true;
        fact = vi ? "Hãy đưa cửa sổ Milan lên trước rồi bấm xác nhận lại trong thời hạn của thẻ."
          : "Bring Milan to the foreground and confirm again before the approval expires.";
      }
    } finally {
      approvalInFlight.current = false;
      if (alive.current) {
        const action = launch || kind === "editorDraft" ? "assistant" : hostTrial ? "hostTrial" : kind === "scratchpad" ? "scratchpad" : "operation" in preview ? "timer" : preview.change.startsWith("theme") ? "appearance"
          : preview.change.startsWith("language") ? "language" : "monitoring";
        const outcome = decision === "nativeVerified" || decision === "hostVerified" || decision === "editorVerified" || decision === "launchVerified" ? "completed"
          : decision === "nativePartial" || decision === "hostReview" || decision === "editorReview" || decision === "launchRequested" || decision === "launchPageUnverified" ? "partial"
          : decision === "nativeStopped" || decision === "launchStopped" ? "cancelled"
          : decision === "approvalUnavailable" || decision === "nativeUnavailable" || decision === "scratchpadOpen" || decision === "hostUnavailable" || decision === "editorUnavailable" || decision === "launchUnavailable" ? "unavailable" : decision;
        onActivity(action, outcome);
        setHistory(current => current.map(entry => entry.id === exchangeId ? {
          ...entry, decisions: canConfirmAgain ? entry.decisions : { ...entry.decisions, [preview.id]: decision },
          taskFacts: { ...entry.taskFacts, [preview.id]: fact },
          editorDrafts: draftId ? { ...entry.editorDrafts, [preview.id]: draftId } : entry.editorDrafts,
        } : entry));
        setApproving(null);
        if (launch) setLaunchConsent(current => current === preview.id ? null : current);
        setNativeExecution(null);
      }
    }
  }

  async function clearConversation(restore?: ArchivedChat) {
    if (inFlight.current || approvalInFlight.current || changingConversation.current) return;
    changingConversation.current = true;
    setClearing(true);
    setError(null);
    try {
      await withTimeout(clearAssistantContext(restore?.turns), 5_000);
      if (alive.current) {
        const restored: Exchange[] = (restore?.turns ?? []).map(turn => ({
          id: ++nextId.current,
          query: turn.question,
          response: { schemaVersion: 2, disposition: "planned", title: "", explanation: "", steps: [], chat: { status: "complete", text: turn.answer } },
        }));
        setHistory(restored.reverse());
        setActiveConversation(restore?.id ?? null);
        setDocumentSession(previous => previous + 1);
        setResearchDraft(null);
        setDocumentDraft(null);
        setImageRequest(0);
        setQuery("");
        if (restore) setInteractionMode("auto");
        input.current?.focus();
      }
      void getAssistantModelStatus().then(status => { if (alive.current) onModelStatus(status); }).catch(() => {});
    } catch (reason) {
      if (alive.current) setError(reason === "assistant_busy" ? "busy" : "error");
    } finally {
      changingConversation.current = false;
      if (alive.current) setClearing(false);
    }
  }

  const automatic = vi ? "Tự động" : "Auto";
  const evidenceLabels = vi
    ? { verified: "Đã đối chiếu", partial: "Một phần", rejected: "Không đạt xác minh", missing: "Thiếu dữ liệu", cancelled: "Đã dừng" }
    : { verified: "Checked", partial: "Partial", rejected: "Verification failed", missing: "Missing evidence", cancelled: "Stopped" };
  const mode = isAuto ? automatic : isChat ? t.providers.chat : useModel ? t.providers.localModel : t.providers.rules;
  const chatSuggestions = vi ? ["Giải thích RAM hoạt động thế nào", "Viết một email ngắn xin đổi lịch họp"] : ["Explain how RAM works", "Draft a short email to reschedule a meeting"];
  const autoSuggestions = vi ? ["Giải thích RAM là gì rồi kiểm tra RAM máy tôi", "Phân tích thiết bị", "Tính (12 + 4) × 3", "Kiểm tra dung lượng còn trống"]
    : ["Explain what RAM does, then check my RAM", "Analyze my device", "Calculate (12 + 4) × 3", "Check available storage"];
  const suggestions = isAuto ? autoSuggestions : isChat ? chatSuggestions : t.suggestions.slice(0, 4);
  const archiveTurns = [...history].reverse().flatMap(({ query, response }) =>
    response.steps.length === 0 && response.chat?.status === "complete"
      ? [{ question: query, answer: response.chat.text }]
      : [],
  );
  return <section className="assistant-page" hidden={!active} aria-labelledby="milan-assistant-title">
    <header className="assistant-heading">
      <span className="atlas-tile"><AtlasIcon name="assistant" /></span>
      <div><h1 id="milan-assistant-title" ref={heading} tabIndex={-1}>{t.title}</h1><p>{mode} <span aria-hidden="true">·</span> {vi ? "Riêng tư" : "Private"}</p></div>
      <IconButton className="assistant-model-toggle" icon="filter" label={vi ? "Chế độ Trợ lý" : "Assistant mode"} aria-expanded={modelControls} aria-controls="assistant-mode" onClick={() => setModelControls(value => !value)} />
      <IconButton icon="activity" label={t.clear} disabled={!history.length || clearing || waiting || approving !== null} onClick={() => void clearConversation()} />
    </header>
    <div className="assistant-model atlas-card" id="assistant-mode" hidden={!modelControls}>
      {canChat && <ReplyPreference language={language} style={replyStyle} disabled={waiting || clearing} onChange={setReplyStyle} />}
      {!canChat && (canUseModel || useModel) && <label><input type="checkbox" role="switch" checked={useModel} disabled={waiting} onChange={event => {
        onUseModel(event.target.checked);
        if (!event.target.checked && modelStatus === "running") void unloadModel();
      }} />{t.modelOption}</label>}
      {models.length > 0 && <label>
        {vi ? "Mô hình" : "Model"}
        <select value={modelMode} disabled={waiting} onChange={event => {
          const next = models.find(item => item.mode === event.target.value);
          setModelMode(next?.mode ?? "auto");
        }}>
          <option value="auto">{vi ? "Tự động" : "Automatic"}</option>
          {models.map(item => <option key={item.mode} value={item.mode} disabled={
            item.status !== "available" && item.status !== "running" && modelStatus !== "running"
          }>{item.mode === "lightweight" ? (vi ? "Nhẹ" : "Lightweight") : (vi ? "Cân bằng" : "Balanced")} · {item.model}</option>)}
        </select>
      </label>}
      <small role="status">{selectedStatus ? t.modelStatus[selectedStatus] : t.pending} {canUseModel && t.modelPrivacy}</small>
      {(selectedModel ? [selectedModel] : models).map(item => item.memory && <small className="assistant-model-memory" key={item.mode}>
        {vi
          ? `${item.mode === "lightweight" ? "Nhẹ" : "Cân bằng"} · RAM còn ${item.memory.physicalMib} MiB · Commit còn ${item.memory.commitMib} MiB · Cần ${item.memory.startupMib} MiB cho mỗi ngưỡng khi nạp`
          : `${item.mode === "lightweight" ? "Lightweight" : "Balanced"} · ${item.memory.physicalMib} MiB free RAM · ${item.memory.commitMib} MiB commit headroom · ${item.memory.startupMib} MiB required for each at startup`}
      </small>)}
      {modelStatus === "running" && !waiting && <Button onClick={() => void unloadModel()}>{t.stopModel}</Button>}
    </div>
    <div className="assistant-viewport" ref={conversation} tabIndex={0} aria-label={t.history} onScroll={event => {
      const area = event.currentTarget;
      const near = area.scrollHeight - area.scrollTop - area.clientHeight < 72;
      stickToEnd.current = near;
      setAwayFromEnd(!near);
    }}>
      <PublicSearch language={language} modelMode={modelMode} disabled={waiting || clearing || approving !== null} />
      <DocumentResearch key={documentSession} language={language} disabled={waiting || clearing || approving !== null}
        draft={researchDraft} documentDraft={documentDraft} imageRequest={imageRequest} />
      {/Windows NT/i.test(navigator.userAgent) && <ReconcileWorkbooks key={`reconciliation-${documentSession}`} language={language} disabled={waiting || clearing || approving !== null} />}
      <ConversationArchive language={language} turns={archiveTurns} disabled={waiting || clearing || approving !== null}
        activeId={activeConversation} onSaved={setActiveConversation} onResume={chat => void clearConversation(chat)} onNew={() => void clearConversation()} />
      {!history.length && !waiting && <EmptyState icon="assistant" title={isChat ? (vi ? "Bạn muốn trò chuyện về điều gì?" : "What would you like to talk about?") : vi ? "Bạn muốn kiểm tra điều gì?" : "What would you like to check?"}>
        <p>{isAuto ? (vi ? "Hỏi Milan hoặc kiểm tra thông tin thiết bị trong cùng một cuộc trò chuyện." : "Ask Milan a question or check device information in the same conversation.") : isChat ? (vi ? "Dùng mô hình cục bộ để hỏi đáp, giải thích và soạn thảo." : "Use the local model to ask, explain and draft.") : t.subtitle}</p>
        <div className="assistant-suggestions">{suggestions.map(suggestion => <Button key={suggestion} onClick={() => { setQuery(suggestion); input.current?.focus(); }}>{suggestion}</Button>)}</div>
      </EmptyState>}
      <ol className="assistant-history" aria-live="polite" aria-relevant="additions">
      {[...history].reverse().map(({ id, query: asked, response, decisions, taskFacts, editorDrafts }) => <li key={id}>
        <p className="assistant-question" dir="auto">{asked}</p>
        <article className="assistant-answer">
          <header><AtlasIcon name="assistant"/><strong>Milan</strong>{response.agent && <Badge>{t.providers[response.agent.provider]}</Badge>}{response.agent?.model && <small>{response.agent.model}</small>}</header>
          {(!response.chat || response.steps.length > 0) && <h3>{response.title}</h3>}
          {response.agent?.goal && <p className="assistant-goal">{t.goal} · {response.agent.goal}</p>}
          {response.explanation && (response.workflow || !response.agent || !response.steps.length || response.disposition !== "planned") && <p>{response.explanation}</p>}
          {response.fileSearch && <Button onClick={() => onNavigate("storage", "storage.fileSearch", response.fileSearch)}>
            {vi ? "Xem bộ lọc và chọn thư mục" : "Review filters and choose folder"} <AtlasIcon name="arrow"/>
          </Button>}
          {response.desktopScopeRequested && isAuto && <Button disabled={waiting || clearing || approving !== null || windowStatus === "loading"} onClick={() => void chooseWindow(asked)}>{vi ? "Chọn cửa sổ" : "Choose a window"}</Button>}
          {response.desktopObservation && <div className="assistant-workflow atlas-card" data-goal-model={response.desktopObservation.model ?? undefined} data-goal-steps={response.desktopObservation.steps.join(",")}>
            <p><strong>{response.desktopObservation.status === "verified" ? (vi ? "Đã đối chiếu nhãn điều khiển" : "Control labels verified") : (vi ? "Quan sát chưa hoàn tất" : "Observation incomplete")}</strong>{response.desktopObservation.model && <> · {response.desktopObservation.model}</>}</p>
            {response.desktopObservation.status === "timed_out" && <p>{vi ? "Đã hết thời gian để chọn bước tiếp theo." : "The time limit for choosing the next step was reached."}</p>}
            {response.desktopObservation.steps.includes("readScopedControls") && <p>{vi ? "Milan đã dùng phép đọc trực tiếp trong các cửa sổ đã chọn." : "Milan used direct readback in the selected windows."}</p>}
            {response.desktopObservation.steps.includes("interpretedDraftGoal") && <p>{vi ? "Mô hình đã đề xuất thứ tự các nguồn. Hãy đối chiếu bản nháp trước khi duyệt." : "The model proposed the source order. Check the draft before approving."}</p>}
            {response.desktopObservation.changed && <p>{vi ? "Giao diện thay đổi khi đang kiểm tra." : "The interface changed during inspection."}</p>}
            {!!response.desktopObservation.unavailableWindows?.length && <p data-unavailable-windows={response.desktopObservation.unavailableWindows.join(",")}>
              {vi ? `Cửa sổ ${response.desktopObservation.unavailableWindows.join(", ")} không còn quan sát được.`
                : `The selected windows are no longer observable (${response.desktopObservation.unavailableWindows.join(", ")}).`}
            </p>}
            {response.desktopObservation.truncated && <p>{vi ? "Chỉ đọc được một phần giao diện trong giới hạn quan sát." : "Only part of the interface could be read within the observation limit."}</p>}
            {response.desktopObservation.visualObservations?.map(observation => <section key={observation.window}>
              <h3>{vi ? `Chữ nhận dạng từ cửa sổ ${observation.window}` : `Text recognized from window ${observation.window}`}</h3>
              {observation.lines.length ? <ul>{observation.lines.map((line, index) => <li key={index} dir="auto">{line}</li>)}</ul> :
                <p>{vi ? "Không nhận dạng được chữ trong ảnh cửa sổ." : "No text could be recognized in the window image."}</p>}
            </section>)}
            {response.desktopObservation.steps.includes("visualUnavailable") && <p>{vi ? "Không thể đọc chữ an toàn từ ảnh cửa sổ đã chọn." : "Milan could not safely read the selected window image."}</p>}
            {response.desktopObservation.status !== "verified" && <Button type="button" disabled={waiting || clearing || approving !== null}
              data-desktop-image-fallback onClick={() => setImageRequest(previous => previous + 1)}>
              {vi ? "Đọc chữ từ ảnh chụp đã lưu" : "Read text from a saved screenshot"}
            </Button>}
            <ul>{response.desktopObservation.controls.map((control, index) => <li key={index} dir="auto" data-window={control.window}>
              {response.desktopObservation && response.desktopObservation.windows > 1 && <strong>{vi ? "Cửa sổ" : "Window"} {control.window} · </strong>}
              {control.label || (vi ? { button: "Nút", toggle: "Ô chọn", menu: "Menu", tab: "Thẻ", input: "Ô nhập" } : { button: "Button", toggle: "Toggle", menu: "Menu", tab: "Tab", input: "Input" })[control.kind]}
              {control.state && <> · {(vi ? {
                checked: "Đã đánh dấu", unchecked: "Chưa đánh dấu", mixed: "Chọn một phần",
                selected: "Đang chọn", notSelected: "Chưa chọn", expanded: "Đang mở rộng",
                collapsed: "Đang thu gọn", partiallyExpanded: "Mở rộng một phần",
              } : {
                checked: "Checked", unchecked: "Unchecked", mixed: "Partially checked",
                selected: "Selected", notSelected: "Not selected", expanded: "Expanded",
                collapsed: "Collapsed", partiallyExpanded: "Partially expanded",
              })[control.state]}</>}
              {control.enabled ? "" : (vi ? " · Không khả dụng" : " · Unavailable")}
            </li>)}</ul>
            {response.desktopObservation.reportId && (() => {
              const reportId = response.desktopObservation.reportId;
              const exportState = desktopExport?.id === reportId ? desktopExport : null;
              if (exportState?.status === "saved") return <p role="status">{vi ? "Đã đọc lại tệp" : "File verified"} · {exportState.name}</p>;
              return <>
                <Button type="button" data-desktop-report disabled={waiting || clearing || approving !== null || desktopExport?.status === "saving"} onClick={() => void saveDesktopReport(reportId)}>{vi ? "Lưu báo cáo quan sát" : "Save observation report"}</Button>
                {exportState?.status === "error" && <p role="status">{vi ? "Chưa lưu được báo cáo. Nếu đã hết hạn, hãy chạy lại mục tiêu." : "Could not save the report. Run the goal again if the report expired."}</p>}
              </>;
            })()}
          </div>}
          {response.rfcDraft && <Button disabled={waiting || clearing || approving !== null} onClick={() => {
            if (response.rfcDraft) {
              setDocumentDraft(null);
              setResearchDraft({ ...response.rfcDraft });
            }
          }}>{vi ? "Xem trước hai nguồn RFC" : "Review the two RFC sources"}</Button>}
          {response.documentDraft && <Button disabled={waiting || clearing || approving !== null} onClick={() => {
            if (response.documentDraft) {
              setResearchDraft(null);
              setDocumentDraft({ ...response.documentDraft });
            }
          }}>{vi ? "Xem mục tiêu và chọn tài liệu" : "Review goal and choose documents"}</Button>}
          {response.chat?.text && !response.calculation && (
            ["complete", "partial", "stopped"].includes(response.chat.status)
              ? <AssistantChatText text={response.chat.text} language={language} />
              : <p className="assistant-chat-text" dir="auto">{response.chat.text}</p>
          )}
          {response.workflow && <div className="assistant-workflow atlas-card">
            <p><strong>{evidenceLabels[response.workflow.verification]}</strong> · {response.workflow.evidence.filter(item => item.verification === "verified").length}/{response.workflow.dependsOn.length} {vi ? "nguồn đã đối chiếu" : "sources checked"}</p>
            {response.workflow.findings.length > 0 && <ul>{response.workflow.findings.map(finding => <li key={finding.evidenceId}>
              <strong>{response.steps[finding.evidenceId - 1]?.title}</strong> · {finding.text}
            </li>)}</ul>}
          </div>}
          {response.calculation && <div className="assistant-calculation atlas-card">
            <p><strong dir="ltr">{response.calculation.value}{response.calculation.unit ? ` ${response.calculation.unit}` : ""}</strong></p>
            {response.calculation.check && <p>{response.calculation.check.matches
              ? vi ? "Hai vế bằng nhau." : "Both sides are equal."
              : vi ? "Hai vế không bằng nhau." : "The two sides are different."}</p>}
            <details className="assistant-evidence">
              <summary>{vi ? "Xem phép tính" : "View calculation"}</summary>
              <p dir="ltr">{response.calculation.expression}{response.calculation.check ? ` = ${response.calculation.check.expected}?` : ""}</p>
              <small>{vi ? "Kết quả chính xác từ máy tính của Milan" : "Exact result from Milan's calculator"}</small>
            </details>
          </div>}
          {response.agent?.notice && <p role="status">{response.chat && response.agent.notice === "limit" ? (vi ? "Đã đạt giới hạn độ dài câu trả lời." : "The response reached its length limit.") : t.notices[response.agent.notice]}</p>}
          {response.steps.length > 0 && <ol className="assistant-steps atlas-card">
            {response.steps.map((step, index) => {
              const verification = response.workflow?.evidence.find(item => item.id === index + 1)?.verification;
              const preview = step.taskPreview ?? step.preview;
              const decision = preview ? decisions?.[preview.id] : undefined;
              const operation = step.taskPreview?.operation;
              const draftId = preview ? editorDrafts?.[preview.id] : undefined;
              const draftExport = desktopExport?.id === draftId ? desktopExport : null;
              const storageReview = index === response.steps.length - 1 ? response.storageReviewId : undefined;
              return <li key={`${step.actionId}-${index}`}>
              <div className="assistant-step-heading">
                <h4><AtlasIcon name={storageReview ? "storage" : step.status === "completed" ? "check" : step.status === "partial" || step.status === "failed" ? "warning" : "clock"} />{step.title}</h4>
                {!storageReview && <span className="assistant-step-status" data-status={decision ?? step.status}>{decision ? t[decision] : verification ? evidenceLabels[verification] : t.status[step.status]}</span>}
              </div>
              {preview && taskFacts?.[preview.id] && <p className="assistant-first-fact" role="status">{taskFacts[preview.id]}</p>}
              {draftId && <div className="assistant-approval">
                <Button type="button" disabled={waiting || clearing || approving !== null || desktopExport?.status === "saving" || draftExport?.status === "saved"}
                  onClick={() => void saveDesktopReport(draftId, "text")}>
                  {vi ? "Lưu dòng đã xác minh thành TXT" : "Save the verified line as TXT"}
                </Button>
                {draftExport?.status === "saved" && <p role="status" dir="auto" data-editor-file-verified>{vi ? "Đã lưu và đọc lại" : "Saved and verified"} {draftExport.name}</p>}
                {draftExport?.status === "error" && <p role="status">{vi ? "Chưa ghi được tệp mới. Hãy kiểm tra đích và gửi lại yêu cầu nếu quyền đã hết hạn." : "Could not write a new file. Check the destination and resend the goal if the approval has expired."}</p>}
              </div>}
              {step.collectedAtMs !== null && step.evidence[0] && <p className="assistant-first-fact" dir="auto">{step.evidence[0]}</p>}
              {response.workflow?.recoveries?.some(item => item.source === step.actionId) && <p className="muted">{vi ? "Milan đã thử đọc lại nguồn này một lần." : "Milan retried this source once."}</p>}
              {!storageReview && step.evidence.length > 0 && <details className="assistant-evidence" open={(!response.workflow && step.actionId === "system.applications.storage.read") || undefined}><summary>{vi ? "Xem bằng chứng" : "View evidence"}</summary>
                {step.collectedAtMs !== null && <time dateTime={new Date(step.collectedAtMs).toISOString()}>
                {new Date(step.collectedAtMs).toLocaleString(language)}
                </time>}
                {(step.collectedAtMs === null || step.evidence.length > 1) && <ul>{step.evidence.slice(step.collectedAtMs === null ? 0 : 1).map((item, index) => <li key={index} dir="auto">{item}</li>)}</ul>}
              </details>}
              {step.nativePreview && <div className="assistant-approval">
                <strong>{step.nativePreview.target}</strong>
                <p>{step.nativePreview.effect}</p>
              </div>}
              {preview && !decision && <fieldset className="assistant-approval" disabled={approving !== null || waiting || clearing}>
                <legend>{t.approvalLabel}</legend>
                <p>{step.taskPreview ? step.evidence[0] : t.scope}</p>
                {operation?.kind === "launchNavigation" && <>
                  <label className="assistant-launch-consent">
                    <input type="checkbox" checked={launchConsent === preview.id}
                      onChange={event => setLaunchConsent(event.target.checked ? preview.id : null)} />
                    {vi ? "Tôi cho phép mở đích đã nêu một lần." : "Allow opening the named target once."}
                  </label>
                  <details className="assistant-evidence">
                    <summary>{vi ? "Thông tin đích trên Windows" : "Windows target details"}</summary>
                    {"executable" in operation.plan ? <p dir="ltr">{operation.plan.executable}</p> : <>
                      <p dir="ltr">{operation.plan.appId}</p>
                      <p dir="ltr">{operation.plan.package}</p>
                      {operation.plan.page && <p dir="ltr">{operation.plan.page}</p>}
                    </>}
                  </details>
                </>}
                {operation?.kind === "scratchpad" && <blockquote dir="auto">{operation.text}</blockquote>}
                {operation?.kind === "notepadTrial" && <>
                  <p>Microsoft Windows Notepad · {operation.trial.path}</p>
                  <blockquote dir="auto">{operation.trial.text}</blockquote>
                  <p>{vi ? "Đích là tài liệu trống trong cửa sổ mới. Bạn có thể tự đóng tài liệu sau khi xem kết quả."
                    : "The target is a blank document in a new window. You can close it after reviewing the result."}</p>
                </>}
                {operation?.kind === "editorDraft" && <>
                  <p>Microsoft Windows Notepad · <bdi>{operation.target.path}</bdi></p>
                  <blockquote dir="auto">{operation.text}</blockquote>
                  <p>{vi ? "Một lần nhập vào tài liệu trống mới. Bản nháp chưa lưu và có thể bỏ bằng cách đóng tài liệu."
                    : "One write to a new blank document. The draft stays unsaved. Close the document to discard it."}</p>
                </>}
                {operation?.kind === "volumeTrial" && <>
                  <p dir="auto">{operation.trial.output}</p>
                  <p>{vi ? `Đổi ${operation.trial.initialPercent}% → ${operation.trial.targetPercent}%. Milan đọc lại và khôi phục mức ban đầu nếu đầu ra và trạng thái còn khớp.`
                    : `Set ${operation.trial.initialPercent}% → ${operation.trial.targetPercent}%. Milan reads it back and restores the original level if the output and state still match.`}</p>
                  <p>{vi ? (operation.trial.initialMuted ? "Đầu ra đang tắt tiếng." : "Đầu ra đang bật tiếng.")
                    : (operation.trial.initialMuted ? "The output is muted." : "The output is unmuted.")}</p>
                </>}
                {(operation?.kind === "scratchpad" || operation?.kind === "notepadTrial") && operation.modelMode &&
                  <p>{vi ? "Qwen cục bộ có thể chọn bước dựa trên trạng thái điều khiển. Văn bản đã duyệt không được gửi cho mô hình."
                    : "Local Qwen can choose a step based on control state. The approved text stays outside the model."}</p>}
                <p>{vi ? `Có hiệu lực trong ${preview.expiresInSeconds} giây kể từ khi tạo.` : `Valid for ${preview.expiresInSeconds} seconds from creation.`}</p>
                <div className="button-row"><Button tone="primary"
                  disabled={operation?.kind === "launchNavigation" && launchConsent !== preview.id}
                  onClick={() => void decide(id, preview, true)}>
                  {operation?.kind === "launchNavigation" ? (vi ? "Mở ứng dụng" : "Open app") : t.approve}
                </Button>
                <Button onClick={() => void decide(id, preview, false)}>{t.decline}</Button></div>
              </fieldset>}
              {storageReview
                ? <StorageReview id={storageReview} language={language} disabled={waiting || clearing || approving !== null} />
                : step.relatedView && <Button onClick={() => {
                if (step.relatedView) onNavigate(step.relatedView, step.actionId);
              }}>{step.relatedView === "storage" && step.status === "requiresScope"
                ? (vi ? "Chọn phạm vi trong Lưu trữ" : "Choose a scope in Storage")
                : t.destinations[step.relatedView]} <AtlasIcon name="arrow"/></Button>}
            </li>; })}
          </ol>}
          {response.applicationWorkbook && <ApplicationWorkbookExport {...response.applicationWorkbook}
            language={language} disabled={waiting || clearing || approving !== null} />}
          {(response.chat || response.agent?.notice === "inferenceFailed") && <Button disabled={waiting || clearing} onClick={() => { setInteractionMode(response.chat && response.chat.status !== "needsDevice" ? "chat" : "device"); setQuery(asked); input.current?.focus(); }}>
            {response.chat?.status === "needsDevice" ? (vi ? "Chuyển sang Thiết bị" : "Switch to Device") : (vi ? "Sửa để thử lại" : "Edit and retry")}
          </Button>}
        </article>
      </li>)}
      </ol>
      <SavedInspection language={language} disabled={waiting || clearing || approving !== null}
        response={history[0]?.response} onReplay={readings => void runRequest(
          vi ? "Chạy lại quy trình kiểm tra đã lưu" : "Run the saved device inspection again",
          15_000, id => replayDeviceInspection(readings, language, id),
        )} />
      {waiting && <div className="assistant-pending">
        {pendingQuery && <p className="assistant-question" dir="auto">{pendingQuery}</p>}
        {chatText && <AssistantChatText text={chatText} language={language} />}
        <div className="assistant-waiting" role="status"><AtlasIcon name="clock"/><span>{stopState ? t[stopState] : chatText ? (vi ? "Đang trả lời…" : "Responding…") : progress?.title ?? (progress?.stage === "planning" ? t.planning : progress?.stage === "loading" ? t.loading : t.pending)}
          {!isChat && progress && <small> · {t.finished} {progress.completed}</small>}</span></div>
      </div>}
      {error && <div className="notice error" role="alert">{t[error]}<Button onClick={() => input.current?.focus()}>{vi ? "Về ô nhập" : "Back to composer"}</Button></div>}
    </div>
    <div className="assistant-dock">
      {awayFromEnd && history.length > 0 && <Button className="assistant-jump" onClick={jumpToEnd}>{vi ? "Về cuối cuộc trò chuyện" : "Jump to latest"}</Button>}
      {nativeExecution && <div className="assistant-timer atlas-card">
        <span role="status">{nativeExecution.stopping ? t.stopping : t.executingNative}</span>
        <Button disabled={nativeExecution.stopping} onClick={() => {
          const { id } = nativeExecution;
          setNativeExecution({ id, stopping: true });
          void stopMilanExecution(id).then(stopped => {
            if (!stopped) setNativeExecution(current => current?.id === id ? { id, stopping: false } : current);
          }).catch(() => setNativeExecution(current => current?.id === id ? { id, stopping: false } : current));
        }}>{t.stop}</Button>
      </div>}
      {timer && <div className="assistant-timer atlas-card">
        {timerReadFailed ? <>
          <span role="status">{vi ? "Chưa đọc được bộ đếm giờ." : "Timer status is unavailable."}</span>
          <Button onClick={() => setTimerReadFailed(false)}>{vi ? "Thử lại" : "Retry"}</Button>
        </> : timer.elapsed ? <span role="status">{vi ? "Bộ đếm giờ đã hết." : "Timer finished."}</span> : <>
          <span className="assistant-timer-count"><AtlasIcon name="clock" />
            <span role="timer" aria-label={vi ? "Thời gian còn lại" : "Time remaining"}>{countdown(timer.remainingMs)}</span>
          </span>
          <Button disabled={waiting || approving !== null || clearing} onClick={() => {
            setInteractionMode("device");
            setQuery(vi ? "Hủy bộ đếm giờ" : "Cancel the timer");
            input.current?.focus();
          }}>{vi ? "Yêu cầu hủy" : "Request cancellation"}</Button>
        </>}
      </div>}
      <form className="assistant-composer atlas-card" onSubmit={submit} aria-busy={waiting}>
        {isAuto && modelStatus && modelStatus !== "unsupported" && <div className="assistant-window-scope">
          <Button type="button" disabled={waiting || clearing || approving !== null || windowStatus === "loading"} onClick={() => void chooseWindow()}>{vi ? "Chọn cửa sổ để quan sát" : "Choose a window to observe"}</Button>
          {windowChoices && (windowChoices.windows.length ? <>
            <label htmlFor="assistant-window">{vi ? "Cửa sổ cho lượt này" : "Window for this goal"}</label>
            <select id="assistant-window" value={chosenWindow} onChange={event => {
              setChosenWindow(event.target.value);
              setAllowVisualOcr(false);
              if (event.target.value === "" || event.target.value === secondWindow) setSecondWindow("");
            }}>
              <option value="">{vi ? "Chọn cửa sổ" : "Choose a window"}</option>
              {windowChoices.windows.map((title, index) => <option key={index} value={index}>{title}</option>)}
            </select>
            {chosenWindow !== "" && windowChoices.windows.length > 1 && <>
              <label htmlFor="assistant-second-window">{vi ? "Cửa sổ thứ hai (tùy chọn)" : "Second window (optional)"}</label>
              <select id="assistant-second-window" value={secondWindow} onChange={event => { setSecondWindow(event.target.value); setAllowVisualOcr(false); }}>
                <option value="">{vi ? "Một cửa sổ" : "One window"}</option>
                {windowChoices.windows.map((title, index) => String(index) !== chosenWindow && <option key={index} value={index}>{title}</option>)}
              </select>
            </>}
            {chosenWindow !== "" && <p className="muted">{vi ? "Khi gửi, Milan đọc nhãn điều khiển trong cửa sổ đã chọn cho lượt này." : "Sending lets Milan read control labels in the selected windows for this goal."}</p>}
            {chosenWindow !== "" && canUseModel && <label><input type="checkbox" checked={inferDesktop} onChange={event => setInferDesktop(event.target.checked)} /> {vi
              ? "Dùng model cục bộ để chọn bước đọc cho lượt này"
              : "Let the local model choose the reading steps for this goal"}</label>}
            {chosenWindow !== "" && <label><input type="checkbox" checked={allowVisualOcr} onChange={event => setAllowVisualOcr(event.target.checked)} /> {vi
              ? "Cho phép Milan chụp và đọc chữ trong cửa sổ đã chọn cho lượt này. Chỉ bật khi nội dung hiển thị không có dữ liệu nhạy cảm."
              : "Allow Milan to capture and read text from the selected windows for this goal. Enable only when the visible content contains no sensitive data."}</label>}
          </> : <p role="status">{vi ? "Chưa có cửa sổ phù hợp." : "No eligible windows found."}</p>)}
          {windowStatus && windowStatus !== "loading" && <p role="status">{(vi ? {
            unavailable: "Chưa thể quan sát cửa sổ.", expired: "Lựa chọn đã hết hạn. Hãy chọn lại cửa sổ.", changed: "Cửa sổ đã thay đổi. Hãy chọn lại.", memory: "Chưa đủ RAM cho model cục bộ.", stopped: "Đã dừng quan sát cửa sổ.",
          } : { unavailable: "Window observation is unavailable.", expired: "Selection expired. Choose the window again.", changed: "The window changed. Choose it again.", memory: "The local model needs more available memory.", stopped: "Window observation stopped." })[windowStatus]}</p>}
        </div>}
        <label htmlFor="assistant-query" className="sr-only">{t.prompt}</label>
        <textarea ref={input} id="assistant-query" rows={1} value={query} maxLength={canChat ? chatInputLimit : inputLimit} placeholder={canChat ? (vi ? "Hỏi Milan…" : "Ask Milan…") : t.placeholder}
          aria-invalid={!fits} aria-describedby={!fits ? "assistant-limit" : undefined} onChange={event => setQuery(event.target.value)}
          onCompositionStart={() => { composing.current = true; }} onCompositionEnd={() => { composing.current = false; }}
          onKeyDown={event => {
            if (!canSendOnEnter(event.key, event.shiftKey, composing.current || event.nativeEvent.isComposing, event.keyCode)) return;
            event.preventDefault();
            if (!blocked) event.currentTarget.form?.requestSubmit();
          }} />
        {!fits && <p id="assistant-limit" className="muted">{canChat ? (vi ? "Hãy rút gọn tin nhắn xuống 1.024 byte." : "Shorten the message to 1,024 bytes.") : t.limit}</p>}
        <div className="assistant-composer-bar">
          <select aria-label={vi ? "Chế độ gửi" : "Request mode"} value={interactionMode} disabled={waiting || clearing} onChange={event => {
            const value = event.target.value;
            if (value === "auto" || value === "chat" || value === "device") {
              setInteractionMode(value);
              setAllowVisualOcr(false);
              setWindowChoices(null);
              setChosenWindow("");
              setSecondWindow("");
              setWindowStatus(null);
            }
          }}>
            <option value="auto">{automatic}</option>
            <option value="device">{vi ? "Thiết bị" : "Device"}</option>
            <option value="chat">{vi ? "Trò chuyện" : "Chat"}</option>
          </select>
          {waiting ? <IconButton icon="stop" label={t.stop} disabled={stopState !== null} onClick={() => void stop()} /> :
          <Button type="submit" tone="primary" aria-label={t.send} title={t.send} disabled={blocked}><AtlasIcon name="up" /></Button>}</div>
      </form>
      <small className="assistant-session">{t.session}</small>
    </div>
  </section>;
}
