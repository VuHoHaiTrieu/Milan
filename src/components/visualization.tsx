import type { ReactNode } from "react";

export interface TimedSample { at: number; values: Array<number | null> }

export function TimedChart({ title, samples, series, empty, language, maximum, unit = "%" }: {
  title: string; samples: TimedSample[]; series: string[]; empty: string; language: "vi" | "en"; maximum?: number; unit?: string;
}) {
  const ordered = samples.filter(sample => Number.isFinite(sample.at)).slice().sort((a, b) => a.at - b.at);
  const numbers = ordered.flatMap(sample => sample.values.filter((value): value is number => value !== null && Number.isFinite(value) && value >= 0));
  const upper = maximum ?? (Math.ceil(Math.max(1, ...numbers) / 10) * 10);
  const start = ordered[0]?.at ?? 0;
  const end = ordered[ordered.length - 1]?.at ?? start;
  const time = new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit", second: "2-digit" });
  const x = (at: number) => 45 + ((at - start) / Math.max(1, end - start)) * 342;
  const y = (value: number) => 110 - Math.min(value, upper) * 98 / upper;
  const paths = series.map((_, index) => {
    let connected = false;
    return ordered.map(sample => {
      const value = sample.values[index];
      if (value == null || !Number.isFinite(value) || value < 0) { connected = false; return ""; }
      const command = connected ? "L" : "M";
      connected = true;
      return `${command}${x(sample.at).toFixed(2)} ${y(value).toFixed(2)}`;
    }).join(" ");
  });
  const hasSeries = numbers.length > 0 && end > start;
  return <section className="atlas-card atlas-chart" aria-label={title}>
    <header><h2>{title}</h2>{series.length > 1 && <ul className="chart-legend" aria-label={language === "vi" ? "Chú giải" : "Legend"}>{series.map((item, index) => <li key={item} data-series={index}><i/>{item}</li>)}</ul>}</header>
    {hasSeries ? <>
      <svg viewBox="0 0 393 120" role="img" aria-label={`${title} · ${time.format(start)} – ${time.format(end)}`}>
        {[upper, upper / 2, 0].map(value => <g key={value}><path className="chart-gridline" d={`M45 ${y(value)}h342`} /><text x="38" y={y(value) + 4} textAnchor="end">{`${value.toLocaleString(language, { maximumFractionDigits: 1 })}${unit === "%" ? unit : ""}`}</text></g>)}
        {paths.map((line, index) => <path key={series[index]} data-series={index} className="chart-series" d={line} />)}
        {ordered.map((sample, index) => <g key={`${sample.at}-${index}`}>
          {sample.values.map((value, seriesIndex) => value !== null && Number.isFinite(value) && value >= 0 && <circle data-series={seriesIndex} key={seriesIndex} cx={x(sample.at)} cy={y(value)} r="2.3"><title>{`${time.format(sample.at)} · ${series[seriesIndex]} ${value.toLocaleString(language, { maximumFractionDigits: 1 })} ${unit}`}</title></circle>)}
        </g>)}
      </svg>
      <div className="chart-axis"><time dateTime={new Date(start).toISOString()}>{time.format(start)}</time>{unit !== "%" && <span>{unit}</span>}<time dateTime={new Date(end).toISOString()}>{time.format(end)}</time></div>
    </> : <p className="chart-empty">{empty}</p>}
  </section>;
}

export function safePercent(value: number | null | undefined): number | null {
  if (value === null || value === undefined || !Number.isFinite(value)) return null;
  return Math.max(0, Math.min(100, value));
}

export function StatusIndicator({ label, status = "available" }: { label: string; status?: "available" | "warning" | "unavailable" | "error" }) {
  return <span className={`status-indicator ${status}`}><i aria-hidden="true" />{label}</span>;
}

export function RadialGauge({ label, value, detail, accent = "lime" }: { label: string; value: number | null; detail?: ReactNode; accent?: "lime" | "warning" }) {
  const percent = safePercent(value);
  return <section className="viz-card radial-card" aria-label={label}>
    <h2>{label}</h2>
    <svg className="radial-gauge" viewBox="0 0 200 120" role="img" aria-label={percent === null ? `${label}: unavailable` : `${label}: ${percent.toFixed(1)}%`}>
      <path className="radial-track" d="M20 100A80 80 0 0 1 180 100" pathLength="100" />
      {percent !== null && <path className={`radial-value ${accent}`} d="M20 100A80 80 0 0 1 180 100" pathLength="100" strokeDasharray={`${percent} 100`} />}
    </svg>
    <strong className="radial-number">{percent === null ? "—" : `${percent.toFixed(1)}%`}</strong>
    {detail && <p className="viz-detail">{detail}</p>}
  </section>;
}

