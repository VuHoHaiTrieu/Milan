use crate::{
    applications,
    assistant::{AssistantRequest, AssistantResponse},
    automation,
    domain::{
        ApplicationReport, ApplicationSummary, BatteryReport, BatterySummary, CapabilityStatus,
        DeviceSnapshot, DiagnosticReport, HealthAssessment, Metric, MetricStatus, NetworkReport,
        NetworkSummary, PlatformCapability, ProcessReport, ResourceReport, ResourceSummary,
        ScanJob, ScanRequest, ScanScope, StorageSummary,
    },
    health, platform, policy, storage,
};
use tauri::Emitter;

#[derive(Clone, Copy, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AssistantMode {
    #[default]
    Device,
    Chat,
    Auto,
}

#[tauri::command]
pub async fn ask_device_assistant(
    window: tauri::WebviewWindow,
    request: AssistantRequest,
    request_id: String,
    use_local_model: Option<bool>,
    model_mode: Option<crate::assistant::agent::ModelMode>,
    interaction_mode: Option<AssistantMode>,
    desktop_selection: Option<crate::assistant::DesktopSelection>,
) -> Result<AssistantResponse, String> {
    use tauri::Manager;
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let guard = AssistantWorker::try_acquire(window.label(), request_id.clone())?;
    let app = window.app_handle().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let started = std::time::Instant::now();
        let mut session = ASSISTANT_SESSION
            .lock()
            .map_err(|_| "worker_unavailable")?
            .clone()
            .unwrap_or_default();
        let selected_model = use_local_model
            .unwrap_or(false)
            .then(|| model_mode.unwrap_or_default());
        let progress = |progress| {
            let _ = window.emit(
                "milan-assistant-progress",
                AssistantProgress {
                    request_id: &request_id,
                    progress,
                },
            );
        };
        let emit = |text: &str| {
            let _ = window.emit(
                "milan-assistant-chat-delta",
                AssistantChatDelta {
                    request_id: &request_id,
                    text,
                },
            );
        };
        let mode = interaction_mode.unwrap_or_default();
        if let Some(selection) = desktop_selection {
            if !matches!(mode, AssistantMode::Auto) {
                return Err("invalid_goal".into());
            }
            #[cfg(windows)]
            {
                let mut response = crate::assistant::agent::desktop_goal::respond(
                    &request,
                    selection,
                    selected_model,
                    || guard.cancelled(),
                    progress,
                )
                .map_err(str::to_owned)?;
                let mut pending = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
                if guard.cancelled() {
                    return Err("stopped".into());
                }
                let language = if request.language() == "vi" {
                    crate::assistant::Language::Vi
                } else {
                    crate::assistant::Language::En
                };
                response.prepare_desktop_draft(language);
                let report_id = PreparedReport::next_id()?;
                if let Some(markdown) =
                    response.prepare_desktop_report(&report_id, request.language())
                {
                    *pending = Some(PreparedReport::new(
                        report_id,
                        markdown,
                        ReportKind::Desktop,
                    ));
                }
                return Ok(response);
            }
            #[cfg(not(windows))]
            {
                let _ = selection;
                return Err("window_picker_unavailable".into());
            }
        }
        let response = match mode {
            AssistantMode::Device => crate::assistant::agent::run(
                request,
                selected_model,
                &mut session,
                &app,
                window.label(),
                || guard.cancelled(),
                progress,
            ),
            AssistantMode::Chat => crate::assistant::agent::converse(
                request,
                selected_model,
                &mut session,
                || guard.cancelled(),
                progress,
                emit,
            ),
            AssistantMode::Auto => crate::assistant::agent::run_auto(
                request,
                selected_model,
                &mut session,
                &app,
                || guard.cancelled(),
                progress,
                emit,
            ),
        };
        #[cfg(windows)]
        let response = {
            let mut response = response;
            if matches!(mode, AssistantMode::Auto) && !guard.cancelled() {
                let mut reviews = STORAGE_REVIEW.lock().map_err(|_| "worker_unavailable")?;
                reviews.pending = None;
                if response.supports_storage_review() {
                    response.bind_storage_review(reviews.issue(std::time::Instant::now())?);
                }
            }
            response
        };
        if !guard.cancelled() {
            *ASSISTANT_SESSION.lock().map_err(|_| "worker_unavailable")? = Some(session);
        }
        if std::env::var_os("MILAN_RUNTIME_TRACE").is_some() {
            eprintln!(
                "[milan.runtime] command=ask_device_assistant elapsed_ms={}",
                started.elapsed().as_millis()
            );
        }
        Ok(response)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[cfg(windows)]
#[tauri::command]
pub(crate) async fn list_assistant_windows(
    window: tauri::WebviewWindow,
) -> Result<crate::assistant::agent::desktop_goal::Choices, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    tauri::async_runtime::spawn_blocking(crate::assistant::agent::desktop_goal::choices)
        .await
        .map_err(|_| "worker_unavailable")?
        .map_err(str::to_owned)
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AssistantProgress<'a> {
    request_id: &'a str,
    progress: crate::assistant::agent::Progress,
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AssistantChatDelta<'a> {
    request_id: &'a str,
    text: &'a str,
}

