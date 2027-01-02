import { invoke } from "@tauri-apps/api/core";
import { withTimeout } from "./asyncRequest";

export type MetricStatus = "available" | "partiallySupported" | "unavailable" | "unsupported" | "error";

export interface Metric<T> {
  value: T | null;
  status: MetricStatus;
  reason: string | null;
}

export interface DeviceSnapshot {
  schemaVersion: number;
  collectedAtMs: number;
  operatingSystem: {
    name: Metric<string>;
    version: Metric<string>;
    architecture: Metric<string>;
  };
  cpu: {
    brand: Metric<string>;
    physicalCores: Metric<number>;
    logicalThreads: Metric<number>;
    usagePercent: Metric<number>;
  };
  memory: {
    totalBytes: Metric<number>;
    usedBytes: Metric<number>;
    availableBytes: Metric<number>;
  };
  gpu: {
    status: MetricStatus;
    adapters: Array<{ name: Metric<string>; dedicatedMemoryBytes: Metric<number>; usagePercent: Metric<number>; software: boolean }>;
    reason: string | null;
  };
  storage: Array<{
    name: Metric<string>;
    mountPoint: Metric<string>;
    totalBytes: Metric<number>;
    availableBytes: Metric<number>;
  }>;
  device: {
    manufacturer: Metric<string>;
    brand: Metric<string>;
    model: Metric<string>;
    androidVersion: Metric<string>;
    androidApiLevel: Metric<number>;
    supportedAbis: Metric<string[]>;
    cpuArchitecture: Metric<string>;
  };
  battery: {
    present: Metric<boolean>;
    levelPercent: Metric<number>;
    chargingStatus: Metric<string>;
    chargingSource: Metric<string>;
    healthStatus: Metric<string>;
    chargeCounterUah: Metric<number>;
    temperatureCelsius: Metric<number>;
    voltageMillivolts: Metric<number>;
  };
}

export function getSystemSnapshot(): Promise<DeviceSnapshot> {
  return invoke<DeviceSnapshot>("get_system_snapshot");
}

const DEFAULT_SNAPSHOT_TIMEOUT_MS = 8_000;

