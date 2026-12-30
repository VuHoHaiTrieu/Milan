use super::{ActionId, Language, Observation, StepStatus};
use crate::{
    applications,
    automation::EvaluationStatus,
    commands,
    domain::{
        ApplicationInfo, ApplicationReport, DeviceSnapshot, DiagnosticReport, HealthStatus, Metric,
        MetricStatus, ProcessInfo, ProcessReport, StorageVolume,
    },
    health, platform,
};
use std::cell::OnceCell;

pub struct DeviceContext<'a> {
    app: &'a tauri::AppHandle,
    snapshot: OnceCell<Result<DeviceSnapshot, ()>>,
    report: OnceCell<Result<DiagnosticReport, ()>>,
    processes: OnceCell<Result<ProcessReport, ()>>,
    applications: OnceCell<Result<ApplicationReport, ()>>,
    list_applications: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ProcessReference {
    pid: u32,
    started: u64,
}

impl ProcessReference {
    fn from_process(process: &ProcessInfo) -> Option<Self> {
        Some(Self {
            pid: process.pid,
            started: *available(&process.start_time_seconds)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplicationReference {
    source: String,
    identity: String,
    name: String,
    version: Option<String>,
}

impl ApplicationReference {
    fn from_application(info: &ApplicationInfo) -> Option<Self> {
        let name = available(&info.name)?;
        if info.source.is_empty() || info.identity.is_empty() || display_text(name).is_empty() {
            return None;
        }
        Some(Self {
            source: info.source.clone(),
            identity: info.identity.clone(),
            name: name.clone(),
            version: available(&info.version).cloned(),
        })
    }

    fn matches(&self, info: &ApplicationInfo) -> bool {
        self.identity == info.identity
            && self.source == info.source
            && available(&info.name) == Some(&self.name)
            && available(&info.version) == self.version.as_ref()
    }
}

fn ranked_processes(report: &ProcessReport) -> Vec<(&ProcessInfo, u64)> {
    let mut measured: Vec<_> = report
        .processes
        .iter()
        .filter_map(|item| available(&item.memory_bytes).map(|&bytes| (item, bytes)))
        .collect();
    measured.sort_unstable_by(|(left, a), (right, b)| b.cmp(a).then(left.pid.cmp(&right.pid)));
    measured.truncate(3);
    measured
}

const APPLICATION_SIZE_RANKS: usize = 3;

fn ranked_application_sizes(report: &ApplicationReport) -> Vec<(&ApplicationInfo, u64)> {
    let mut entries: Vec<_> = report
        .applications
        .iter()
        .filter_map(|item| available(&item.installed_size_bytes).map(|&bytes| (item, bytes)))
        .collect();
    entries.sort_unstable_by(|(left, a), (right, b)| {
        b.cmp(a)
            .then(available(&left.name).cmp(&available(&right.name)))
            .then(left.source.cmp(&right.source))
            .then(left.identity.cmp(&right.identity))
    });
    entries
}

fn application_storage_observation(report: &ApplicationReport, l: Language) -> Observation {
    let inventory_status = report_status(&report.status);
    let ranked = ranked_application_sizes(report);
    let status = match inventory_status {
        StepStatus::Completed | StepStatus::Partial if ranked.is_empty() => StepStatus::Unavailable,
        StepStatus::Completed
            if ranked.len() < report.applications.len()
                || report.truncated
                || report.inaccessible_count > 0 =>
        {
            StepStatus::Partial
        }
        status => status,
    };
    let mut evidence = vec![format!(
        "{}: {}/{}",
        l.text(
            "Mục có dung lượng / mục trong danh sách",
            "Entries with size / listed entries"
        ),
        ranked.len(),
        report.returned_count
    )];
    match status {
        StepStatus::Completed | StepStatus::Partial => {
            evidence.extend(
                ranked
                    .into_iter()
                    .take(APPLICATION_SIZE_RANKS)
                    .enumerate()
                    .map(|(index, (item, bytes))| {
                        let name = available(&item.name).map(|name| display_text(name));
                        let name = name
                            .as_deref()
                            .filter(|name| !name.trim().is_empty())
                            .unwrap_or_else(|| {
                                l.text("Ứng dụng chưa có tên", "Unnamed application")
                            });
                        let provenance = if item.installed_size_estimated {
                            l.text(" · ước tính từ bộ cài", " · installer estimate")
                        } else {
                            ""
                        };
                        format!("{}. {name} · {}{provenance}", index + 1, size(bytes))
                    }),
            );
        }
        StepStatus::Unavailable => evidence.push(
            l.text(
                "Thiết bị chưa cung cấp dung lượng cài đặt cho các ứng dụng trong danh sách.",
                "The device did not provide installed sizes for the listed apps.",
            )
            .into(),
        ),
        StepStatus::Unsupported => evidence.push(
            l.text(
                "Nền tảng này chưa hỗ trợ đọc danh sách ứng dụng đã cài.",
                "This platform does not support reading installed applications.",
            )
            .into(),
        ),
        _ => {}
    }
    Observation {
        status,
        collected_at_ms: report.collected_at_ms,
        evidence,
    }
}

fn process_name(process: &ProcessInfo, language: Language) -> String {
    let value = available(&process.name).map_or_else(String::new, |name| display_text(name));
    if value.is_empty() {
        language.text("Tiến trình", "Process").into()
    } else {
        value
    }
}

fn display_text(text: &str) -> String {
    text.chars()
        .filter(|ch| {
            !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
        .take(80)
        .collect()
}

impl<'a> DeviceContext<'a> {
    pub fn new(app: &'a tauri::AppHandle, list_applications: bool) -> Self {
        Self {
            app,
            snapshot: OnceCell::new(),
            report: OnceCell::new(),
            processes: OnceCell::new(),
            applications: OnceCell::new(),
            list_applications,
        }
    }

    fn process_report(&self) -> Result<&ProcessReport, ()> {
        self.processes
            .get_or_init(|| platform::collect_process_report().map_err(|_| ()))
            .as_ref()
            .map_err(|_| ())
    }

    fn application_report(&self) -> Result<&ApplicationReport, ()> {
        self.applications
            .get_or_init(|| {
                applications::collect_application_report(Some(self.app.clone())).map_err(|_| ())
            })
            .as_ref()
            .map_err(|_| ())
    }

    #[cfg(windows)]
    pub(super) fn application_workbook(&self) -> Option<crate::domain::ApplicationWorkbookPreview> {
        let report = self.applications.get()?.as_ref().ok()?;
        crate::application_workbook::prepare(report)
    }

    pub(super) fn lookup_application(
        &self,
        name: &str,
        language: Language,
    ) -> Result<Observation, ()> {
        Ok(observe_application_match(
            self.application_report()?,
            name,
            language,
        ))
    }

    pub fn applications_ranked_by_size(&self) -> Option<Vec<ApplicationReference>> {
        let report = self.applications.get()?.as_ref().ok()?;
        if !matches!(
            report.status,
            MetricStatus::Available | MetricStatus::PartiallySupported
        ) {
            return None;
        }
        ranked_application_sizes(report)
            .into_iter()
            .take(APPLICATION_SIZE_RANKS)
            .map(|(item, _)| ApplicationReference::from_application(item))
            .collect()
    }

    pub fn listed_applications(&self) -> Option<Vec<ApplicationReference>> {
        if !self.list_applications {
            return None;
        }
        let report = self.applications.get()?.as_ref().ok()?;
        let mut entries: Vec<_> = report
            .applications
            .iter()
            .filter_map(ApplicationReference::from_application)
            .collect();
        entries.sort_by(|a, b| {
            a.name
                .cmp(&b.name)
                .then(a.source.cmp(&b.source))
                .then(a.identity.cmp(&b.identity))
        });
        entries.truncate(3);
        Some(entries)
    }

    pub fn recheck_application(
        &self,
        reference: &ApplicationReference,
        l: Language,
    ) -> Option<Observation> {
        let report = self.application_report().ok()?;
        let mut matches = report
            .applications
            .iter()
            .filter(|app| reference.matches(app));
        let item = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        let version = available(&item.version).map(|value| display_text(value));
        let publisher = available(&item.publisher).map(|value| display_text(value));
        let missing = l.text("Chưa có dữ liệu", "Unavailable");
        Some(Observation {
            status: if version.is_some() && publisher.is_some() {
                StepStatus::Completed
            } else {
                StepStatus::Partial
            },
            collected_at_ms: report.collected_at_ms,
            evidence: vec![
                display_text(&reference.name),
                format!(
                    "{} · {}",
                    l.text("Phiên bản", "Version"),
                    version.as_deref().unwrap_or(missing)
                ),
                format!(
                    "{} · {}",
                    l.text("Nhà phát hành", "Publisher"),
                    publisher.as_deref().unwrap_or(missing)
                ),
                if version.is_some() {
                    l.text(
                        "Đã đối chiếu mục và phiên bản với danh sách trước.",
                        "Matched the installed entry and version from the previous list.",
                    )
                } else {
                    l.text(
                        "Đã đối chiếu mục với danh sách trước. Chưa đọc được phiên bản.",
                        "Matched the installed entry from the previous list. The version is unavailable.",
                    )
                }.into(),
            ],
        })
    }

    pub fn observed_percent(&self, action: ActionId) -> Option<u8> {
        // Only reuse a snapshot already collected by an authorized read.
        let snapshot = self.snapshot.get()?.as_ref().ok()?;
        let percent = match action {
            ActionId::Cpu => f64::from(*available(&snapshot.cpu.usage_percent)?),
            ActionId::Battery => f64::from(*available(&snapshot.battery.level_percent)?),
            ActionId::Memory => {
                let total = *available(&snapshot.memory.total_bytes)?;
                if total == 0 {
                    return None;
                }
                100.0 * (*available(&snapshot.memory.used_bytes)? as f64) / total as f64
            }
            _ => return None,
        };
        (0.0..=100.0)
            .contains(&percent)
            .then(|| percent.round() as u8)
    }

    pub(super) fn workflow_signal(&self, action: ActionId) -> Option<super::workflow::Signal> {
        use super::workflow::Signal;
        let snapshot = self.snapshot.get()?.as_ref().ok()?;
        match action {
            ActionId::Cpu => {
                (available(&snapshot.cpu.usage_percent)? >= &90.0).then_some(Signal::CpuHigh)
            }
            ActionId::Memory => {
                let total = u128::from(*available(&snapshot.memory.total_bytes)?);
                let used = u128::from(*available(&snapshot.memory.used_bytes)?);
                (total > 0 && used <= total && used * 100 >= total * 90)
                    .then_some(Signal::MemoryHigh)
            }
            ActionId::Capacity => snapshot
                .storage
                .iter()
                .filter_map(volume_capacity)
                .min_by(|(free_a, total_a), (free_b, total_b)| {
                    (u128::from(*free_a) * u128::from(*total_b))
                        .cmp(&(u128::from(*free_b) * u128::from(*total_a)))
                })
                .and_then(|(available, total)| {
                    (u128::from(available) * 10 <= u128::from(total))
                        .then_some(Signal::LowVolume { available, total })
                }),
            _ => None,
        }
    }

    pub fn ranked_references(&self) -> Vec<Option<ProcessReference>> {
        self.processes
            .get()
            .and_then(|report| report.as_ref().ok())
            .map(|report| {
                ranked_processes(report)
                    .into_iter()
                    .map(|(process, _)| ProcessReference::from_process(process))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn recheck_process(
        &self,
        reference: ProcessReference,
        language: Language,
    ) -> Option<Observation> {
        let report = self.process_report().ok()?;
        let process = report
            .processes
            .iter()
            .find(|process| ProcessReference::from_process(process) == Some(reference))?;
        let memory = available(&process.memory_bytes).map(|&bytes| size(bytes));
        let cpu = available(&process.cpu_usage_percent).map(|percent| format!("{percent:.1}%"));
        let missing = language.text("Chưa có dữ liệu", "Unavailable");
        Some(Observation {
            status: if memory.is_some() && cpu.is_some() {
                StepStatus::Completed
            } else {
                StepStatus::Partial
            },
            collected_at_ms: report.collected_at_ms,
            evidence: vec![
                format!("{} (PID {})", process_name(process, language), process.pid),
                format!("RAM · {}", memory.as_deref().unwrap_or(missing)),
                format!("CPU · {}", cpu.as_deref().unwrap_or(missing)),
                language
                    .text(
                        "Đã đối chiếu PID và thời điểm khởi chạy từ kết quả trước.",
                        "Matched the PID and start time from the previous result.",
                    )
                    .into(),
            ],
        })
    }

    pub(super) fn refresh_workflow_read(&mut self, action: ActionId) {
        match action {
            ActionId::Cpu | ActionId::Memory | ActionId::Battery | ActionId::Capacity => {
                self.snapshot.take();
            }
            ActionId::Processes => {
                self.processes.take();
            }
            ActionId::ApplicationStorage => {
                self.applications.take();
            }
            _ => {}
        }
    }

    pub fn observe(&mut self, action: ActionId, l: Language) -> Result<Observation, ()> {
        use ActionId::*;
        match action {
            Health | Cpu | Memory | Battery | Capacity => {
                let snapshot = self.snapshot()?;
                Ok(snapshot_observation(action, snapshot, l))
            }
            Audio => {
                let level = crate::audio::read(self.app);
                let timestamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|_| ())?
                    .as_millis();
                let (scope, value, muted) = match level {
                    #[cfg(windows)]
                    Some(crate::audio::AudioLevel::DefaultOutput { percent, muted }) => (
                        l.text("Đầu ra mặc định", "Default output"),
                        format!("{percent}%"),
                        muted,
                    ),
                    #[cfg(target_os = "android")]
                    Some(crate::audio::AudioLevel::Media {
                        index,
                        maximum,
                        minimum,
                        muted,
                        fixed,
                    }) => (
                        l.text("Âm lượng media", "Media volume"),
                        match (fixed, minimum) {
                            (true, _) => format!(
                                "{index}/{maximum} · {}",
                                l.text("Mức cố định", "Fixed volume")
                            ),
                            (false, Some(minimum)) => format!(
                                "{index}/{maximum} · {} {minimum}",
                                l.text("Mức thấp nhất", "Minimum")
                            ),
                            (false, None) => format!("{index}/{maximum}"),
                        },
                        muted,
                    ),
                    None => {
                        return Ok(Observation {
                            status: StepStatus::Unavailable,
                            collected_at_ms: timestamp,
                            evidence: vec![
                                l.text(
                                    "Không đọc được đầu ra âm thanh.",
                                    "The audio output could not be read.",
                                )
                                .into(),
                            ],
                        });
                    }
                };
                Ok(Observation {
                    status: StepStatus::Completed,
                    collected_at_ms: timestamp,
                    evidence: vec![
                        format!("{scope}: {value}"),
                        if muted {
                            l.text("Đang tắt tiếng", "Muted")
                        } else {
                            l.text("Không tắt tiếng", "Not muted")
                        }
                        .into(),
                    ],
                })
            }
            MilanForeground => {
                #[cfg(windows)]
                let state = crate::desktop_perception::milan_is_foreground(self.app);
                #[cfg(not(windows))]
                let state: Option<bool> = None;
                let (status, fact) = match state {
                    Some(true) => (
                        StepStatus::Completed,
                        l.text("Milan đang ở tiền cảnh.", "Milan is in the foreground."),
                    ),
                    Some(false) => (
                        StepStatus::Completed,
                        l.text(
                            "Milan không ở tiền cảnh.",
                            "Milan is not in the foreground.",
                        ),
                    ),
                    None if cfg!(windows) => (
                        StepStatus::Unavailable,
                        l.text(
                            "Không xác minh được cửa sổ tiền cảnh.",
                            "The foreground window could not be verified.",
                        ),
                    ),
                    None => (
                        StepStatus::Unsupported,
                        l.text(
                            "Phép đọc này hiện chỉ hỗ trợ Windows.",
                            "This reading is available on Windows.",
                        ),
                    ),
                };
                Ok(Observation {
                    status,
                    collected_at_ms: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_err(|_| ())?
                        .as_millis(),
                    evidence: vec![fact.into()],
                })
            }
            Network => {
                let report = platform::collect_network_report().map_err(|_| ())?;
                Ok(Observation {
                    status: report_status(&report.status),
                    collected_at_ms: report.collected_at_ms,
                    evidence: vec![format!(
                        "{}: {}",
                        l.text(
                            "Giao diện mạng quan sát được",
                            "Observed network interfaces"
                        ),
                        report.interfaces.len()
                    )],
                })
            }
            Processes => {
                let report = self.process_report()?;
                let mut evidence = vec![format!(
                    "{}: {}/{}",
                    l.text(
                        "Tiến trình hiển thị / quan sát",
                        "Shown / observed processes"
                    ),
                    report.returned_count,
                    report.observed_count
                )];
                let measured = ranked_processes(report);
                evidence.extend(measured.iter().enumerate().map(|(index, (item, bytes))| {
                    format!(
                        "{}. {} (PID {}) · {}",
                        index + 1,
                        process_name(item, l),
                        item.pid,
                        size(*bytes)
                    )
                }));
                let status = report_status(&report.status);
                Ok(Observation {
                    status: if status == StepStatus::Completed
                        && (report.truncated || measured.is_empty())
                    {
                        StepStatus::Partial
                    } else {
                        status
                    },
                    collected_at_ms: report.collected_at_ms,
                    evidence,
                })
            }
            Applications => {
                let report = self.application_report()?;
                let status = report_status(&report.status);
                let mut evidence = vec![format!(
                    "{}: {}/{}",
                    l.text(
                        "Ứng dụng hiển thị / quan sát",
                        "Shown / observed applications"
                    ),
                    report.returned_count,
                    report.observed_count
                )];
                if let Some(entries) = self
                    .listed_applications()
                    .filter(|entries| !entries.is_empty())
                {
                    evidence.push(
                        l.text("Tối đa ba mục đầu theo tên", "First three entries by name")
                            .into(),
                    );
                    evidence.extend(entries.into_iter().enumerate().map(|(index, entry)| {
                        format!("{}. {}", index + 1, display_text(&entry.name))
                    }));
                }
                Ok(Observation {
                    status: if status == StepStatus::Completed
                        && (report.truncated || report.inaccessible_count > 0)
                    {
                        StepStatus::Partial
                    } else {
                        status
                    },
                    collected_at_ms: report.collected_at_ms,
                    evidence,
                })
            }
            ApplicationStorage => Ok(application_storage_observation(
                self.application_report()?,
                l,
            )),
            Report | Signals => {
                let report = self
                    .report
                    .get_or_init(|| {
                        commands::diagnostic_report_from_snapshot(self.app, self.snapshot()?)
                            .map_err(|_| ())
                    })
                    .as_ref()
                    .map_err(|_| ())?;
                if action == Signals {
                    let triggered = report
                        .automation
                        .iter()
                        .filter(|rule| rule.status == EvaluationStatus::Triggered)
                        .count();
                    let incomplete = report
                        .automation
                        .iter()
                        .filter(|rule| {
                            !matches!(
                                rule.status,
                                EvaluationStatus::Triggered | EvaluationStatus::NotTriggered
                            )
                        })
                        .count();
                    return Ok(Observation {
                        status: if incomplete > 0 {
                            StepStatus::Partial
                        } else {
                            StepStatus::Completed
                        },
                        collected_at_ms: report.generated_at_ms,
                        evidence: vec![
                            format!(
                                "{}: {}/{}",
                                l.text("Tín hiệu kích hoạt", "Triggered signals"),
                                triggered,
                                report.automation.len()
                            ),
                            format!(
                                "{}: {incomplete}",
                                l.text("Quy tắc chưa kết luận", "Rules without a conclusion")
                            ),
                            l.text(
                                "Đánh giá một lần trên dữ liệu hiện tại.",
                                "One evaluation of current evidence.",
                            )
                            .into(),
                        ],
                    });
                }
                let mut observation = snapshot_observation(Health, &report.snapshot, l);
                observation.evidence.push(format!(
                    "{}: {}",
                    l.text(
                        "Khuyến nghị có bằng chứng",
                        "Evidence-based recommendations"
                    ),
                    report.recommendations.len()
                ));
                observation.status = if report.health.coverage_percent < 100 {
                    StepStatus::Partial
                } else {
                    StepStatus::Completed
                };
                Ok(observation)
            }
            Scan | CancelScan | Largest | Duplicates | Preview | Cleanup | Restore | Launch
            | Schedule | Dark | Light | SystemTheme | Vietnamese | English | PauseMonitoring
            | ResumeMonitoring | SystemSettings | TimerStart | TimerCancel | ScratchpadWrite
            | NotepadTrial | EditorDraft | VolumeTrial => Err(()),
        }
    }

    fn snapshot(&self) -> Result<&DeviceSnapshot, ()> {
        self.snapshot
            .get_or_init(|| {
                platform::collect_system_snapshot_with_app(Some(self.app)).map_err(|_| ())
            })
            .as_ref()
            .map_err(|_| ())
    }
}

fn observe_application_match(
    report: &ApplicationReport,
    folded_name: &str,
    l: Language,
) -> Observation {
    let mut status = report_status(&report.status);
    let mut evidence = Vec::new();
    if matches!(status, StepStatus::Completed | StepStatus::Partial) {
        let matches: Vec<_> = report
            .applications
            .iter()
            .filter(|app| {
                available(&app.name).is_some_and(|name| super::normalize(name) == folded_name)
                    && ApplicationReference::from_application(app).is_some()
            })
            .collect();
        let full_catalog =
            status == StepStatus::Completed && !report.truncated && report.inaccessible_count == 0;
        match matches.as_slice() {
            [entry] => {
                let missing = l.text("Chưa có dữ liệu", "Unavailable");
                let version = available(&entry.version).map(|value| display_text(value));
                let publisher = available(&entry.publisher).map(|value| display_text(value));
                if !full_catalog || version.is_none() || publisher.is_none() {
                    status = StepStatus::Partial;
                }
                evidence.push(display_text(
                    available(&entry.name).expect("matching display name"),
                ));
                evidence.push(format!(
                    "{} · {}",
                    l.text("Phiên bản", "Version"),
                    version.as_deref().unwrap_or(missing)
                ));
                evidence.push(format!(
                    "{} · {}",
                    l.text("Nhà phát hành", "Publisher"),
                    publisher.as_deref().unwrap_or(missing)
                ));
                evidence.push(l.text("Định danh từ danh mục cài đặt. Chưa đối chiếu tệp thực thi.", "Identity from the installed-app inventory. The executable itself has not been verified.").into());
            }
            [] => {
                status = StepStatus::Unavailable;
                evidence.push(
                    l.text(
                        "Không thấy tên khớp trong các mục đã đọc.",
                        "No exact name match in the observed entries.",
                    )
                    .into(),
                );
            }
            _ => {
                status = StepStatus::RequiresInput;
                evidence.push(l.text("Nhiều mục trùng tên. Hãy kiểm tra phiên bản và nhà phát hành ở trang Ứng dụng.", "Multiple installed entries share this name. Review versions and publishers in Applications.").into());
            }
        }
        if !full_catalog {
            evidence.push(format!(
                "{} · {}/{}",
                l.text(
                    "Phạm vi danh mục chưa đầy đủ",
                    "Inventory coverage is incomplete"
                ),
                report.returned_count,
                report.observed_count
            ));
        }
    } else {
        evidence.push(
            l.text(
                "Danh mục ứng dụng chưa khả dụng.",
                "The installed-app inventory is unavailable.",
            )
            .into(),
        );
    }
    Observation {
        status,
        collected_at_ms: report.collected_at_ms,
        evidence,
    }
}

fn volume_capacity(volume: &StorageVolume) -> Option<(u64, u64)> {
    let (&free, &total) = available(&volume.available_bytes).zip(available(&volume.total_bytes))?;
    (total > 0 && free <= total).then_some((free, total))
}

fn capacity_observation(snapshot: &DeviceSnapshot, l: Language) -> Observation {
    const DISPLAY_LIMIT: usize = 12;
    let observed = snapshot.storage.iter().filter_map(volume_capacity).count();
    let total = snapshot.storage.len();
    let mut evidence = vec![format!(
        "{}: {observed}/{total}",
        l.text("Ổ có số đo dung lượng", "Volumes with capacity readings")
    )];
    if observed == total && observed > 0 {
        let sum = commands::storage_summary(snapshot);
        if let Some(free) = available(&sum.available_bytes) {
            evidence.push(format!(
                "{}: {}",
                l.text(
                    "Còn trống trên các ổ đã đọc",
                    "Available across measured volumes"
                ),
                size(*free)
            ));
        }
    }
    for (index, volume) in snapshot.storage.iter().take(DISPLAY_LIMIT).enumerate() {
        let label = available(&volume.mount_point)
            .or_else(|| available(&volume.name))
            .map(|name| display_text(name))
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| format!("{} {}", l.text("Ổ", "Volume"), index + 1));
        let value = volume_capacity(volume).map_or_else(
            || {
                l.text("Chưa có số đo hợp lệ", "Valid reading unavailable")
                    .to_owned()
            },
            |(free, total)| {
                format!(
                    "{:.1}% · {} / {} {}",
                    free as f64 * 100.0 / total as f64,
                    size(free),
                    size(total),
                    l.text("còn trống", "free")
                )
            },
        );
        evidence.push(format!("{label}: {value}"));
    }
    if total > DISPLAY_LIMIT {
        evidence.push(
            l.text(
                "Xem các ổ còn lại trong Lưu trữ.",
                "See the remaining volumes in Storage.",
            )
            .into(),
        );
    }
    Observation {
        status: if observed == 0 {
            StepStatus::Unavailable
        } else if observed < total {
            StepStatus::Partial
        } else {
            StepStatus::Completed
        },
        collected_at_ms: snapshot.collected_at_ms,
        evidence,
    }
}

fn snapshot_observation(action: ActionId, snapshot: &DeviceSnapshot, l: Language) -> Observation {
    let mut facts = Vec::new();
    match action {
        ActionId::Health => {
            let result = health::assess_with_intelligence(snapshot, None, None);
            let status = match result.status {
                HealthStatus::Healthy => l.text("Bình thường", "Healthy"),
                HealthStatus::AttentionRequired => l.text("Cần chú ý", "Needs attention"),
                HealthStatus::Warning => l.text("Cảnh báo", "Warning"),
                HealthStatus::Critical => l.text("Nghiêm trọng", "Critical"),
                HealthStatus::Unknown | HealthStatus::InsufficientData => {
                    l.text("Thiếu dữ liệu", "Insufficient evidence")
                }
            };
            facts.push((l.text("Tình trạng", "Health"), Some(status.into())));
            for (label, metric) in [
                (
                    l.text("CPU đang dùng", "CPU utilization"),
                    &snapshot.cpu.usage_percent,
                ),
                (
                    l.text("Mức pin", "Battery level"),
                    &snapshot.battery.level_percent,
                ),
            ] {
                facts.push((
                    label,
                    available(metric).map(|percent| format!("{percent:.1}%")),
                ));
            }
            facts.push((
                l.text("RAM đang dùng", "Memory used"),
                available(&snapshot.memory.used_bytes).map(|&bytes| size(bytes)),
            ));
            facts.push((
                l.text("Chỉ số sức khỏe có dữ liệu", "Health evidence coverage"),
                Some(format!("{}%", result.coverage_percent)),
            ));
        }
        ActionId::Cpu => {
            facts.push((
                l.text("Mức sử dụng", "Utilization"),
                available(&snapshot.cpu.usage_percent).map(|percent| format!("{percent:.1}%")),
            ));
            facts.push((
                l.text("Luồng logic", "Logical threads"),
                available(&snapshot.cpu.logical_threads).map(ToString::to_string),
            ));
        }
        ActionId::Memory => {
            facts.push((
                l.text("Đang dùng", "Used"),
                available(&snapshot.memory.used_bytes).map(|&bytes| size(bytes)),
            ));
            facts.push((
                l.text("Tổng", "Total"),
                available(&snapshot.memory.total_bytes).map(|&bytes| size(bytes)),
            ));
            facts.push((
                l.text("Khả dụng", "Available"),
                available(&snapshot.memory.available_bytes).map(|&bytes| size(bytes)),
            ));
        }
        ActionId::Battery => {
            if available(&snapshot.battery.present) == Some(&false) {
                return Observation {
                    status: StepStatus::Unavailable,
                    collected_at_ms: snapshot.collected_at_ms,
                    evidence: vec![
                        l.text(
                            "Thiết bị không báo có pin.",
                            "The device reports no battery.",
                        )
                        .into(),
                    ],
                };
            }
            facts.push((
                l.text("Mức pin", "Charge level"),
                available(&snapshot.battery.level_percent).map(|percent| format!("{percent:.0}%")),
            ));
            facts.push((
                l.text("Nhiệt độ", "Temperature"),
                available(&snapshot.battery.temperature_celsius)
                    .map(|degrees| format!("{degrees:.1} °C")),
            ));
        }
        ActionId::Capacity => return capacity_observation(snapshot, l),
        _ => unreachable!("only snapshot actions call this adapter"),
    }
    let observed = facts.iter().filter(|(_, value)| value.is_some()).count();
    let status = if observed == 0 {
        StepStatus::Unavailable
    } else if observed < facts.len() {
        StepStatus::Partial
    } else {
        StepStatus::Completed
    };
    let unavailable = l.text("Chưa khả dụng", "Unavailable");
    Observation {
        status,
        collected_at_ms: snapshot.collected_at_ms,
        evidence: facts
            .into_iter()
            .map(|(label, value)| format!("{label}: {}", value.as_deref().unwrap_or(unavailable)))
            .collect(),
    }
}

fn available<T>(metric: &Metric<T>) -> Option<&T> {
    match metric.status {
        MetricStatus::Available => metric.value.as_ref(),
        _ => None,
    }
}

fn report_status(status: &MetricStatus) -> StepStatus {
    match status {
        MetricStatus::Available => StepStatus::Completed,
        MetricStatus::PartiallySupported => StepStatus::Partial,
        MetricStatus::Unavailable => StepStatus::Unavailable,
        MetricStatus::Unsupported => StepStatus::Unsupported,
        MetricStatus::Error => StepStatus::Failed,
    }
}

fn size(bytes: u64) -> String {
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut amount = bytes as f64;
    for unit in ["KiB", "MiB", "GiB", "TiB"] {
        amount /= 1024.0;
        if amount < 1024.0 || unit == "TiB" {
            return format!("{amount:.1} {unit}");
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn application(name: &str, size: Metric<u64>, estimated: bool) -> ApplicationInfo {
        ApplicationInfo {
            identity: name.into(),
            name: Metric::available(name.into()),
            version: Metric::unavailable("fixture"),
            publisher: Metric::unavailable("fixture"),
            installed_size_bytes: size,
            installed_size_estimated: estimated,
            source: "fixture".into(),
        }
    }

    fn application_report(
        applications: Vec<ApplicationInfo>,
        status: MetricStatus,
    ) -> ApplicationReport {
        ApplicationReport {
            collected_at_ms: 42,
            status,
            observed_count: applications.len() as u32,
            returned_count: applications.len() as u32,
            applications,
            inaccessible_count: 0,
            truncated: false,
            reason: None,
        }
    }

    #[test]
    fn catalog_lookup_requires_an_exact_unique_observed_entry() {
        let mut editor = application("Fixture Editor", Metric::available(10), false);
        editor.version = Metric::available("1.0".into());
        editor.publisher = Metric::available("Fixture Publisher".into());
        let one = application_report(vec![editor.clone()], MetricStatus::Available);
        let match_ = observe_application_match(&one, "fixture editor", Language::En);
        assert_eq!(match_.status, StepStatus::Completed);
        assert!(
            match_
                .evidence
                .iter()
                .any(|line| line.contains("Fixture Publisher"))
        );
        assert_eq!(
            observe_application_match(&one, "editor", Language::En).status,
            StepStatus::Unavailable
        );
        let mut second = editor.clone();
        second.identity = "another installed identity".into();
        let duplicate = application_report(vec![editor, second], MetricStatus::Available);
        assert_eq!(
            observe_application_match(&duplicate, "fixture editor", Language::En).status,
            StepStatus::RequiresInput
        );
    }

    #[test]
    fn installed_size_ranking_excludes_missing_sizes_and_labels_estimates() {
        let report = application_report(
            vec![
                application("Small", Metric::available(16), false),
                application("Missing", Metric::unavailable("fixture"), false),
                application("Medium", Metric::available(1024), false),
                application("Large\u{202e}", Metric::available(2048), true),
                application("Also medium", Metric::available(1024), false),
            ],
            MetricStatus::Available,
        );
        let english = application_storage_observation(&report, Language::En);
        assert_eq!(english.status, StepStatus::Partial);
        assert_eq!(english.collected_at_ms, 42);
        assert_eq!(
            english.evidence,
            [
                "Entries with size / listed entries: 4/5",
                "1. Large · 2.0 KiB · installer estimate",
                "2. Also medium · 1.0 KiB",
                "3. Medium · 1.0 KiB",
            ]
        );
        let vietnamese = application_storage_observation(&report, Language::Vi);
        assert_eq!(
            vietnamese.evidence[1],
            "1. Large · 2.0 KiB · ước tính từ bộ cài"
        );
    }

    #[test]
    fn application_storage_handles_missing_unsupported_and_truncated_reports() {
        let mut report = application_report(
            vec![application(
                "Unknown",
                Metric::unavailable("fixture"),
                false,
            )],
            MetricStatus::PartiallySupported,
        );
        let observation = application_storage_observation(&report, Language::En);
        assert_eq!(observation.status, StepStatus::Unavailable);
        assert_eq!(
            observation.evidence[0],
            "Entries with size / listed entries: 0/1"
        );
        report = application_report(Vec::new(), MetricStatus::Unsupported);
        assert_eq!(
            application_storage_observation(&report, Language::En).status,
            StepStatus::Unsupported
        );
        report = application_report(
            vec![application("Known", Metric::available(20), false)],
            MetricStatus::Available,
        );
        assert_eq!(
            application_storage_observation(&report, Language::En).status,
            StepStatus::Completed
        );
        report.truncated = true;
        assert_eq!(
            application_storage_observation(&report, Language::En).status,
            StepStatus::Partial
        );
    }

    #[test]
    fn a_ranked_app_must_still_match_its_source_identity_display_name_and_version() {
        let mut app = ApplicationInfo {
            identity: "fixture-application".into(),
            name: Metric::available("Test application".into()),
            version: Metric::available("2.0".into()),
            publisher: Metric::unavailable("fixture"),
            installed_size_bytes: Metric::unavailable("fixture"),
            installed_size_estimated: false,
            source: "fixture".into(),
        };
        let reference = ApplicationReference::from_application(&app).unwrap();
        assert!(reference.matches(&app));
        app.version = Metric::available("3.0".into());
        assert!(!reference.matches(&app));
        app.version = Metric::available("2.0".into());
        app.source = "other-fixture".into();
        assert!(!reference.matches(&app));
        app.source = "fixture".into();
        app.identity = "other-app".into();
        assert!(!reference.matches(&app));
    }
}