#[tauri::command]
pub async fn replay_device_inspection(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    readings: Vec<crate::assistant::workflow::SavedRead>,
    language: String,
    request_id: String,
) -> Result<AssistantResponse, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let worker = AssistantWorker::try_acquire(window.label(), request_id.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        let progress = |progress| {
            let _ = window.emit(
                "milan-assistant-progress",
                AssistantProgress {
                    request_id: &request_id,
                    progress,
                },
            );
        };
        crate::assistant::agent::replay_device_inspection(
            readings,
            &language,
            &app,
            || worker.cancelled(),
            progress,
        )
        .map_err(str::to_owned)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn search_public_encyclopedia(
    window: tauri::WebviewWindow,
    query: String,
    language: String,
    request_id: String,
    provider: Option<crate::assistant::research::Provider>,
) -> Result<crate::assistant::research::SearchResults, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        crate::assistant::research::search(&query, &language, provider.unwrap_or_default(), || {
            worker.cancelled()
        })
        .map_err(str::to_owned)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[cfg(windows)]
#[tauri::command]
pub async fn research_public_topic(
    window: tauri::WebviewWindow,
    query: String,
    language: String,
    request_id: String,
    model_mode: crate::assistant::agent::ModelMode,
    coverage: Option<crate::assistant::agent::public_research::Coverage>,
    use_local_model: Option<bool>,
) -> Result<crate::assistant::agent::public_research::Report, String> {
    use crate::assistant::agent::public_research;
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let worker = AssistantWorker::try_acquire(window.label(), request_id.clone())?;
    tauri::async_runtime::spawn_blocking(move || {
        #[derive(Clone, serde::Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Progress<'a> {
            request_id: &'a str,
            step: &'a public_research::Step,
        }

        let mut report = public_research::run(
            &query,
            &language,
            use_local_model.unwrap_or(true).then_some(model_mode),
            coverage.unwrap_or_default(),
            || worker.cancelled(),
            |step| {
                let _ = window.emit(
                    "public-research-step",
                    Progress {
                        request_id: &request_id,
                        step,
                    },
                );
            },
        )
        .map_err(str::to_owned)?;
        let markdown = report.markdown(query.trim());
        let mut pending = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
        if worker.cancelled() {
            return Err("search_stopped".into());
        }
        if let Some(markdown) = markdown {
            let report_id = PreparedReport::next_id()?;
            *pending = Some(PreparedReport::new(
                report_id.clone(),
                markdown,
                ReportKind::PublicTopic,
            ));
            report.report_id = Some(report_id);
        }
        Ok(report)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[cfg(not(windows))]
#[tauri::command]
pub fn research_public_topic() -> Result<(), &'static str> {
    Err("search_unsupported")
}

#[cfg(windows)]
struct PreparedReport {
    id: String,
    effect: crate::assistant::effects::Pending<ReportPayload>,
    kind: ReportKind,
}

#[cfg(windows)]
enum ReportPayload {
    Text(String),
    Binary(Vec<u8>),
}

#[cfg(windows)]
impl PreparedReport {
    fn next_id() -> Result<String, &'static str> {
        static NEXT: Mutex<u64> = Mutex::new(1);
        let mut next = NEXT.lock().map_err(|_| "worker_unavailable")?;
        let id = *next;
        *next = id.checked_add(1).ok_or("worker_unavailable")?;
        Ok(format!("milan-report-{id}"))
    }

    fn new(id: String, markdown: String, kind: ReportKind) -> Self {
        Self::with_payload(id, ReportPayload::Text(markdown), kind)
    }

    fn with_payload(id: String, payload: ReportPayload, kind: ReportKind) -> Self {
        Self {
            id,
            kind,
            effect: crate::assistant::effects::Pending::new(
                payload,
                std::time::Duration::from_secs(600),
            ),
        }
    }

    fn matches(&self, id: &str) -> bool {
        self.id == id && self.effect.current()
    }
}

#[cfg(windows)]
#[derive(Clone, Copy)]
enum ReportKind {
    Rfc,
    PublicTopic,
    Desktop,
    LocalDocuments,
    EditorDraft,
    Reconciliation,
    CombinedLocal,
}

#[cfg(windows)]
impl ReportKind {
    fn allows(self, format: crate::assistant::report_file::ReportFormat) -> bool {
        use crate::assistant::report_file::ReportFormat;
        match format {
            ReportFormat::Text => matches!(self, Self::EditorDraft),
            ReportFormat::Markdown => !matches!(
                self,
                Self::EditorDraft | Self::Reconciliation | Self::CombinedLocal
            ),
            ReportFormat::Docx => !matches!(
                self,
                Self::Desktop | Self::EditorDraft | Self::Reconciliation
            ),
            ReportFormat::Xlsx => matches!(self, Self::Reconciliation),
        }
    }
}

#[cfg(windows)]
static PREPARED_REPORT: Mutex<Option<PreparedReport>> = Mutex::new(None);

#[cfg(windows)]
pub(crate) fn hold_verified_editor_draft(
    text: String,
    stopped: &std::sync::atomic::AtomicBool,
) -> Result<String, &'static str> {
    let mut prepared = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
    if stopped.load(std::sync::atomic::Ordering::Acquire) {
        return Err("stopped");
    }
    let id = PreparedReport::next_id()?;
    *prepared = Some(PreparedReport::new(
        id.clone(),
        text,
        ReportKind::EditorDraft,
    ));
    Ok(id)
}

#[tauri::command]
pub async fn compare_rfc_documents(
    window: tauri::WebviewWindow,
    urls: [String; 2],
    question: String,
    request_id: String,
) -> Result<crate::assistant::research::DocumentComparison, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(windows)]
        {
            *PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")? = None;
        }
        let result =
            crate::assistant::research::compare_documents([&urls[0], &urls[1]], &question, || {
                worker.cancelled()
            })
            .map_err(str::to_owned)?;
        #[cfg(windows)]
        {
            let mut result = result;
            if worker.cancelled() {
                return Err("search_stopped".into());
            }
            if result.has_evidence() {
                let report_id = PreparedReport::next_id()?;
                *PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")? =
                    Some(PreparedReport::new(
                        report_id.clone(),
                        result.markdown(&question),
                        ReportKind::Rfc,
                    ));
                result.report_id = Some(report_id);
            }
            Ok(result)
        }
        #[cfg(not(windows))]
        Ok(result)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn save_rfc_comparison(
    window: tauri::WebviewWindow,
    report_id: String,
    request_id: String,
    language: String,
    format: Option<crate::assistant::report_file::ReportFormat>,
) -> Result<Option<crate::assistant::report_file::SavedReport>, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    {
        let format = format.unwrap_or_default();
        let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
        tauri::async_runtime::spawn_blocking(move || {
            let is_current = |report: &PreparedReport| report.matches(&report_id);
            let kind = PREPARED_REPORT
                .lock()
                .map_err(|_| "worker_unavailable")?
                .as_ref()
                .filter(|report| is_current(report))
                .ok_or("report_expired")?
                .kind;
            if !kind.allows(format) {
                return Err("report_invalid_path".into());
            }
            let title = match (language.as_str(), kind) {
                ("vi", ReportKind::Desktop) => "Lưu quan sát cửa sổ thành tệp mới",
                (_, ReportKind::Desktop) => "Save window observations as a new file",
                ("vi", ReportKind::PublicTopic) => "Lưu báo cáo nguồn thành tệp mới",
                (_, ReportKind::PublicTopic) => "Save the research report as a new file",
                ("vi", ReportKind::Rfc) => "Lưu báo cáo RFC thành tệp mới",
                (_, ReportKind::Rfc) => "Save the RFC report as a new file",
                ("vi", ReportKind::LocalDocuments) => "Lưu kết quả đọc tài liệu thành tệp mới",
                (_, ReportKind::LocalDocuments) => "Save the document findings as a new file",
                ("vi", ReportKind::EditorDraft) => "Lưu bản nháp đã xác minh thành tệp TXT mới",
                (_, ReportKind::EditorDraft) => "Save the verified draft as a new TXT file",
                ("vi", ReportKind::Reconciliation) => "Lưu kết quả đối soát thành tệp Excel mới",
                (_, ReportKind::Reconciliation) => "Save the reconciliation as a new workbook",
                ("vi", ReportKind::CombinedLocal) => "Lưu báo cáo tổng hợp thành tệp Word mới",
                (_, ReportKind::CombinedLocal) => "Save the combined report as a new Word file",
            };
            let stem = match kind {
                ReportKind::Desktop => "milan-window-observations",
                ReportKind::LocalDocuments => "milan-document-findings",
                ReportKind::EditorDraft => "milan-editor-draft",
                ReportKind::Reconciliation => "milan-reconciliation",
                ReportKind::CombinedLocal => "milan-combined-report",
                ReportKind::PublicTopic | ReportKind::Rfc => "milan-research",
            };
            let filename = format!("{stem}.{}", format.extension());
            let Some(path) = select_new_report_path(
                &window,
                title,
                &filename,
                format.filter_name(),
                format.extension(),
            )?
            else {
                return Ok(None);
            };
            let effect = {
                let mut prepared = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
                if worker.cancelled() {
                    return Err("search_stopped".into());
                }
                prepared
                    .take_if(|report| is_current(report))
                    .ok_or("report_expired")?
                    .effect
            };
            use crate::assistant::effects::Failure;
            effect
                .approve((path, format))
                .execute(
                    || worker.cancelled(),
                    |payload, (path, format), gate| {
                        let before_write = || gate().map_err(Failure::code);
                        match payload {
                            ReportPayload::Text(text) => {
                                crate::assistant::report_file::write_new_report(
                                    &path,
                                    &text,
                                    format,
                                    before_write,
                                )
                            }
                            ReportPayload::Binary(bytes) => {
                                crate::assistant::report_file::write_checked_file(
                                    &path,
                                    format.extension(),
                                    &bytes,
                                    before_write,
                                )
                            }
                        }
                        .map_err(|error| {
                            if error == "report_incomplete_file" {
                                Failure::Unverified(error)
                            } else {
                                Failure::NotApplied(error)
                            }
                        })
                    },
                )
                .map(Some)
                .map_err(|error| error.code().to_owned())
        })
        .await
        .map_err(|_| "worker_unavailable".to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (report_id, request_id, language, format);
        Err("search_unsupported".into())
    }
}

