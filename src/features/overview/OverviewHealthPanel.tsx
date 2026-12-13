import { useEffect, useState } from "react";
import { getDiagnosticReport, type HealthAssessment, type Metric, type PlatformCapability } from "../../app/device";

export type OverviewView = "resources" | "storage" | "applications" | "battery";
type Language = "vi" | "en";

interface OverviewHealthPanelProps {
  language: Language;
  onNavigate: (view: OverviewView) => void;
  labels: {
    health: string;
    coverage: string;
    noFindings: string;
    capabilities: string;
    loading: string;
    resources: string;
    processes: string;
    battery: string;
    network: string;
    storage: string;
    unavailable: string;
  };
}

export default function OverviewHealthPanel({ language, onNavigate, labels }: OverviewHealthPanelProps) {
  const [capabilities, setCapabilities] = useState<PlatformCapability[] | null>(null);
  const [report, setReport] = useState<Awaited<ReturnType<typeof getDiagnosticReport>> | null>(null);

  useEffect(() => {
    let alive = true;
    void getDiagnosticReport().then(next => {
      if (!alive) return;
      setReport(next);
      setCapabilities(next.capabilities);
    }).catch(() => undefined);
    return () => { alive = false; };
  }, []);

  const health = report?.health;
  const vi = language === "vi";
  const stale = report !== null && Date.now() - Number(report.generatedAtMs) > 15000;
  return <section className="panel health-panel" aria-labelledby="health-title">
    <div className="panel-heading"><h2 id="health-title">{labels.health}</h2><span>{health ? `${healthStatus(health.status, language)} · ${labels.coverage}: ${health.coveragePercent}%` : "—"}</span></div>
    {report && <p className={stale ? "muted stale" : "muted"}>{stale ? (vi ? "Dữ liệu chẩn đoán đã cũ" : "Diagnostic data is stale") : (vi ? "Dữ liệu chẩn đoán hiện tại" : "Current diagnostic data")} · {new Date(Number(report.generatedAtMs)).toLocaleTimeString(language)}</p>}
    {health?.findings.length ? <ul className="audit-list">{health.findings.map(finding => <li key={finding.id}><strong>{finding.severity}</strong><span>{finding.explanation} {finding.evidence}</span></li>)}</ul> : <p className="muted">{labels.noFindings}</p>}
    {health?.typedRecommendations.length ? <details><summary>{vi ? "Khuyến nghị theo bằng chứng" : "Evidence-based recommendations"}</summary><ul className="audit-list">{health.typedRecommendations.map(item => <li key={item.id}><strong>{item.severity}</strong><span>{item.title}: {item.evidence}</span></li>)}</ul></details> : null}
    <h3>{labels.capabilities}</h3>
    {health?.processSummary && <p className="muted">{labels.processes}: {health.processSummary.observedCount} observed · {health.processSummary.returnedCount} shown · {health.processSummary.capability.status} <button type="button" onClick={() => onNavigate("resources")}>{vi ? "Mở tài nguyên" : "Open resources"}</button></p>}
    {health?.resourceSummary && <p className="muted">{labels.resources}: {health.resourceSummary.historyCount} bounded samples · {health.resourceSummary.capabilities.length} capability results</p>}
    {report && <details><summary>{vi ? "Tóm tắt thiết bị" : "Device summary"}</summary><div className="capability-list">
      <SummaryRow label={labels.battery} value={metricText(report.batterySummary.levelPercent, "%", labels.unavailable)} openLabel={vi ? "Mở pin" : "Open battery"} onOpen={() => onNavigate("battery")} />
      <SummaryRow label={labels.network} value={`${metricText(report.networkSummary.receiveBytesPerSecond, " B/s ↓", labels.unavailable)} · ${metricText(report.networkSummary.transmitBytesPerSecond, " B/s ↑", labels.unavailable)}`} openLabel={vi ? "Mở tài nguyên" : "Open resources"} onOpen={() => onNavigate("resources")} />
      <SummaryRow label={vi ? "Ứng dụng" : "Applications"} value={`${report.applicationSummary.returnedCount}/${report.applicationSummary.observedCount}`} openLabel={vi ? "Mở ứng dụng" : "Open applications"} onOpen={() => onNavigate("applications")} />
      <SummaryRow label={labels.storage} value={metricText(report.storageSummary.availableBytes, " bytes", labels.unavailable)} openLabel={vi ? "Mở lưu trữ" : "Open storage"} onOpen={() => onNavigate("storage")} />
    </div></details>}
    <div className="capability-list">{capabilities?.map(capability => <div className="capability-row" key={capability.id}><strong>{capability.id}</strong><span>{capability.status}</span><small>{capability.evidence}</small></div>) ?? <p className="muted">{labels.loading}</p>}</div>
  </section>;
}

function SummaryRow({ label, value, openLabel, onOpen }: { label: string; value: string; openLabel: string; onOpen: () => void }) {
  return <div className="capability-row"><strong>{label}</strong><span>{value}</span><button type="button" onClick={onOpen}>{openLabel}</button></div>;
}

function metricText<T>(metric: Metric<T>, suffix: string, unavailable: string) {
  return metric.value === null ? unavailable : `${metric.value}${suffix}`;
}

export function healthStatus(status: HealthAssessment["status"], language: Language) {
  const labels: Record<HealthAssessment["status"], [string, string]> = {
    healthy: ["Khỏe", "Healthy"],
    attentionRequired: ["Cần chú ý", "Attention required"],
    warning: ["Cảnh báo", "Warning"],
    critical: ["Nghiêm trọng", "Critical"],
    unknown: ["Chưa rõ", "Unknown"],
    insufficientData: ["Thiếu dữ liệu", "Insufficient data"],
  };
  return labels[status][language === "vi" ? 0 : 1];
}
