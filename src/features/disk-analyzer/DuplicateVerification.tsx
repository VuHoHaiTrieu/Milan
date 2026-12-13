import { useEffect, useRef, useState } from "react";
import {
  cancelDuplicateVerification, getDuplicateVerification, verifyDuplicateContents,
  type DuplicateVerification as Report,
} from "../../app/device";
import { poll } from "./poll";

const copy = {
  vi: {
    title: "Xác minh nội dung", start: "So sánh nội dung tệp", stop: "Dừng xác minh",
    awaitingConsent: "Chờ bạn xác nhận quyền đọc trong hộp thoại Windows.",
    running: "Đang đối chiếu nội dung…", declined: "Đã bỏ qua yêu cầu đọc nội dung.",
    completed: "Đã kết thúc xác minh.", cancelled: "Đã dừng xác minh.",
    failed: "Không thể đọc trong phạm vi này. Hãy chọn và quét lại thư mục.",
    notEligible: "Không có nhóm phù hợp để đọc trong giới hạn của lượt xác minh này.",
    busy: "Đang có một lượt xác minh khác.",
    stopFailed: "Chưa dừng được. Bạn có thể thử lại.",
    byteBudget: "Ngân sách đọc đã dùng", tested: "Tệp đã xử lý", unknown: "Tệp bỏ qua",
    changed: "Tệp thay đổi", aliases: "Tệp có nhiều liên kết",
    limited: "Một số mục nằm ngoài giới hạn xác minh.",
    confirmed: "Nhóm đã xác minh trùng nội dung", noResult: "Chưa xác minh được nhóm trùng.",
  },
  en: {
    title: "Content verification", start: "Compare file contents", stop: "Stop verification",
    awaitingConsent: "Waiting for your consent to read in the Windows dialog.",
    running: "Comparing file contents…", declined: "Content reading was skipped.",
    completed: "Verification finished.", cancelled: "Verification stopped.",
    failed: "Milan could not read this selection. Choose and scan the folder again.",
    notEligible: "No groups qualify for this verification run.",
    busy: "Another verification is running.",
    stopFailed: "Milan could not stop verification. You can retry.",
    byteBudget: "Read budget used", tested: "Files processed", unknown: "Files skipped",
    changed: "Changed files", aliases: "Files with multiple links",
    limited: "Some entries were outside the verification limits.",
    confirmed: "Groups with verified matching content", noResult: "No duplicate groups were verified.",
  },
} as const;

function isActive(report: Report | null): boolean {
  return report?.status === "running" || report?.status === "awaitingConsent";
}

export default function DuplicateVerification({ jobId, language }: { jobId: string; language: "vi" | "en" }) {
  const [report, setReport] = useState<Report | null>(null);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<"notEligible" | "busy" | "failed" | "stopFailed" | null>(null);
  const requesting = useRef(false);
  const alive = useRef(false);
  const t = copy[language];
  const count = (value: number) => new Intl.NumberFormat(language).format(value);
  const displayBudget = (value: number) => `${new Intl.NumberFormat(language, { maximumFractionDigits: 2 }).format(value / 1_048_576)} MiB`;

  useEffect(() => {
    alive.current = true;
    void getDuplicateVerification(jobId).then(value => {
      if (alive.current && !requesting.current) setReport(value);
    }).catch(() => { if (alive.current) setError("failed"); });
    return () => {
      alive.current = false;
      if (requesting.current) void cancelDuplicateVerification(jobId).catch(() => {});
    };
  }, [jobId]);

  const observing = pending || isActive(report);
  useEffect(() => {
    if (!observing) return;
    return poll(() => getDuplicateVerification(jobId), state => {
      // A previous terminal report can still be visible while opening a new dialog.
      if (!state || (requesting.current && !isActive(state))) return false;
      setReport(state);
      return !isActive(state);
    }, () => { if (alive.current) setError("failed"); });
  }, [jobId, observing]);

  async function start() {
    if (requesting.current || isActive(report)) return;
    requesting.current = true;
    setPending(true);
    setReport(null);
    setError(null);
    try {
      const result = await verifyDuplicateContents(jobId, language);
      if (alive.current) setReport(result);
    } catch (reason) {
      if (alive.current) setError(reason === "no_verifiable_candidates" ? "notEligible" : reason === "verification_busy" ? "busy" : "failed");
    } finally {
      requesting.current = false;
      if (alive.current) setPending(false);
    }
  }

  async function stop() {
    try {
      await cancelDuplicateVerification(jobId);
    } catch {
      if (alive.current) setError("stopFailed");
    }
  }

  const hasResults = report?.status === "completed" || report?.status === "cancelled";
  return <section className="duplicate-candidates" aria-labelledby="duplicate-verification-title">
    <h3 id="duplicate-verification-title">{t.title}</h3>
    <div className="settings-actions">
      <button type="button" disabled={observing} onClick={() => void start()}>{t.start}</button>
      {report?.status === "running" && <button type="button" onClick={() => void stop()}>{t.stop}</button>}
    </div>
    {(pending || report) && <p role="status">{t[report?.status ?? "awaitingConsent"]}</p>}
    {error && <p role="alert">{t[error]}</p>}
    {(report?.status === "running" || hasResults) && report && <>
      <p>{t.tested} {count(report.checkedFiles)}/{count(report.plannedFiles)} · {t.byteBudget} {displayBudget(report.bytesCharged)} / {displayBudget(report.budgetBytes)}</p>
      <progress aria-label={t.tested} max={report.plannedFiles} value={report.checkedFiles} />
    </>}
    {hasResults && report && <>
      {(report.skipped > 0 || report.changed > 0 || report.hardLinks > 0) && <p>
        {t.unknown} {count(report.skipped)} · {t.changed} {count(report.changed)} · {t.aliases} {count(report.hardLinks)}
      </p>}
      {report.limited && <p>{t.limited}</p>}
      {report.groups.length ? <>
        <h4>{t.confirmed}</h4>
        {report.groups.map(group => <article key={group.files[0]}>
          <strong>{count(group.sizeBytes)} B</strong>
          <ul>{group.files.map(path => <li dir="auto" key={path}>{path}</li>)}</ul>
        </article>)}
      </> : <p>{t.noResult}</p>}
    </>}
  </section>;
}
