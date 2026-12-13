use super::{ActionId, Language, Observation, StepStatus};
use crate::{
    applications,
    automation::EvaluationStatus,
    commands,
    domain::{DeviceSnapshot, DiagnosticReport, HealthStatus, Metric, MetricStatus},
    health, platform,
};
use std::cell::OnceCell;

pub struct DeviceContext<'a> {
    app: &'a tauri::AppHandle,
    snapshot: OnceCell<Result<DeviceSnapshot, ()>>,
    report: OnceCell<Result<DiagnosticReport, ()>>,
}

impl<'a> DeviceContext<'a> {
    pub fn new(app: &'a tauri::AppHandle) -> Self {
        Self {
            app,
            snapshot: OnceCell::new(),
            report: OnceCell::new(),
        }
    }

    pub fn observe(&mut self, action: ActionId, l: Language) -> Result<Observation, ()> {
        use ActionId::*;
        match action {
            Health | Cpu | Memory | Battery | Capacity => {
                let snapshot = self.snapshot()?;
                Ok(snapshot_observation(action, snapshot, l))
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
                let report = platform::collect_process_report().map_err(|_| ())?;
                let mut evidence = vec![format!(
                    "{}: {}/{}",
                    l.text(
                        "Tiến trình hiển thị / quan sát",
                        "Shown / observed processes"
                    ),
                    report.returned_count,
                    report.observed_count
                )];
                let mut measured: Vec<_> = report
                    .processes
                    .iter()
                    .filter_map(|item| available(&item.memory_bytes).map(|&bytes| (bytes, item)))
                    .collect();
                measured.sort_unstable_by(|(a, left), (b, right)| {
                    b.cmp(a).then(left.pid.cmp(&right.pid))
                });
                evidence.extend(measured.iter().take(3).map(|(bytes, item)| {
                    let name: String = available(&item.name)
                        .map(|value| value.chars().filter(|ch| !ch.is_control() && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).take(80).collect())
                        .unwrap_or_default();
                    format!("{name} (PID {}) · {}", item.pid, size(*bytes))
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
                let report = applications::collect_application_report(Some(self.app.clone()))
                    .map_err(|_| ())?;
                let status = report_status(&report.status);
                Ok(Observation {
                    status: if status == StepStatus::Completed
                        && (report.truncated || report.inaccessible_count > 0)
                    {
                        StepStatus::Partial
                    } else {
                        status
                    },
                    collected_at_ms: report.collected_at_ms,
                    evidence: vec![format!(
                        "{}: {}/{}",
                        l.text(
                            "Ứng dụng hiển thị / quan sát",
                            "Shown / observed applications"
                        ),
                        report.returned_count,
                        report.observed_count
                    )],
                })
            }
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
            | ResumeMonitoring | SystemSettings => Err(()),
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
        ActionId::Capacity => {
            let summary = commands::storage_summary(snapshot);
            facts.push((
                l.text("Còn trống", "Available space"),
                available(&summary.available_bytes).map(|&bytes| size(bytes)),
            ));
            facts.push((
                l.text("Tổng dung lượng", "Total capacity"),
                available(&summary.total_bytes).map(|&bytes| size(bytes)),
            ));
        }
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