export function getSystemSnapshotWithTimeout(timeoutMs = DEFAULT_SNAPSHOT_TIMEOUT_MS, request = getSystemSnapshot()): Promise<DeviceSnapshot> {
  return withTimeout(request, timeoutMs, "snapshot_timeout");
}
export interface BatterySample { collectedAtMs: number; present: Metric<boolean>; levelPercent: Metric<number>; chargingStatus: Metric<string>; chargingSource: Metric<string>; temperatureCelsius: Metric<number>; }
export interface BatteryReport { schemaVersion: number; collectedAtMs: number; battery: DeviceSnapshot["battery"] & { present: Metric<boolean>; healthStatus: Metric<string>; chargeCounterUah: Metric<number> }; history: BatterySample[]; capabilities: PlatformCapability[]; recommendations: string[]; }
export function getBatteryReport(): Promise<BatteryReport> { return invoke<BatteryReport>("get_battery_report"); }
export type CapabilityStatus = "supported" | "partiallySupported" | "permissionRequired" | "unsupported" | "unavailable" | "error";
export interface PlatformCapability { id: string; status: CapabilityStatus; evidence: string; reason: string | null; }
export interface HealthFinding { id: string; severity: string; evidence: string; explanation: string; suggestedAction: string | null; }
export type HealthStatus = "healthy" | "attentionRequired" | "warning" | "critical" | "unknown" | "insufficientData";
export interface Recommendation { id: string; category: string; severity: string; title: string; evidence: string; explanation: string; suggestedAction: string | null; platform: string; capabilityRequirements: string[]; safetyClassification: string; coveragePercent: Metric<number>; generatedAtMs: number; }
export interface ProcessSummary { observedCount: number; accessibleCount: number; returnedCount: number; truncated: boolean; coveragePercent: Metric<number>; capability: PlatformCapability; }
export interface ResourceSummary { collectedAtMs: number; historyCount: number; capabilities: PlatformCapability[]; recommendations: string[]; }
export interface BatterySummary { collectedAtMs: number; present: Metric<boolean>; levelPercent: Metric<number>; chargingSource: Metric<string>; healthStatus: Metric<string>; capability: PlatformCapability; }
export interface NetworkSummary { collectedAtMs: number; interfaceCount: number; receiveBytesPerSecond: Metric<number>; transmitBytesPerSecond: Metric<number>; capability: PlatformCapability; }
export interface ApplicationSummary { collectedAtMs: number; observedCount: number; returnedCount: number; inaccessibleCount: number; truncated: boolean; capability: PlatformCapability; }
export interface StorageSummary { collectedAtMs: number; volumeCount: number; totalBytes: Metric<number>; availableBytes: Metric<number>; capability: PlatformCapability; }
export interface HealthAssessment { schemaVersion: number; collectedAtMs: number; status: HealthStatus; coveragePercent: number; findings: HealthFinding[]; recommendations: string[]; typedRecommendations: Recommendation[]; processSummary: ProcessSummary | null; resourceSummary: ResourceSummary | null; }
export type AutomationStatus = "triggered" | "notTriggered" | "insufficientEvidence" | "unsupported" | "blockedByPolicy";
export interface AutomationEvaluation { ruleId: string; ruleVersion: string; status: AutomationStatus; evidence: string; capabilityRequirements: string[]; safetyClassification: string; }
export interface DiagnosticReport { schemaVersion: number; generatedAtMs: number; snapshot: DeviceSnapshot; capabilities: PlatformCapability[]; health: HealthAssessment; batterySummary: BatterySummary; resourceSummary: ResourceSummary; networkSummary: NetworkSummary; applicationSummary: ApplicationSummary; processSummary: ProcessSummary | null; storageSummary: StorageSummary; recommendations: Recommendation[]; automation: AutomationEvaluation[]; }
export function getDeviceCapabilities(): Promise<PlatformCapability[]> { return invoke<PlatformCapability[]>("get_device_capabilities"); }
export function getHealthAssessment(): Promise<HealthAssessment> { return invoke<HealthAssessment>("get_health_assessment"); }
export function getDiagnosticReport(): Promise<DiagnosticReport> { return invoke<DiagnosticReport>("get_diagnostic_report"); }
export type AssistantStepStatus = "completed" | "partial" | "unavailable" | "failed" | "unsupported" | "requiresScope" | "blocked" | "requiresApproval" | "cancelled" | "requiresInput" | "skipped";
export type LocalChange = "themeDark" | "themeLight" | "themeSystem" | "languageVi" | "languageEn" | "pauseMonitoring" | "resumeMonitoring";
export interface LocalPreview { id: string; change: LocalChange; expiresInSeconds: number; }
export interface NativeNavigationPreview { target: string; effect: string; }
export interface TimerSnapshot { id: number; remainingMs: number; elapsed: boolean; }
export interface TaskPreview {
  id: string;
  operation: { kind: "start"; seconds: number } | { kind: "cancel"; timerId: number } | { kind: "scratchpad"; text: string; modelMode: AssistantModelMode | null }
    | { kind: "notepadTrial"; trial: { path: string; text: string }; modelMode: AssistantModelMode | null }
    | { kind: "editorDraft"; target: { path: string }; text: string }
    | { kind: "volumeTrial"; trial: { output: string; initialPercent: number; initialMuted: boolean; targetPercent: number } }
    | { kind: "launchNavigation"; plan: { appId: string; package: string; page: string | null } | { executable: string } };
  expiresInSeconds: number;
}
type NativeTextOutcome = { stage: "ready" | "windowOpened" | "textDispatched" | "textVerified" | "applyDispatched" | "applied"; error: string | null };
export type NativePlanner = {
  provider: "qwen" | "rules" | "fallback";
  model: string | null;
  choices: ("set_text" | "invoke" | "stop")[];
};
export type TaskReceipt = { status: "started"; timer: TimerSnapshot } | { status: "cancelled" } | { status: "declined" }
  | { status: "scratchpad"; outcome: NativeTextOutcome; planner: NativePlanner }
  | { status: "notepadTrial"; outcome: NativeTextOutcome; planner: NativePlanner }
  | { status: "editorDraft"; outcome: NativeTextOutcome; draftId: string | null }
  | { status: "volumeTrial"; outcome: {
      result: "alreadyAtTarget" | "restored" | "stopped" | "stateChanged" | "unavailable" | "changeUnverified" | "restoreSkipped" | "restoreUnverified";
      initialPercent: number; verifiedPercent: number | null; restoredPercent: number | null;
    } }
  | { status: "launchNavigation"; outcome: {
      stage: "stopped" | "targetChanged" | "rejected" | "requested" | "windowVerified";
      processId: number | null; pageRequested: boolean; observationStopped: boolean;
    } };