#[cfg(windows)]
#[tauri::command]
pub async fn reconcile_workbooks(
    window: tauri::WebviewWindow,
    sources: Vec<crate::workbook_reconciliation::Source>,
    key: String,
    field: String,
    language: String,
    request_id: String,
) -> Result<crate::workbook_reconciliation::Preview, String> {
    use crate::assistant::Language;
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let language = match language.as_str() {
        "vi" => Language::Vi,
        "en" => Language::En,
        _ => return Err("workbook_invalid_source".into()),
    };
    let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (mut result, bytes) =
            crate::workbook_reconciliation::reconcile(&sources, &key, &field, language, || {
                worker.cancelled()
            })?;
        let mut pending = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
        if worker.cancelled() {
            return Err("workbook_stopped".into());
        }
        let id = PreparedReport::next_id()?;
        *pending = Some(PreparedReport::with_payload(
            id.clone(),
            ReportPayload::Binary(bytes),
            ReportKind::Reconciliation,
        ));
        result.report_id = id;
        Ok(result)
    })
    .await
    .map_err(|_| "worker_unavailable".to_owned())?
}

#[cfg(not(windows))]
#[tauri::command]
pub fn reconcile_workbooks() -> Result<(), &'static str> {
    Err("workbook_unsupported")
}

#[cfg(windows)]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LocalTaskPreview {
    status: milan_agent_core::runtime::Status,
    observations: milan_agent_core::runtime::Observations,
    receipts: Vec<milan_agent_core::runtime::Receipt>,
    report_id: Option<String>,
}

#[cfg(windows)]
#[tauri::command]
pub(crate) async fn compose_local_task(
    window: tauri::WebviewWindow,
    mut task: milan_agent_core::runtime::Request,
    request_id: String,
) -> Result<LocalTaskPreview, String> {
    use milan_agent_core::runtime::{self, Deliverable, Format, Status};

    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    // Only the Word deliverable has a save control in this surface.
    task.goal.deliverables = vec![Deliverable::WordReport];
    let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        *PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")? = None;
        let result = runtime::run(task, || worker.cancelled())?;
        let mut pending = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
        if worker.cancelled() || result.status == Status::Stopped {
            return Err("workbook_stopped".into());
        }
        let mut report_id = None;
        if result.status == Status::Complete {
            let artifact = result
                .artifacts
                .into_iter()
                .find(|item| item.format == Format::Docx)
                .ok_or("agent_output_unreadable")?;
            let id = PreparedReport::next_id()?;
            *pending = Some(PreparedReport::with_payload(
                id.clone(),
                ReportPayload::Binary(artifact.bytes),
                ReportKind::CombinedLocal,
            ));
            report_id = Some(id);
        }
        Ok(LocalTaskPreview {
            status: result.status,
            observations: result.observations,
            receipts: result.receipts,
            report_id,
        })
    })
    .await
    .map_err(|_| "worker_unavailable".to_owned())?
}

#[cfg(not(windows))]
#[tauri::command]
pub(crate) fn compose_local_task() -> Result<(), &'static str> {
    Err("workbook_unsupported")
}