export function StorageDonut({ label, usedPercent, freeLabel, totalLabel, warning, statusLabel }: { label: string; usedPercent: number | null; freeLabel: string; totalLabel: string; warning?: boolean; statusLabel?: string }) {
  const percent = safePercent(usedPercent);
  return <section className={`viz-card storage-donut-card ${warning ? "warning" : ""}`} aria-label={label}>
    <h2>{label}</h2>
    <div className="donut-wrap">
      <svg className="storage-donut" viewBox="0 0 120 120" role="img" aria-label={percent === null ? `${label}: unavailable` : `${label}: ${percent.toFixed(1)}% used`}>
        <circle className="donut-track" cx="60" cy="60" r="45" />
        {percent !== null && <circle className="donut-value" cx="60" cy="60" r="45" pathLength="100" strokeDasharray={`${percent} 100`} />}
      </svg>
      <div><strong>{percent === null ? "—" : `${percent.toFixed(1)}%`}</strong><span>{freeLabel}</span><small>{totalLabel}</small></div>
    </div>
    <StatusIndicator label={statusLabel ?? (warning ? "Nearly full" : "Normal")} status={warning ? "warning" : "available"} />
  </section>;
}

export function ResourceHistoryChart({ label, samples, emptyLabel, detailLabel = "60 seconds · real samples only" }: { label: string; samples: number[]; emptyLabel: string; detailLabel?: string }) {
  const valid = samples.map(safePercent).filter((v): v is number => v !== null);
  const points = valid.map((value, index) => `${(index / Math.max(1, valid.length - 1)) * 100},${100 - value}`).join(" ");
  return <section className="viz-card history-card" aria-label={label}>
    <div className="history-heading"><h2>{label}</h2><strong>{valid.length ? `${valid[valid.length - 1].toFixed(1)}%` : "—"}</strong></div>
    {valid.length < 2 ? <p className="viz-empty" role="status">{emptyLabel}</p> : <svg className="history-chart" viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label={`${label} history from real samples`}><path className="history-grid" d="M0 25H100M0 50H100M0 75H100" /> <polyline points={points} /></svg>}
    <p className="viz-detail">{detailLabel}</p>
  </section>;
}

export function BatteryIndicator({ level, charging, unavailable }: { level: number | null; charging: string | null; unavailable: string }) {
  const percent = safePercent(level);
  return <section className="viz-card battery-card" aria-label="Battery"><div className="battery-icon"><span className={percent === null ? "unavailable" : undefined} style={percent === null ? undefined : { width: `${percent}%` }} /></div><div><h2>Battery</h2><strong>{percent === null ? "—" : `${percent.toFixed(0)}%`}</strong><p>{percent === null ? unavailable : charging ?? unavailable}</p></div></section>;
}

export function StorageTreemap({ entries, emptyLabel, title = "Storage map", ariaLabel = "Treemap proportional to observed logical file sizes" }: { entries: Array<{ relativePath: string; sizeBytes: number | null }>; emptyLabel: string; title?: string; ariaLabel?: string }) {
  const known = entries.filter(entry => entry.sizeBytes !== null && Number.isFinite(entry.sizeBytes) && entry.sizeBytes > 0).slice(0, 20);
  const total = known.reduce((sum, entry) => sum + (entry.sizeBytes ?? 0), 0);
  return <section className="treemap-section" aria-labelledby="treemap-title"><h3 id="treemap-title">{title}</h3>{known.length === 0 || total <= 0 ? <p className="viz-empty">{emptyLabel}</p> : <div className="treemap" role="img" aria-label={ariaLabel}>{known.map(entry => <div className="treemap-cell" key={entry.relativePath} style={{ flexGrow: entry.sizeBytes ?? 0 }} title={entry.relativePath}>{entry.relativePath}</div>)}</div>}</section>;
}

export function RankedFileList({ entries, emptyLabel, formatSize, title = "Largest observed files" }: { entries: Array<{ relativePath: string; sizeBytes: number | null }>; emptyLabel: string; formatSize: (value: number | null) => string; title?: string }) {
  return <section className="ranked-list" aria-labelledby="ranked-title"><h3 id="ranked-title">{title}</h3>{entries.length === 0 ? <p className="viz-empty">{emptyLabel}</p> : <ol>{entries.map(entry => <li key={entry.relativePath}><span title={entry.relativePath}>{entry.relativePath}</span><strong>{formatSize(entry.sizeBytes)}</strong></li>)}</ol>}</section>;
}