export type AssistantDestination = "overview" | "resources" | "battery" | "storage" | "applications" | "optimization";
export interface AssistantStep {
  actionId: string;
  title: string;
  status: AssistantStepStatus;
  relatedView: AssistantDestination | null;
  collectedAtMs: number | null;
  evidence: string[];
  preview: LocalPreview | null;
  nativePreview: NativeNavigationPreview | null;
  taskPreview?: TaskPreview;
}
export type AssistantReplyStyle = "brief" | "detailed";
export interface AssistantRequest { query: string; language: "vi" | "en"; replyStyle?: AssistantReplyStyle; }
export type AssistantProvider = "rules" | "localModel" | "fallback" | "context" | "chat";
export type AssistantNotice = "modelUnavailable" | "inferenceFailed" | "lowMemory" | "invalidPlan" | "limit" | "stopped" | "unsupported" | "languageUnverified";
export type AssistantModelStatus = "unsupported" | "missingRuntime" | "missingModel" | "lowMemory" | "available" | "running";
export type AssistantModelMode = "auto" | "lightweight" | "balanced";
export type AssistantMode = "auto" | "device" | "chat";
export type SavedDeviceRead = "cpu" | "memory" | "capacity" | "battery";
export function replayDeviceInspection(readings: readonly SavedDeviceRead[], language: "vi" | "en", requestId: string): Promise<AssistantResponse> {
  return invoke("replay_device_inspection", { readings, language, requestId });
}
export type PublicSearchProvider = "wikipedia" | "crossref" | "rfcEditor" | "compare" | "brave";

export interface PublicSearchResults {
  retrievedAtMs: number;
  failedProviders?: string[];
  sources: { title: string; url: string; excerpt: string | null; provider: string; published: string | null }[];
}

export function searchPublicEncyclopedia(query: string, language: "vi" | "en", requestId: string, provider: PublicSearchProvider = "wikipedia"): Promise<PublicSearchResults> {
  return invoke("search_public_encyclopedia", { query, language, requestId, provider });
}

export type ResearchOrigin = "wikipedia" | "crossref";
export type ResearchCoverage = "anyCatalog" | "bothCatalogs";
export interface PublicResearchStep {
  action: "search" | "read";
  origin: ResearchOrigin;
  result: "found" | "empty" | "verified" | "failed";
  error?: string;
}
export interface PublicResearchReport {
  model: string | null;
  coverage: ResearchCoverage;
  complete: boolean;
  steps: PublicResearchStep[];
  sources: { origin: ResearchOrigin; title: string; url: string; text: string; retrievedAtMs: number }[];
  reason: string | null;
  reportId: string | null;
}
export function researchPublicTopic(query: string, language: "vi" | "en", requestId: string, modelMode: AssistantModelMode, coverage: ResearchCoverage, useLocalModel: boolean): Promise<PublicResearchReport> {
  return invoke("research_public_topic", { query, language, requestId, modelMode, coverage, useLocalModel });
}