#[cfg(windows)]
fn select_new_report_path(
    window: &tauri::WebviewWindow,
    title: &str,
    filename: &str,
    format: &str,
    extension: &str,
) -> Result<Option<std::path::PathBuf>, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    let mut dialog = window
        .dialog()
        .file()
        .set_title(title)
        .set_file_name(filename)
        .add_filter(format, &[extension])
        .set_parent(window);
    if let Some(profile) = window.try_state::<crate::desktop_profile::DesktopProfile>() {
        let directory = profile.storage.path.to_string_lossy();
        dialog = dialog.set_directory(directory.strip_prefix(r"\\?\").unwrap_or(&directory));
    }
    dialog
        .blocking_save_file()
        .map(|file| {
            file.into_path()
                .map_err(|_| "report_invalid_path".to_owned())
        })
        .transpose()
}

#[tauri::command]
pub async fn inspect_local_documents(
    window: tauri::WebviewWindow,
    documents: Vec<crate::assistant::knowledge::LocalDocument>,
    question: String,
    request_id: String,
    report_language: Option<String>,
    document_goal: Option<bool>,
) -> Result<Vec<crate::assistant::knowledge::LocalReading>, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
    tauri::async_runtime::spawn_blocking(move || {
        #[cfg(not(windows))]
        let _ = report_language;
        let cancelled = || worker.cancelled();
        let reading = if document_goal.unwrap_or(false) {
            crate::assistant::knowledge::inspect_document_goal(documents, &question, cancelled)?
        } else {
            crate::assistant::knowledge::inspect_local(documents, &question, cancelled)?
        };
        #[cfg(windows)]
        let reading = {
            let mut reading = reading;
            if let Some(language) = report_language {
                let language = match language.as_str() {
                    "vi" => crate::assistant::Language::Vi,
                    "en" => crate::assistant::Language::En,
                    _ => return Err("knowledge_invalid_document".into()),
                };
                let mut pending = PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")?;
                if worker.cancelled() {
                    return Err("knowledge_stopped".into());
                }
                *pending = None;
                if let Some(markdown) =
                    crate::assistant::knowledge::prepare_report(&reading, &question, language)
                    && let Some(first) = reading.first_mut()
                {
                    let report_id = PreparedReport::next_id()?;
                    *pending = Some(PreparedReport::new(
                        report_id.clone(),
                        markdown,
                        ReportKind::LocalDocuments,
                    ));
                    first.report_id = Some(report_id);
                }
            }
            reading
        };
        if worker.cancelled() {
            return Err("knowledge_stopped".into());
        }
        Ok(reading)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn image_ocr_languages(
    window: tauri::WebviewWindow,
) -> Result<Vec<&'static str>, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(crate::assistant::image_ocr::languages)
        .await
        .map_err(|_| "worker_unavailable")?
        .map_err(str::to_owned);
    #[cfg(not(windows))]
    Err("ocr_unsupported".into())
}

#[tauri::command]
pub async fn inspect_pdf_page(
    window: tauri::WebviewWindow,
    request: tauri::ipc::Request<'_>,
) -> Result<crate::assistant::image_ocr::PdfReading, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    {
        use crate::assistant::pdf_ocr::{recognize_page, validate};

        let header = |name| {
            request
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
        };
        let page = header("x-milan-pdf-page")
            .and_then(|value| value.parse::<u32>().ok())
            .ok_or("pdf_invalid_page")?;
        let language = match header("x-milan-ocr-language") {
            Some("vi") => "vi",
            Some("en") => "en",
            _ => return Err("ocr_invalid_language".into()),
        };
        let tauri::ipc::InvokeBody::Raw(body) = request.body() else {
            return Err("pdf_invalid_document".into());
        };
        validate(body, page)?;
        let request_id = header("x-milan-ocr-request").ok_or("pdf_invalid_document")?;
        let worker = AssistantWorker::try_acquire(window.label(), request_id.into())?;
        let bytes = body.clone();
        tauri::async_runtime::spawn_blocking(move || {
            recognize_page(&bytes, page, language, || worker.cancelled()).map_err(str::to_owned)
        })
        .await
        .map_err(|_| "worker_unavailable".to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = request;
        Err("ocr_unsupported".into())
    }
}

#[tauri::command]
pub async fn inspect_image_text(
    window: tauri::WebviewWindow,
    request: tauri::ipc::Request<'_>,
) -> Result<crate::assistant::image_ocr::OcrReading, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    {
        use crate::assistant::image_ocr::{recognize, validate_bitmap};

        let header = |name| {
            request
                .headers()
                .get(name)
                .and_then(|value| value.to_str().ok())
                .ok_or("ocr_invalid_image")
        };
        let dimension = |name| {
            header(name)?
                .parse::<u32>()
                .map_err(|_| "ocr_invalid_image")
        };
        let width = dimension("x-milan-ocr-width")?;
        let height = dimension("x-milan-ocr-height")?;
        let language = match header("x-milan-ocr-language")? {
            "vi" => "vi",
            "en" => "en",
            _ => return Err("ocr_invalid_language".into()),
        };
        let tauri::ipc::InvokeBody::Raw(body) = request.body() else {
            return Err("ocr_invalid_image".into());
        };
        validate_bitmap(width, height, body.len())?;
        let worker =
            AssistantWorker::try_acquire(window.label(), header("x-milan-ocr-request")?.into())?;
        let pixels = body.clone();
        tauri::async_runtime::spawn_blocking(move || {
            recognize(width, height, &pixels, language, || worker.cancelled())
        })
        .await
        .map_err(|_| "worker_unavailable")?
        .map_err(str::to_owned)
    }
    #[cfg(not(windows))]
    {
        let _ = request;
        Err("ocr_unsupported".into())
    }
}

#[tauri::command]
pub fn assistant_model_status(
    window: tauri::WebviewWindow,
    model_mode: Option<crate::assistant::agent::ModelMode>,
) -> &'static str {
    if window.label() == "main" {
        crate::assistant::agent::model_status(model_mode.unwrap_or_default())
    } else {
        "unsupported"
    }
}

#[tauri::command]
pub fn assistant_model_catalog(
    window: tauri::WebviewWindow,
) -> Vec<crate::assistant::agent::ModelInstallation> {
    if window.label() == "main" {
        crate::assistant::agent::model_catalog()
    } else {
        Vec::new()
    }
}

#[tauri::command]
pub fn assistant_model_installation(
    window: tauri::WebviewWindow,
) -> Option<crate::assistant::agent::ModelInstallation> {
    if window.label() == "main" {
        crate::assistant::agent::model_installation()
    } else {
        None
    }
}

#[tauri::command]
pub fn stop_assistant_model(window: tauri::WebviewWindow) -> bool {
    if window.label() != "main" {
        return false;
    }
    let stopped = crate::assistant::agent::stop_model();
    if stopped
        && let Ok(active) = ASSISTANT_ACTIVE.lock()
        && let Some(run) = active.as_ref().filter(|run| run.window == window.label())
    {
        run.cancelled.store(true, Ordering::Release);
    }
    stopped
}

