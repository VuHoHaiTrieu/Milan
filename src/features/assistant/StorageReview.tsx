import { useEffect, useRef, useState } from "react";
import { withTimeout } from "../../app/asyncRequest";
import {
  cancelStorageScan, discoverCleanupCandidates, getStorageScan,
  saveStorageSnapshot, startAssistantStorageReview,
  type CandidateDiscovery, type ScanJob,
} from "../../app/device";
import { formatBytes } from "../../app/format";
import { Button } from "../../components/atlas";
import { poll } from "../disk-analyzer/poll";
import { storageCategoryLabel } from "../disk-analyzer/StorageAnalyzer";

function active(status: ScanJob["status"]) {
  return status === "pending" || status === "running" || status === "cancelling";
}

export default function StorageReview({ id, language, disabled }: { id: string; language: "vi" | "en"; disabled: boolean }) {
  const vi = language === "vi";
  const [job, setJob] = useState<ScanJob | null>(null);
  const [choosing, setChoosing] = useState(false);
  const [unavailable, setUnavailable] = useState(false);
  const [retry, setRetry] = useState(0);
  const [stopping, setStopping] = useState(false);
  const [scanError, setScanError] = useState(false);
  const [policy, setPolicy] = useState<CandidateDiscovery | "unavailable" | null>(null);
  const [policyRetry, setPolicyRetry] = useState(0);
  const [save, setSave] = useState<"idle" | "saving" | "saved" | "failed">("idle");
  const mounted = useRef(false);
  const running = useRef<string | null>(null);
  const jobId = job?.jobId;
  const scanning = job !== null && active(job.status);
  const result = job?.result;
  const hasResult = !!result && !scanning;
  const number = new Intl.NumberFormat(language);

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (running.current) void cancelStorageScan(running.current).catch(() => undefined);
    };
  }, []);

  useEffect(() => {
    if (!jobId || !scanning) return;
    return poll(() => withTimeout(getStorageScan(jobId), 10_000), value => {
      if (!active(value.status)) running.current = null;
      setJob(value);
      return !active(value.status);
    }, () => setScanError(true));
  }, [jobId, scanning, retry]);

  useEffect(() => {
    if (!jobId || !hasResult) return;
    let stale = false;
    void withTimeout(discoverCleanupCandidates(jobId), 10_000).then(
      value => { if (!stale) setPolicy(value); },
      () => { if (!stale) setPolicy("unavailable"); },
    );
    return () => { stale = true; };
  }, [jobId, hasResult, policyRetry]);

  async function chooseFolder() {
    setChoosing(true);
    setScanError(false);
    try {
      const started = await startAssistantStorageReview(id, crypto.randomUUID(), language);
      if (!started) return;
      if (!mounted.current) {
        await cancelStorageScan(started.jobId);
        return;
      }
      running.current = started.jobId;
      setJob(started);
    } catch (error) {
      if (mounted.current) {
        setUnavailable(error === "storage_review_expired");
        setScanError(true);
      }
    } finally {
      if (mounted.current) setChoosing(false);
    }
  }

  async function stop(jobId: string) {
    setStopping(true);
    setScanError(false);
    try {
      await withTimeout(cancelStorageScan(jobId), 10_000);
      setRetry(value => value + 1);
    } catch {
      setScanError(true);
    } finally {
      setStopping(false);
    }
  }

  async function saveSummary(jobId: string) {
    setSave("saving");
    try {
      await saveStorageSnapshot(jobId);
      setSave("saved");
    } catch {
      setSave("failed");
    }
  }

  return <section className="assistant-approval assistant-storage-review" aria-label={vi ? "Đánh giá lưu trữ" : "Storage review"}>
    {!job && <>
      <p>{vi ? "Chọn một thư mục để Milan đo dung lượng, xếp hạng tệp và kiểm tra quy tắc dọn dẹp." : "Choose a folder for Milan to measure, rank files and check cleanup rules."}</p>
      <Button onClick={() => void chooseFolder()} disabled={choosing || disabled || unavailable}>
        {choosing ? (vi ? "Đang chờ chọn thư mục…" : "Waiting for folder selection…") : (vi ? "Chọn thư mục để đánh giá" : "Choose folder for review")}
      </Button>
    </>}
    {job && <>
      <p role="status">{scanning ? (stopping || job.status === "cancelling" ? (vi ? "Đang dừng quét…" : "Stopping scan…") : (vi ? "Đang quét thư mục…" : "Scanning folder…"))
        : job.status === "completed" ? (vi ? "Đã quét xong" : "Scan completed")
        : job.status === "cancelled" ? (vi ? "Đã dừng quét" : "Scan cancelled")
        : (vi ? "Không thể hoàn tất quét" : "Scan could not finish")}</p>
      <p>{number.format(job.progress.filesProcessed)} {vi ? "tệp" : "files"} · {formatBytes(job.progress.bytesKnown, language)} {vi ? "dung lượng logic" : "logical size"}</p>
      {scanning && job.status !== "cancelling" && <Button disabled={stopping} onClick={() => void stop(job.jobId)}>{vi ? "Dừng quét" : "Cancel scan"}</Button>}
      {result && <>
        <p dir="auto">{result.scope.displayName}</p>
        {(result.partial || result.progress.inaccessibleEntries > 0 || result.progress.unknownSizeEntries > 0) && <p>
          {vi ? "Kết quả một phần" : "Partial results"} · {number.format(result.progress.inaccessibleEntries)} {vi ? "mục không đọc được" : "inaccessible entries"} · {number.format(result.progress.unknownSizeEntries)} {vi ? "mục chưa rõ dung lượng" : "entries with unknown size"}
        </p>}
        {!!result.categories?.length && <details><summary>{vi ? "Dung lượng theo nhóm tệp" : "Size by file category"}</summary><ul>
          {result.categories.map(category => <li key={category.category}>{storageCategoryLabel(category.category, language)} · {formatBytes(category.logicalBytes, language)}</li>)}
        </ul></details>}
        {!!result.largestFiles.length && <details open><summary>{vi ? "Tệp lớn nhất để xem lại" : "Largest files to review"}</summary><ol>
          {result.largestFiles.slice(0, 5).map(file => <li key={file.relativePath}><bdi>{file.relativePath}</bdi> · {file.sizeBytes === null ? (vi ? "Chưa rõ dung lượng" : "Unknown size") : formatBytes(file.sizeBytes, language)}</li>)}
        </ol></details>}
        <p>{policy === "unavailable" ? (vi ? "Chưa kiểm tra được quy tắc dọn dẹp." : "Cleanup rules could not be checked.")
          : !policy ? (vi ? "Đang đối chiếu quy tắc dọn dẹp…" : "Checking cleanup rules…")
          : policy.candidates.length === 0
            ? (vi ? `Quy tắc hiện tại chưa xác nhận tệp nào đủ điều kiện dọn trong dữ liệu đã quét. Số tệp đã loại khỏi đề xuất: ${number.format(policy.excludedCount)}.`
              : `Current rules verified no eligible cleanup files in the scanned data. Files excluded from suggestions: ${number.format(policy.excludedCount)}.`)
            : (vi ? `${number.format(policy.candidates.length)} mục qua kiểm tra quy tắc. Mở Lưu trữ để xem chi tiết.` : `${number.format(policy.candidates.length)} entries passed the rules. Open Storage for details.`)}</p>
        <p className="muted">{vi ? "Chưa xác minh dung lượng có thể thu hồi. Hãy xem công dụng của tệp lớn trước khi chọn cách xử lý." : "Reclaimable space is unverified. Review what large files are used for before deciding what to do."}</p>
        {policy === "unavailable" && <Button onClick={() => { setPolicy(null); setPolicyRetry(value => value + 1); }}>{vi ? "Kiểm tra lại quy tắc" : "Check rules again"}</Button>}
        {job.status === "completed" && (save === "saved"
          ? <p role="status">{vi ? "Đã lưu vào lịch sử Lưu trữ" : "Saved to Storage history"}</p>
          : <Button disabled={save === "saving"} onClick={() => void saveSummary(job.jobId)}>
            {save === "saving" ? (vi ? "Đang lưu…" : "Saving…") : (vi ? "Lưu tóm tắt dung lượng" : "Save size summary")}
          </Button>)}
        {save === "failed" && <p role="status">{vi ? "Không lưu được tóm tắt. Bạn có thể thử lại." : "The summary could not be saved. You can retry."}</p>}
      </>}
    </>}
    {scanError && <p role="alert">{unavailable ? (vi ? "Yêu cầu đã hết hạn. Gửi lại câu hỏi để đánh giá thư mục." : "The request expired. Send the question again to review a folder.")
      : (vi ? "Không thực hiện được bước vừa rồi. Bạn có thể thử lại." : "The last step could not complete. You can retry.")}</p>}
    {scanError && scanning && <Button onClick={() => { setScanError(false); setRetry(value => value + 1); }}>{vi ? "Đọc lại tiến độ" : "Reconnect to scan"}</Button>}
  </section>;
}