export interface SourcePassage {
  firstLine: number;
  lastLine: number;
  text: string;
  terms: string[];
}
export interface RfcComparison {
  reportId: string | null;
  sharedTerms: string[];
  sources: { url: string; title: string | null; published: string | null; error: string | null; retrievedAtMs: number | null; passages: SourcePassage[] }[];
}
export interface LocalReading { name: string; passages: SourcePassage[]; reportId?: string; error?: string }
export interface DocumentDraft { question: string }
export interface SavedResearchReport { name: string; bytes: number; sha256: string }
export type ResearchReportFormat = "markdown" | "docx";
export interface RfcDraft { urls: [string, string]; question: string }

export function compareRfcDocuments(urls: [string, string], question: string, requestId: string): Promise<RfcComparison> {
  return invoke("compare_rfc_documents", { urls, question, requestId });
}
export function saveRfcComparison(reportId: string, language: "vi" | "en", requestId: string, format: ResearchReportFormat | "text" | "xlsx"): Promise<SavedResearchReport | null> {
  return invoke("save_rfc_comparison", { reportId, language, requestId, format });
}
export type ReconciliationOutcome = "match" | "different" | "missingRow" | "missingValue";
export interface WorkbookReconciliation {
  sources: string[];
  keys: number;
  matched: number;
  different: number;
  missingRows: number;
  missingValues: number;
  sample: { key: string; outcome: ReconciliationOutcome; values: (string | null)[] }[];
  reportId: string;
}
export function reconcileWorkbooks(sources: { name: string; bytes: number[] }[], key: string, field: string, language: "vi" | "en", requestId: string): Promise<WorkbookReconciliation> {
  return invoke("reconcile_workbooks", { sources, key, field, language, requestId });
}
export interface LocalTaskPreview {
  status: "complete" | "partial" | "blocked" | "stopped";
  observations: { findings?: LocalReading[]; reconciliation?: WorkbookReconciliation };
  receipts: { skill: "documentEvidence" | "reconcileWorkbooks" | "prepareWord"; verified: boolean; error?: string }[];
  reportId: string | null;
}
export function composeLocalTask(
  documents: { name: string; text: string }[],
  workbooks: { name: string; bytes: number[] }[],
  query: string,
  comparison: { key: string; field: string },
  language: "vi" | "en",
  requestId: string,
): Promise<LocalTaskPreview> {
  return invoke("compose_local_task", {
    task: { version: 1, language, goal: { query, comparison, deliverables: ["wordReport"] }, scope: { documents, workbooks } },
    requestId,
  });
}
export function inspectLocalDocuments(documents: { name: string; text: string }[], question: string, requestId: string, reportLanguage?: "vi" | "en", documentGoal?: boolean): Promise<LocalReading[]> {
  return invoke("inspect_local_documents", { documents, question, requestId, reportLanguage, documentGoal });
}
export type OcrLanguage = "vi" | "en";
export interface OcrRegion { x: number; y: number; width: number; height: number }
export interface OcrReading { recognizer: string; lines: string[]; regions?: (OcrRegion | null)[]; textAngle?: number | null; truncated: boolean }
export interface PdfPageReading { page: number; pageCount: number; text: OcrReading }
export function getImageOcrLanguages(): Promise<OcrLanguage[]> {
  return invoke("image_ocr_languages");
}
export function inspectImageText(bitmap: { width: number; height: number; pixels: Uint8Array }, language: OcrLanguage, requestId: string): Promise<OcrReading> {
  return invoke("inspect_image_text", bitmap.pixels, { headers: {
    "x-milan-ocr-width": String(bitmap.width),
    "x-milan-ocr-height": String(bitmap.height),
    "x-milan-ocr-language": language,
    "x-milan-ocr-request": requestId,
  } });
}
export function inspectPdfPage(bytes: Uint8Array, page: number, language: OcrLanguage, requestId: string): Promise<PdfPageReading> {
  return invoke("inspect_pdf_page", bytes, { headers: {
    "x-milan-pdf-page": String(page),
    "x-milan-ocr-language": language,
    "x-milan-ocr-request": requestId,
  } });
}
export interface AssistantModelInstallation {
  mode: Exclude<AssistantModelMode, "auto">;
  model: string;
  modelPath: string;
  modelBytes: number;
  expectedRuntime: string | null;
  status: AssistantModelStatus;
  contextTokens: number;
  memory: { physicalMib: number; commitMib: number; startupMib: number; warmMib: number } | null;
}
export function getAssistantModelInstallation(): Promise<AssistantModelInstallation | null> { return invoke("assistant_model_installation"); }
export function getAssistantModelCatalog(): Promise<AssistantModelInstallation[]> { return invoke("assistant_model_catalog"); }
export interface AssistantProgress {
  requestId: string;
  progress: { stage: "loading" | "planning" | "collecting"; title: string | null; completed: number };
}
export interface AssistantChatDelta { requestId: string; text: string; }
export interface DesktopChoices { id: number; windows: string[]; }
export interface DesktopSelection { pickerId: number; index: number; secondIndex?: number; allowVisualOcr?: boolean; }
export type DesktopControlState = "checked" | "unchecked" | "mixed" | "selected" | "notSelected" | "expanded" | "collapsed" | "partiallyExpanded";
export interface DesktopObservation {
  model: string | null;
  status: "verified" | "partial" | "invalid_choice" | "timed_out" | "no_available_action";
  observations: number;
  changed: boolean;
  truncated: boolean;
  controls: { window: number; kind: "button" | "toggle" | "menu" | "tab" | "input"; label: string; enabled: boolean; state?: DesktopControlState }[];
  steps: ("observeWindow" | "inspectControls" | "readScopedControls" | "readVisibleText" | "visualUnavailable" | "finishWithEvidence" | "prepareScratchpad" | "prepareEditorDraft" | "parsedDraftGoal" | "interpretedDraftGoal" | "draftGoalNeedsClarification" | "semanticDraftPlan" | "collectLabel" | "removeCollectedLabel" | "collectedEvidenceChanged" | "windowChanged" | "windowUnavailable" | "retryObservation" | "stop")[];
  windows: number;
  unavailableWindows?: number[];
  visualObservations?: { window: number; lines: string[] }[];
  reportId: string | null;
}
export function listAssistantWindows(): Promise<DesktopChoices> { return invoke("list_assistant_windows"); }
export type EvidenceVerification = "verified" | "partial" | "missing" | "rejected" | "cancelled";
export interface AssistantResponse {
  schemaVersion: 2;
  disposition: "planned" | "clarification" | "blocked";
  title: string;
  explanation: string;
  steps: AssistantStep[];
  storageReviewId?: string;
  fileSearch?: FileSearchQuery;
  documentDraft?: DocumentDraft;
  rfcDraft?: RfcDraft;
  applicationWorkbook?: { id: number; rows: number; reportedSizes: number };
  desktopObservation?: DesktopObservation;
  desktopScopeRequested?: boolean;
  agent?: { provider: AssistantProvider; goal: string | null; notice: AssistantNotice | null; model?: string | null };
  chat?: { status: "complete" | "partial" | "stopped" | "unavailable" | "needsDevice"; text: string };
  calculation?: { expression: string; value: string; unit?: string; check?: { expected: string; matches: boolean } };
  workflow?: {
    taskId: number;
    dependsOn: number[];
    verification: EvidenceVerification;
    evidence: { id: number; source: string; scope: "localDeviceRead"; observedAtMs: number | null; verification: EvidenceVerification }[];
    findings: { evidenceId: number; text: string }[];
    recoveries?: { source: string; reason: "readFailed" | "missingEvidence" | "staleEvidence" }[];
    planning?: { proposals: number; validated: number; executedBatches: number; supplementedReads?: number };
  };
}
export function askDeviceAssistant(request: AssistantRequest, requestId: string, useLocalModel = false, modelMode: AssistantModelMode = "auto", interactionMode: AssistantMode = "device", desktopSelection?: DesktopSelection): Promise<AssistantResponse> {
  return invoke<AssistantResponse>("ask_device_assistant", { request, requestId, useLocalModel, modelMode, interactionMode, desktopSelection });
}
export function getAssistantModelStatus(modelMode: AssistantModelMode = "auto"): Promise<AssistantModelStatus> { return invoke("assistant_model_status", { modelMode }); }
export function stopAssistantModel(): Promise<boolean> { return invoke("stop_assistant_model"); }
export function clearAssistantContext(restored?: { question: string; answer: string }[]): Promise<void> {
  return invoke("clear_assistant_context", { restored });
}
export function cancelAssistantRequest(requestId: string): Promise<boolean> {
  return invoke<boolean>("cancel_assistant_request", { requestId });
}
export function confirmMilanAction(previewId: string, accepted: boolean): Promise<LocalChange | null> {
  return invoke<LocalChange | null>("confirm_milan_action", { previewId, accepted });
}
export function confirmMilanTask(previewId: string, accepted: boolean, launchConsent?: "oneTimeLaunch"): Promise<TaskReceipt> {
  return invoke("confirm_milan_task", { previewId, accepted, launchConsent });
}
export function getMilanTimer(): Promise<TimerSnapshot | null> {
  return invoke("get_milan_timer");
}
export function stopMilanExecution(previewId: string): Promise<boolean> {
  return invoke("stop_milan_execution", { previewId });
}
export type SignalKind = "memoryHigh" | "batteryLow" | "storageLow";
export interface SignalCondition { kind: SignalKind; threshold: number; }
export interface SignalObservation { collectedAtMs: number; percent: number | null; matched: boolean | null; }
export function evaluateMilanSignal(condition: SignalCondition): Promise<SignalObservation> {
  return invoke<SignalObservation>("evaluate_milan_signal", { condition });
}
export interface ProcessInfo { identity: string; pid: number; name: Metric<string>; startTimeSeconds: Metric<number>; cpuUsagePercent: Metric<number>; memoryBytes: Metric<number>; }
export interface ProcessReport { collectedAtMs: number; status: MetricStatus; processes: ProcessInfo[]; totalCount: number; observedCount: number; accessibleCount: number; returnedCount: number; inaccessibleCount: Metric<number>; truncated: boolean; coveragePercent: Metric<number>; capabilities: PlatformCapability[]; reason: string | null; }
export interface NetworkInterfaceInfo { name: string; receivedBytes: Metric<number>; transmittedBytes: Metric<number>; }
export interface NetworkReport { collectedAtMs: number; status: MetricStatus; interfaces: NetworkInterfaceInfo[]; reason: string | null; }
export function getProcessReport(): Promise<ProcessReport> { return invoke<ProcessReport>("get_process_report"); }
export function getNetworkReport(): Promise<NetworkReport> { return invoke<NetworkReport>("get_network_report"); }
export interface ResourceSample { collectedAtMs: number; cpuUsagePercent: Metric<number>; memoryUsagePercent: Metric<number>; gpuUsagePercent: Metric<number>; diskReadBytesPerSecond: Metric<number>; diskWriteBytesPerSecond: Metric<number>; networkReceiveBytesPerSecond: Metric<number>; networkTransmitBytesPerSecond: Metric<number>; }
export interface ResourceReport { schemaVersion: number; collectedAtMs: number; sample: ResourceSample; history: ResourceSample[]; network: NetworkReport; capabilities: PlatformCapability[]; recommendations: string[]; }
export function getResourceReport(): Promise<ResourceReport> { return invoke<ResourceReport>("get_resource_report"); }
export interface ApplicationInfo { identity: string; name: Metric<string>; version: Metric<string>; publisher: Metric<string>; installedSizeBytes: Metric<number>; installedSizeEstimated?: boolean; source: string; }
export interface ApplicationReport { collectedAtMs: number; status: MetricStatus; applications: ApplicationInfo[]; observedCount: number; returnedCount: number; inaccessibleCount: number; truncated: boolean; reason: string | null; workbookId?: number; }
export function getApplicationReport(): Promise<ApplicationReport> { return invoke<ApplicationReport>("get_application_report"); }
export function saveApplicationWorkbook(workbookId: number, requestId: string, language: "vi" | "en"): Promise<SavedResearchReport | null> {
  return invoke("save_application_workbook", { workbookId, requestId, language });
}