#[tauri::command]
pub fn clear_assistant_context(
    window: tauri::WebviewWindow,
    restored: Option<Vec<crate::assistant::ArchivedChatTurn>>,
) -> Result<(), &'static str> {
    if window.label() != "main" {
        return Err("assistant_invalid_window");
    }
    let active = ASSISTANT_ACTIVE.lock().map_err(|_| "worker_unavailable")?;
    if active.is_some() {
        return Err("assistant_busy");
    }
    let session = restored
        .map(crate::assistant::agent::Conversation::from_archive)
        .transpose()?;
    crate::assistant::local_actions::clear_window(window.label())?;
    crate::assistant::tasks::revoke()?;
    #[cfg(windows)]
    {
        *PREPARED_REPORT.lock().map_err(|_| "worker_unavailable")? = None;
        STORAGE_REVIEW
            .lock()
            .map_err(|_| "worker_unavailable")?
            .pending = None;
    }
    *ASSISTANT_SESSION.lock().map_err(|_| "worker_unavailable")? = session;
    crate::assistant::agent::stop_model();
    Ok(())
}

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

struct AssistantRun {
    window: String,
    request_id: String,
    cancelled: Arc<AtomicBool>,
}

static ASSISTANT_ACTIVE: Mutex<Option<AssistantRun>> = Mutex::new(None);
static ASSISTANT_SESSION: Mutex<Option<crate::assistant::agent::Conversation>> = Mutex::new(None);

struct AssistantWorker(Arc<AtomicBool>);

