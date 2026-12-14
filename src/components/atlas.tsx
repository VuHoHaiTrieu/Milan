import { useEffect, useRef, type ButtonHTMLAttributes, type ReactNode } from "react";

const icons = {
  overview: <><rect x="3" y="3" width="8" height="10" rx="1.5"/><rect x="14" y="3" width="7" height="5" rx="1.5"/><rect x="3" y="16" width="8" height="5" rx="1.5"/><rect x="14" y="11" width="7" height="10" rx="1.5"/></>,
  assistant: <><rect x="4" y="7" width="16" height="12" rx="5"/><path d="M12 7V4m-3 9h.01m5.99 0h.01" strokeWidth="2.2"/></>,
  resources: <><rect x="3" y="3" width="18" height="18" rx="4"/><path d="m3 13 4-3 4 6 5-8 5 4"/></>,
  storage: <><path d="m3 13 4-8h10l4 8v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2zm0 0h18m-14 3h.01m3 0h.01"/></>,
  applications: <><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18m-14-2h.01m3 0h.01"/></>,
  battery: <path d="M7 6H5a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2m8-12h2a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2h-2m7-8v4M13 7l-4 6h4l-2 4"/>,
  optimization: <path d="M5.6 19a9 9 0 1 1 12.8 0M12 13l5-5m-3 7a2 2 0 1 0-4 0 2 2 0 0 0 4 0Z"/>,
  automation: <><rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/><path d="M7 10v5a2 2 0 0 0 2 2h5"/></>,
  activity: <path d="M4 9a9 9 0 1 1-.5 5M4 4v5h5m3-3v6l4 3"/>,
  settings: <><path d="m10 3-1 2-2 1-2 .1-1.6 2.8 1 1.9v2l-1 1.9L5 17.5l2 .1 2 1 1 2h4l1-2 2-1 2-.1 1.6-2.8-1-1.9v-2l1-1.9L19 6.1 17 6l-2-1-1-2z"/><circle cx="12" cy="12" r="3"/></>,
  more: <path d="M5 12h.01M12 12h.01M19 12h.01" strokeWidth="3"/>,
  sidebar: <><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/></>,
  arrow: <path d="M4 12h15m-6-6 6 6-6 6"/>,
  up: <path d="M12 20V4m-6 6 6-6 6 6"/>,
  close: <path d="m6 6 12 12M18 6 6 18"/>,
  stop: <rect x="6" y="6" width="12" height="12" rx="2"/>,
  check: <path d="m5 12 4 4L19 6"/>,
  warning: <><path d="m12 4 9 15H3zm0 5v4m0 3h.01"/></>,
  clock: <><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></>,
  filter: <path d="M4 7h16M7 12h10m-7 5h4"/>,
  theme: <path d="M21 12a9 9 0 1 1-9-9 7 7 0 0 0 9 9Z"/>,
} as const;

export type IconName = keyof typeof icons;
export function AtlasIcon({ name }: { name: IconName }) {
  return <svg className="atlas-icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">{icons[name]}</svg>;
}

export function Button({ tone = "neutral", className = "", type = "button", ...props }: ButtonHTMLAttributes<HTMLButtonElement> & { tone?: "neutral" | "primary" | "quiet" }) {
  return <button type={type} className={`atlas-button ${className}`} data-tone={tone} {...props} />;
}

export function IconButton({ icon, label, ...props }: Omit<ButtonHTMLAttributes<HTMLButtonElement>, "aria-label" | "children"> & { icon: IconName; label: string }) {
  return <Button tone="quiet" aria-label={label} title={label} {...props}><AtlasIcon name={icon} /></Button>;
}

export function Badge({ children, state = "neutral" }: { children: ReactNode; state?: "neutral" | "good" | "warning" | "error" }) {
  return <span className="atlas-badge" data-state={state}>{children}</span>;
}

export function MetricCard({ label, value, detail, percent, warning = false }: { label: string; value: ReactNode; detail?: ReactNode; percent?: number | null; warning?: boolean }) {
  return <section className="atlas-card atlas-metric"><span>{label}</span><strong>{value}</strong>{typeof percent === "number" && Number.isFinite(percent) &&
    <progress value={Math.min(100, Math.max(0, percent))} max={100} aria-label={label} data-warning={warning} />}{detail && <small>{detail}</small>}</section>;
}

export function EmptyState({ icon, title, children }: { icon: IconName; title: string; children?: ReactNode }) {
  return <div className="atlas-empty"><span className="atlas-tile"><AtlasIcon name={icon} /></span><h2>{title}</h2>{children}</div>;
}

export function Pagination({ page, pages, count, language, onPage }: { page: number; pages: number; count: number; language: "vi" | "en"; onPage: (page: number) => void }) {
  const vi = language === "vi";
  return <nav className="pagination" aria-label={vi ? "Phân trang" : "Pagination"}>
    <span>{count.toLocaleString(language)} {vi ? "mục" : "entries"}</span>
    <Button onClick={() => onPage(page - 1)} disabled={page === 0}>{vi ? "Trước" : "Previous"}</Button>
    <span aria-live="polite">{page + 1}/{pages}</span>
    <Button onClick={() => onPage(page + 1)} disabled={page + 1 >= pages}>{vi ? "Sau" : "Next"}</Button>
  </nav>;
}

export function Dialog({ children, label, closeLabel, onClose, drawer = false }: { children: ReactNode; label: string; closeLabel: string; onClose: () => void; drawer?: boolean }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const element = ref.current;
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null;
    element?.showModal();
    return () => {
      if (element?.open) element.close();
      if (previous?.isConnected && document.activeElement === document.body) previous.focus({ preventScroll: true });
    };
  }, []);
  return <dialog ref={ref} className={`atlas-dialog${drawer ? " atlas-drawer" : ""}`} aria-label={label} onCancel={event => { event.preventDefault(); onClose(); }}>
    <header><h2>{label}</h2><IconButton icon="close" label={closeLabel} onClick={onClose} /></header>{children}
  </dialog>;
}