export interface ScanScope { scopeId: string; displayName: string; platform: string; }
export interface ScanProgress { filesProcessed: number; directoriesProcessed: number; bytesKnown: number; inaccessibleEntries: number; unknownSizeEntries: number; isIndeterminate: boolean; }
export type ScanStatus = "pending" | "running" | "cancelling" | "completed" | "cancelled" | "failed";
export interface ScanEntry { relativePath: string; isDirectory: boolean; sizeBytes: number | null; category?: string | null; modifiedAtMs?: number | null; }
export type FileSearchKind = "images" | "videos" | "audio" | "documents" | "archives" | "installers" | "apk";
export type FileSearchSort = "largest" | "recent" | "name";
export interface FileSearchQuery {
  nameContains?: string;
  extension?: string;
  kind?: FileSearchKind;
  minBytes?: number;
  maxBytes?: number;
  modifiedAfterMs?: number;
  modifiedBeforeMs?: number;
  sort: FileSearchSort;
}
export interface FileSearchReport { entries: ScanEntry[]; matched: number; unknownMetadata: number; }
export interface CategorySummary { category: string; fileCount: number; logicalBytes: number; }
export interface AgeSummary { bucket: string; fileCount: number; logicalBytes: number; }
export interface MetadataDuplicateGroup { logicalSizeBytes: number; entries: ScanEntry[]; contentHashVerified: boolean; }
export interface ScanJob { jobId: string; status: ScanStatus; progress: ScanProgress; result: { scope: ScanScope; progress: ScanProgress; largestFiles: ScanEntry[]; largestDirectories: ScanEntry[]; categories?: CategorySummary[]; ages?: AgeSummary[]; duplicateCandidates?: MetadataDuplicateGroup[]; duplicateCandidatesTruncated?: boolean; search?: FileSearchReport; errors: Array<{ code: string; relativePath: string | null }>; partial: boolean } | null; error: string | null; }
export function requestWindowsScanScope(language: "vi" | "en"): Promise<ScanScope | null> {
  return invoke<ScanScope | null>("request_windows_scan_scope", { request: { language } });
}
export function requestAndroidScanScope(): Promise<void> { return invoke<void>("request_android_scan_scope"); }
export interface PickerOutcome { status: "idle" | "pending" | "selected" | "cancelled" | "error"; scope: ScanScope | null; }
export function pollAndroidScanScope(): Promise<PickerOutcome> { return invoke<PickerOutcome>("poll_android_scan_scope"); }
export function startStorageScan(scopeId: string, topN = 20, search?: FileSearchQuery): Promise<ScanJob> {
  return invoke<ScanJob>("start_storage_scan", { request: { scopeId, topN, ...(search && { search }) } });
}
export function startAssistantStorageReview(reviewId: string, requestId: string, language: "vi" | "en"): Promise<ScanJob | null> {
  return invoke<ScanJob | null>("start_assistant_storage_review", { reviewId, requestId, language });
}
export function getStorageScan(jobId: string): Promise<ScanJob> { return invoke<ScanJob>("get_storage_scan", { jobId }); }
export interface DuplicateVerification {
  status: "awaitingConsent" | "running" | "declined" | "completed" | "cancelled" | "failed";
  plannedFiles: number;
  checkedFiles: number;
  bytesCharged: number;
  budgetBytes: number;
  groups: { sizeBytes: number; files: string[] }[];
  skipped: number;
  changed: number;
  hardLinks: number;
  limited: boolean;
  error: string | null;
}
export function verifyDuplicateContents(jobId: string, language: "vi" | "en"): Promise<DuplicateVerification> {
  return invoke<DuplicateVerification>("verify_duplicate_contents", { request: { jobId, language } });
}
export function getDuplicateVerification(jobId: string): Promise<DuplicateVerification | null> {
  return invoke<DuplicateVerification | null>("get_duplicate_verification", { jobId });
}
export function cancelDuplicateVerification(jobId: string): Promise<void> {
  return invoke<void>("cancel_duplicate_verification", { jobId });
}
export interface StorageSnapshot { schemaVersion: number; snapshotId: string; createdAtMs: number; scopeId: string; filesProcessed: number; directoriesProcessed: number; bytesKnown: number; partial: boolean; categories: CategorySummary[]; }
export function saveStorageSnapshot(jobId: string): Promise<StorageSnapshot> { return invoke<StorageSnapshot>("save_storage_snapshot", { jobId }); }
export function getStorageSnapshotHistory(): Promise<StorageSnapshot[]> { return invoke<StorageSnapshot[]>("get_storage_snapshot_history"); }
export interface SnapshotStorageInfo { directory: string; retention: number; error: string | null; }
export function getSnapshotStorageInfo(): Promise<SnapshotStorageInfo> { return invoke("snapshot_storage_info"); }
export function clearStorageSnapshotHistory(): Promise<void> { return invoke("clear_storage_snapshot_history", { request: { actionId: "history.clear_app_owned", confirmation: "milan-app-owned-history-v1" } }); }
export function cancelStorageScan(jobId: string): Promise<ScanJob> { return invoke<ScanJob>("cancel_storage_scan", { jobId }); }