impl AssistantWorker {
    fn try_acquire(window: &str, request_id: String) -> Result<Self, String> {
        if request_id.len() != 36
            || !request_id.bytes().enumerate().all(|(index, byte)| {
                if matches!(index, 8 | 13 | 18 | 23) {
                    byte == b'-'
                } else {
                    byte.is_ascii_hexdigit()
                }
            })
        {
            return Err("assistant_invalid_request".into());
        }
        let mut active = ASSISTANT_ACTIVE.lock().map_err(|_| "worker_unavailable")?;
        if active.is_some() {
            return Err("assistant_busy".into());
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *active = Some(AssistantRun {
            window: window.into(),
            request_id,
            cancelled: cancelled.clone(),
        });
        Ok(Self(cancelled))
    }

    fn cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

impl Drop for AssistantWorker {
    fn drop(&mut self) {
        if let Ok(mut active) = ASSISTANT_ACTIVE.lock() {
            *active = None;
        }
    }
}

#[tauri::command]
pub fn cancel_assistant_request(window: tauri::WebviewWindow, request_id: String) -> bool {
    let Ok(active) = ASSISTANT_ACTIVE.lock() else {
        return false;
    };
    let Some(run) = active
        .as_ref()
        .filter(|run| run.window == window.label() && run.request_id == request_id)
    else {
        return false;
    };
    run.cancelled.store(true, Ordering::Release);
    #[cfg(windows)]
    if let Ok(mut pending) = PREPARED_REPORT.lock() {
        let _ = pending.take_if(|report| report.id == request_id);
    }
    crate::assistant::agent::stop_active_model();
    true
}

#[tauri::command]
pub fn confirm_milan_action(
    window: tauri::WebviewWindow,
    preview_id: String,
    accepted: bool,
) -> Result<Option<crate::assistant::local_actions::LocalChange>, String> {
    crate::assistant::local_actions::approve(window.label(), &preview_id)
        .map(|change| accepted.then_some(change))
        .ok_or_else(|| "approval_unavailable".into())
}
fn get_diagnostic_report_sync(app: &tauri::AppHandle) -> Result<DiagnosticReport, String> {
    let snapshot =
        platform::collect_system_snapshot_with_app(Some(app)).map_err(|error| error.to_string())?;
    diagnostic_report_from_snapshot(app, &snapshot)
}

pub(crate) fn diagnostic_report_from_snapshot(
    app: &tauri::AppHandle,
    snapshot: &DeviceSnapshot,
) -> Result<DiagnosticReport, String> {
    let process = platform::collect_process_report().map_err(|error| error.to_string())?;
    let resources =
        crate::resources::collect_with_snapshot(snapshot).map_err(|error| error.to_string())?;
    let battery = crate::battery::report(Some(app)).map_err(|error| error.to_string())?;
    let network = platform::collect_network_report().map_err(|error| error.to_string())?;
    let applications = applications::collect_application_report(Some(app.clone()))
        .map_err(|error| error.to_string())?;
    let health = health::assess_with_intelligence(snapshot, Some(&process), Some(&resources));
    let mut capabilities = health::capabilities(snapshot);
    capabilities.extend(battery.capabilities.clone());
    capabilities.extend(resources.capabilities.clone());
    capabilities.push(capability_for_status(
        "network",
        &network.status,
        "Local interface counters are read-only",
    ));
    capabilities.push(capability_for_status(
        "applications",
        &applications.status,
        "Application metadata is bounded and read-only",
    ));
    let mut report = DiagnosticReport {
        schema_version: 1,
        generated_at_ms: snapshot.collected_at_ms,
        capabilities,
        health: health.clone(),
        snapshot: snapshot.clone(),
        battery_summary: battery_summary(&battery),
        resource_summary: resource_summary(&resources),
        network_summary: network_summary(&network, &resources),
        application_summary: application_summary(&applications),
        process_summary: health.process_summary.clone(),
        storage_summary: storage_summary(snapshot),
        recommendations: health.typed_recommendations.clone(),
        automation: Vec::new(),
    };
    report.automation = automation::evaluate(&report);
    Ok(report)
}

#[tauri::command]
pub async fn get_system_snapshot(app: tauri::AppHandle) -> Result<DeviceSnapshot, String> {
    let trace = std::env::var_os("MILAN_RUNTIME_TRACE").is_some();
    let started = std::time::Instant::now();
    if trace {
        eprintln!("[milan.runtime] command=get_system_snapshot phase=start");
    }
    tauri::async_runtime::spawn_blocking(move || {
        let result = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string());
        if trace {
            eprintln!(
                "[milan.runtime] command=get_system_snapshot phase=end elapsed_ms={}",
                started.elapsed().as_millis()
            );
        }
        result
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn evaluate_milan_signal(
    app: tauri::AppHandle,
    condition: automation::SignalCondition,
) -> Result<automation::SignalObservation, String> {
    if !condition.valid() {
        return Err("invalid_condition".into());
    }
    static SIGNAL_BUSY: AtomicBool = AtomicBool::new(false);
    struct SignalGuard;
    impl Drop for SignalGuard {
        fn drop(&mut self) {
            SIGNAL_BUSY.store(false, Ordering::Release);
        }
    }
    SIGNAL_BUSY
        .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        .map_err(|_| "signal_busy".to_string())?;
    let guard = SignalGuard;
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = guard;
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|_| "collector_unavailable".to_string())?;
        Ok(automation::observe_condition(&snapshot, condition))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_battery_report(app: tauri::AppHandle) -> Result<BatteryReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        crate::battery::report(Some(&app)).map_err(|error| error.to_string())
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_device_capabilities(
    app: tauri::AppHandle,
) -> Result<Vec<PlatformCapability>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string())?;
        Ok(health::capabilities(&snapshot))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_health_assessment(app: tauri::AppHandle) -> Result<HealthAssessment, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let snapshot = platform::collect_system_snapshot_with_app(Some(&app))
            .map_err(|error| error.to_string())?;
        let process = platform::collect_process_report().map_err(|error| error.to_string())?;
        let resources = crate::resources::collect(Some(&app)).map_err(|error| error.to_string())?;
        Ok(health::assess_with_intelligence(
            &snapshot,
            Some(&process),
            Some(&resources),
        ))
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_diagnostic_report(app: tauri::AppHandle) -> Result<DiagnosticReport, String> {
    tauri::async_runtime::spawn_blocking(move || get_diagnostic_report_sync(&app))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

fn capability_for_status(id: &str, status: &MetricStatus, evidence: &str) -> PlatformCapability {
    let mapped = match status {
        MetricStatus::Available => CapabilityStatus::Supported,
        MetricStatus::PartiallySupported => CapabilityStatus::PartiallySupported,
        MetricStatus::Unsupported => CapabilityStatus::Unsupported,
        MetricStatus::Error => CapabilityStatus::Error,
        MetricStatus::Unavailable => CapabilityStatus::Unavailable,
    };
    PlatformCapability {
        id: id.into(),
        status: mapped,
        evidence: evidence.into(),
        reason: None,
    }
}

fn battery_summary(report: &BatteryReport) -> BatterySummary {
    BatterySummary {
        collected_at_ms: report.collected_at_ms,
        present: report.battery.present.clone(),
        level_percent: report.battery.level_percent.clone(),
        charging_source: report.battery.charging_source.clone(),
        health_status: report.battery.health_status.clone(),
        capability: report
            .capabilities
            .iter()
            .find(|item| item.id == "battery")
            .cloned()
            .unwrap_or_else(|| {
                capability_for_status(
                    "battery",
                    &report.battery.present.status,
                    "Battery capability evidence",
                )
            }),
    }
}

fn resource_summary(report: &ResourceReport) -> ResourceSummary {
    ResourceSummary {
        collected_at_ms: report.collected_at_ms,
        history_count: report.history.len() as u32,
        capabilities: report.capabilities.clone(),
        recommendations: report.recommendations.clone(),
    }
}

fn network_summary(report: &NetworkReport, resources: &ResourceReport) -> NetworkSummary {
    NetworkSummary {
        collected_at_ms: report.collected_at_ms,
        interface_count: report.interfaces.len() as u32,
        receive_bytes_per_second: resources.sample.network_receive_bytes_per_second.clone(),
        transmit_bytes_per_second: resources.sample.network_transmit_bytes_per_second.clone(),
        capability: capability_for_status(
            "network",
            &report.status,
            "Network rates are derived from local counter deltas",
        ),
    }
}

fn application_summary(report: &ApplicationReport) -> ApplicationSummary {
    ApplicationSummary {
        collected_at_ms: report.collected_at_ms,
        observed_count: report.observed_count,
        returned_count: report.returned_count,
        inaccessible_count: report.inaccessible_count,
        truncated: report.truncated,
        capability: capability_for_status(
            "applications",
            &report.status,
            "Bounded read-only application metadata",
        ),
    }
}

pub(crate) fn storage_summary(snapshot: &DeviceSnapshot) -> StorageSummary {
    let total_bytes = aggregate_metric(
        snapshot.storage.iter().map(|volume| &volume.total_bytes),
        "storage total is incomplete",
    );
    let available_bytes = aggregate_metric(
        snapshot
            .storage
            .iter()
            .map(|volume| &volume.available_bytes),
        "storage availability is incomplete",
    );
    StorageSummary {
        collected_at_ms: snapshot.collected_at_ms,
        volume_count: snapshot.storage.len() as u32,
        total_bytes,
        available_bytes,
        capability: if snapshot.storage.is_empty() {
            PlatformCapability {
                id: "storage".into(),
                status: CapabilityStatus::Unavailable,
                evidence: "No storage volume was reported".into(),
                reason: Some("no_storage_volume".into()),
            }
        } else {
            PlatformCapability {
                id: "storage".into(),
                status: CapabilityStatus::Supported,
                evidence: format!("{} storage volume(s) reported", snapshot.storage.len()),
                reason: None,
            }
        },
    }
}

fn aggregate_metric<'a, I>(metrics: I, reason: &str) -> Metric<u64>
where
    I: Iterator<Item = &'a Metric<u64>>,
{
    let mut total = 0u64;
    let mut count = 0usize;
    for metric in metrics {
        let Some(value) = metric.value else {
            return Metric::unavailable(reason);
        };
        total = total.saturating_add(value);
        count += 1;
    }
    if count == 0 {
        Metric::unavailable(reason)
    } else {
        Metric::available(total)
    }
}

#[tauri::command]
pub async fn get_process_report() -> Result<ProcessReport, String> {
    tauri::async_runtime::spawn_blocking(platform::collect_process_report)
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_network_report() -> Result<NetworkReport, String> {
    tauri::async_runtime::spawn_blocking(platform::collect_network_report)
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_resource_report(app: tauri::AppHandle) -> Result<ResourceReport, String> {
    tauri::async_runtime::spawn_blocking(move || crate::resources::collect(Some(&app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
        .map_err(|error| error.to_string())
}

#[tauri::command]
pub async fn get_application_report(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<ApplicationInventory, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let report = applications::collect_application_report(Some(app))
            .map_err(|error| error.to_string())?;
        #[cfg(windows)]
        let workbook_id = (window.label() == "main")
            .then(|| crate::application_workbook::prepare(&report))
            .flatten()
            .map(|preview| preview.id);
        #[cfg(not(windows))]
        let workbook_id = {
            let _ = window;
            None
        };
        Ok(ApplicationInventory {
            report,
            workbook_id,
        })
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())?
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationInventory {
    #[serde(flatten)]
    report: ApplicationReport,
    #[serde(skip_serializing_if = "Option::is_none")]
    workbook_id: Option<u32>,
}

#[tauri::command]
pub async fn save_application_workbook(
    window: tauri::WebviewWindow,
    workbook_id: u32,
    request_id: String,
    language: PickerLanguage,
) -> Result<Option<crate::assistant::report_file::SavedReport>, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    {
        let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
        tauri::async_runtime::spawn_blocking(move || {
            let snapshot = crate::application_workbook::get(workbook_id)?;
            let vi = matches!(language, PickerLanguage::Vi);
            let title = if vi {
                "Lưu bảng dung lượng ứng dụng"
            } else {
                "Save installed application sizes"
            };
            let Some(path) =
                select_new_report_path(&window, title, "milan-applications.xlsx", "Excel", "xlsx")?
            else {
                return Ok(None);
            };
            let contents = snapshot.encode(vi)?;
            crate::application_workbook::get(workbook_id)?;
            if worker.cancelled() {
                return Err("search_stopped".into());
            }
            crate::assistant::report_file::write_new_file(&path, "xlsx", &contents)
                .map(Some)
                .map_err(str::to_owned)
        })
        .await
        .map_err(|_| "worker_unavailable".to_owned())?
    }
    #[cfg(not(windows))]
    {
        let _ = (workbook_id, request_id, language);
        Err("search_unsupported".into())
    }
}

#[tauri::command]
pub fn get_storage_capabilities() -> Vec<String> {
    storage::capabilities()
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PickerLanguage {
    Vi,
    En,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowsPickerRequest {
    language: PickerLanguage,
}

#[cfg(windows)]
#[derive(Default)]
struct StorageReview {
    next: u64,
    pending: Option<(String, std::time::Instant)>,
}

#[cfg(windows)]
impl StorageReview {
    fn issue(&mut self, now: std::time::Instant) -> Result<String, &'static str> {
        self.next = self.next.checked_add(1).ok_or("worker_unavailable")?;
        let id = format!("milan-storage-review-{}", self.next);
        self.pending = Some((id.clone(), now + std::time::Duration::from_secs(600)));
        Ok(id)
    }

    fn verify(&self, id: &str, now: std::time::Instant) -> Result<(), &'static str> {
        if !self
            .pending
            .as_ref()
            .is_some_and(|(current, expiry)| current == id && now < *expiry)
        {
            return Err("storage_review_expired");
        }
        Ok(())
    }
}

#[cfg(windows)]
static STORAGE_REVIEW: Mutex<StorageReview> = Mutex::new(StorageReview {
    next: 0,
    pending: None,
});

#[cfg(all(test, windows))]
#[test]
fn storage_review_rejects_wrong_expired_and_replaced_tickets() {
    use std::time::{Duration, Instant};
    let mut review = StorageReview::default();
    let now = Instant::now();
    let first = review.issue(now).unwrap();
    assert_eq!(review.verify(&first, now), Ok(()));
    assert_eq!(review.verify("wrong", now), Err("storage_review_expired"));
    assert_eq!(
        review.verify(&first, now + Duration::from_secs(600)),
        Err("storage_review_expired")
    );
    let second = review.issue(now).unwrap();
    assert_eq!(review.verify(&first, now), Err("storage_review_expired"));
    assert_eq!(review.verify(&second, now), Ok(()));
    review.pending = None;
    assert_eq!(review.verify(&second, now), Err("storage_review_expired"));
}

#[cfg(windows)]
fn pick_windows_folder(
    window: &tauri::WebviewWindow,
    title: &str,
    use_profile: bool,
) -> Result<Option<std::path::PathBuf>, String> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    static PICKER: Mutex<()> = Mutex::new(());
    let _dialog = PICKER.try_lock().map_err(|_| "picker_error")?;
    let dialog = window.dialog().file().set_title(title).set_parent(window);
    let dialog = if use_profile
        && let Some(profile) = window.try_state::<crate::desktop_profile::DesktopProfile>()
    {
        let directory = profile.storage.path.to_string_lossy();
        dialog.set_directory(directory.strip_prefix(r"\\?\").unwrap_or(&directory))
    } else {
        dialog
    };
    dialog
        .blocking_pick_folder()
        .map(|selected| selected.into_path().map_err(|_| "invalid_scope".into()))
        .transpose()
}

#[tauri::command]
pub async fn start_assistant_storage_review(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
    review_id: String,
    request_id: String,
    language: PickerLanguage,
) -> Result<Option<ScanJob>, String> {
    if window.label() != "main" {
        return Err("assistant_invalid_window".into());
    }
    #[cfg(windows)]
    {
        let worker = AssistantWorker::try_acquire(window.label(), request_id)?;
        tauri::async_runtime::spawn_blocking(move || {
            STORAGE_REVIEW
                .lock()
                .map_err(|_| "worker_unavailable")?
                .verify(&review_id, std::time::Instant::now())?;
            let title = match language {
                PickerLanguage::Vi => "Chọn thư mục để đánh giá lưu trữ",
                PickerLanguage::En => "Choose a folder for the storage review",
            };
            let Some(path) = pick_windows_folder(&window, title, true)? else {
                return Ok(None);
            };
            if worker.cancelled() {
                return Ok(None);
            }
            let mut review = STORAGE_REVIEW.lock().map_err(|_| "worker_unavailable")?;
            review.verify(&review_id, std::time::Instant::now())?;
            let scope = storage::register_selected_windows_scope(&path)?;
            review.verify(&review_id, std::time::Instant::now())?;
            let job = storage::start_scan(
                ScanRequest {
                    scope_id: scope.scope_id,
                    top_n: 20,
                    search: None,
                },
                Some(app),
            )?;
            review.pending = None;
            Ok(Some(job))
        })
        .await
        .map_err(|_| "worker_unavailable".to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (app, review_id, request_id, language);
        Err("unsupported_scope".into())
    }
}

#[tauri::command]
pub async fn request_windows_scan_scope(
    window: tauri::WebviewWindow,
    request: WindowsPickerRequest,
) -> Result<Option<ScanScope>, String> {
    #[cfg(windows)]
    {
        if window.label() != "main" {
            return Err("picker_error".into());
        }
        tauri::async_runtime::spawn_blocking(move || {
            let title = match request.language {
                PickerLanguage::Vi => "Chọn thư mục để phân tích",
                PickerLanguage::En => "Choose a folder to analyze",
            };
            pick_windows_folder(&window, title, false)?
                .as_deref()
                .map(storage::register_selected_windows_scope)
                .transpose()
        })
        .await
        .map_err(|_| "worker_unavailable".to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (window, request.language);
        Err("unsupported_scope".into())
    }
}

#[tauri::command]
pub async fn request_android_scan_scope(app: tauri::AppHandle) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || platform::request_android_storage_picker(&app))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn poll_android_scan_scope(app: tauri::AppHandle) -> Result<PickerOutcome, String> {
    #[derive(serde::Deserialize)]
    struct NativePicker {
        status: String,
        uri: Option<String>,
    }
    let json = tauri::async_runtime::spawn_blocking(move || {
        platform::take_android_storage_picker_result(&app)
    })
    .await
    .map_err(|_| "worker_unavailable".to_string())??
    .ok_or("picker_error")?;
    let native: NativePicker = serde_json::from_str(&json).map_err(|_| "picker_error")?;
    if !["idle", "pending", "selected", "cancelled", "error"].contains(&native.status.as_str()) {
        return Err("picker_error".into());
    }
    let scope = if native.status == "selected" {
        Some(storage::register_android_scope(
            native.uri.ok_or("picker_error")?,
        )?)
    } else {
        None
    };
    Ok(PickerOutcome {
        status: native.status,
        scope,
    })
}

#[derive(serde::Serialize)]
pub struct PickerOutcome {
    status: String,
    scope: Option<ScanScope>,
}

#[tauri::command]
pub async fn start_storage_scan(
    app: tauri::AppHandle,
    request: ScanRequest,
) -> Result<ScanJob, String> {
    tauri::async_runtime::spawn_blocking(move || storage::start_scan(request, Some(app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_storage_scan(app: tauri::AppHandle, job_id: String) -> Result<ScanJob, String> {
    tauri::async_runtime::spawn_blocking(move || storage::get_job(&job_id, Some(&app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub async fn save_storage_snapshot(
    app: tauri::AppHandle,
    job_id: String,
) -> Result<storage::StorageSnapshot, String> {
    tauri::async_runtime::spawn_blocking(move || storage::save_snapshot(&app, &job_id))
        .await
        .map_err(|_| "snapshot_storage_unavailable".to_string())?
}

#[tauri::command]
pub async fn get_storage_snapshot_history(
    app: tauri::AppHandle,
) -> Result<Vec<storage::StorageSnapshot>, String> {
    tauri::async_runtime::spawn_blocking(move || storage::snapshot_history(&app))
        .await
        .map_err(|_| "snapshot_storage_unavailable".to_string())?
}

#[tauri::command]
pub async fn snapshot_storage_info(
    app: tauri::AppHandle,
    window: tauri::WebviewWindow,
) -> Result<storage::SnapshotStorageInfo, String> {
    if window.label() != "main" {
        return Err("app_data_unavailable".into());
    }
    tauri::async_runtime::spawn_blocking(move || storage::snapshot_storage_info(&app))
        .await
        .map_err(|_| "snapshot_storage_unavailable".to_string())?
}

#[tauri::command]
pub async fn clear_storage_snapshot_history(
    app: tauri::AppHandle,
    request: ClearStorageSnapshotHistoryRequest,
) -> Result<(), String> {
    if !policy::validate_app_history_clear(&request.action_id, &request.confirmation) {
        return Err("explicit_confirmation_required".into());
    }
    tauri::async_runtime::spawn_blocking(move || storage::clear_snapshot_history(&app))
        .await
        .map_err(|_| "snapshot_storage_unavailable".to_string())?
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClearStorageSnapshotHistoryRequest {
    pub action_id: String,
    pub confirmation: String,
}

#[tauri::command]
pub async fn cancel_storage_scan(app: tauri::AppHandle, job_id: String) -> Result<ScanJob, String> {
    tauri::async_runtime::spawn_blocking(move || storage::cancel_job(&job_id, Some(&app)))
        .await
        .map_err(|_| "worker_unavailable".to_string())?
}

#[tauri::command]
pub fn get_cleanup_rule_catalog() -> Vec<policy::RuleDefinition> {
    policy::catalog()
}

#[tauri::command]
pub fn discover_cleanup_candidates(job_id: String) -> Result<policy::CandidateDiscovery, String> {
    policy::discover(&job_id)
}

#[tauri::command]
pub fn create_cleanup_preview(
    request: policy::PreviewRequest,
) -> Result<policy::CleanupPreview, String> {
    policy::create_preview(request)
}

#[tauri::command]
pub fn validate_cleanup_approval(request: policy::ApprovalRequest) -> policy::ApprovalResult {
    policy::validate_approval(request)
}

#[tauri::command]
pub fn get_cleanup_audit_events() -> Vec<policy::AuditEvent> {
    policy::audit_events()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn replacing_a_prepared_report_never_reuses_its_approval_id() {
        let first_id = PreparedReport::next_id().unwrap();
        let second_id = PreparedReport::next_id().unwrap();
        let first = PreparedReport::new(
            first_id.clone(),
            "First result".into(),
            ReportKind::LocalDocuments,
        );
        let second = PreparedReport::new(
            second_id.clone(),
            "Second result".into(),
            ReportKind::LocalDocuments,
        );
        assert!(first.matches(&first_id));
        assert!(second.matches(&second_id));
        assert!(!second.matches(&first_id));
        use crate::assistant::report_file::ReportFormat;
        assert!(ReportKind::EditorDraft.allows(ReportFormat::Text));
        assert!(!ReportKind::Desktop.allows(ReportFormat::Text));
        assert!(!ReportKind::LocalDocuments.allows(ReportFormat::Text));
        assert!(!ReportKind::EditorDraft.allows(ReportFormat::Markdown));
        assert!(!ReportKind::EditorDraft.allows(ReportFormat::Docx));
    }

    #[test]
    fn windows_picker_ipc_accepts_only_the_ui_language() {
        assert!(serde_json::from_str::<WindowsPickerRequest>(r#"{"language":"vi"}"#).is_ok());
        assert!(serde_json::from_str::<WindowsPickerRequest>(r#"{"language":"fr"}"#).is_err());
        assert!(
            serde_json::from_str::<WindowsPickerRequest>(r#"{"language":"vi","path":"fixture"}"#)
                .is_err()
        );
    }

    #[test]
    fn incomplete_storage_is_not_reported_as_zero_or_partial_total() {
        let metrics = [Metric::available(10_u64), Metric::unavailable("permission")];
        let result = aggregate_metric(metrics.iter(), "incomplete");
        assert!(result.value.is_none());
        assert!(matches!(result.status, MetricStatus::Unavailable));
        assert_eq!(result.reason.as_deref(), Some("incomplete"));
    }

    #[test]
    fn capability_mapping_preserves_partial_and_error_states() {
        let partial =
            capability_for_status("network", &MetricStatus::PartiallySupported, "bounded");
        assert!(matches!(
            partial.status,
            CapabilityStatus::PartiallySupported
        ));

        let error = capability_for_status("network", &MetricStatus::Error, "adapter error");
        assert!(matches!(error.status, CapabilityStatus::Error));
    }
}