export interface CleanupRule { stableId: string; platform: string; description: string; provenance: string; risk: string; enabled: boolean; }
export interface CandidateExclusion { relativePath: string; classification: string; reason: string; logicalSizeBytes: number | null; }
export interface CandidateDiscovery { scopeId: string; candidates: CleanupCandidate[]; exclusions: CandidateExclusion[]; excludedCount: number; unknownCount: number; policyVersion: string; }
export interface CleanupCandidate { candidateId: string; ruleId: string; scopeId: string; relativePath: string; logicalSizeBytes: number | null; classification: string; risk: string; reason: string; targetIdentity: string; }
export interface CleanupPreview { previewId: string; scopeId: string; candidateIds: string[]; targetIdentities: string[]; ruleVersion: string; policyVersion: string; sessionId: string; createdAtMs: number; expiresAtMs: number; immutable: boolean; mutationEnabled: boolean; }
export interface ApprovalResult { approved: boolean; reason: string; mutationEnabled: boolean; }
export function getCleanupRuleCatalog(): Promise<CleanupRule[]> { return invoke<CleanupRule[]>("get_cleanup_rule_catalog"); }
export function discoverCleanupCandidates(jobId: string): Promise<CandidateDiscovery> { return invoke<CandidateDiscovery>("discover_cleanup_candidates", { jobId }); }
export function createCleanupPreview(request: { jobId: string; candidateIds: string[]; sessionId: string }): Promise<CleanupPreview> { return invoke<CleanupPreview>("create_cleanup_preview", { request }); }
export function validateCleanupApproval(request: { previewId: string; scopeId: string; sessionId: string; candidateIds: string[]; targetIdentities: string[] }): Promise<ApprovalResult> { return invoke<ApprovalResult>("validate_cleanup_approval", { request }); }
export function getCleanupAuditEvents(): Promise<Array<{ kind: string; outcome: string; reason: string; atMs: number }>> { return invoke("get_cleanup_audit_events"); }
