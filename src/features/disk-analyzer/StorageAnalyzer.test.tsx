import { describe, expect, it, vi, afterEach } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { ScanResultView, isCurrentScanUpdate, isEmptyComplete, isTerminal, snapshotPersistenceMessage } from "./StorageAnalyzer";
import { poll } from "./poll";
import { StorageSearchCriteria } from "./StorageSearch";
import type { ScanJob } from "../../app/device";

function fixture(): ScanJob {
  const progress = { filesProcessed: 0, directoriesProcessed: 1, bytesKnown: 0, inaccessibleEntries: 0, unknownSizeEntries: 0, isIndeterminate: true };
  return { jobId: "test", status: "completed", progress, error: null, result: { scope: { scopeId: "test", displayName: "fixture", platform: "test" }, progress, largestFiles: [], largestDirectories: [], errors: [], partial: false } };
}
afterEach(() => vi.useRealTimers());
describe("scan result states (render tests, not native runtime)", () => {
  it("displays assistant search filters as localized plain text", () => {
    const query = { extension: "pdf", nameContains: "<script>", minBytes: 1001, sort: "name" } as const;
    const vi = renderToStaticMarkup(<StorageSearchCriteria query={query} language="vi" />);
    const en = renderToStaticMarkup(<StorageSearchCriteria query={query} language="en" />);
    expect(vi).toContain("Tên chứa");
    expect(vi).toContain("&lt;script&gt;");
    expect(en).toContain("1,001 byte");
    expect(en).toContain("Path A–Z");
  });
  it("localizes snapshot persistence failures without exposing paths", () => {
    expect(snapshotPersistenceMessage("read", "en")).toContain("could not be read");
    expect(snapshotPersistenceMessage("save", "vi", "snapshot_write_error:space:112")).toContain("đã hết chỗ");
    expect(snapshotPersistenceMessage("save", "vi", "snapshot_commit_error:permission:5")).toContain("Tệp có thể đang được dùng");
    expect(snapshotPersistenceMessage("save", "vi", "snapshot_decode_error")).toContain("chỉ có trong phiên hiện tại");
    expect(snapshotPersistenceMessage("read", "en")).not.toContain("storage-snapshots.json");
  });
  it("does not call a failed or partial result empty", () => {
    const job = fixture(); expect(isEmptyComplete(job)).toBe(true);
    job.result!.partial = true; expect(isEmptyComplete(job)).toBe(false);
    job.status = "failed"; job.error = "permission_denied";
    const html = renderToStaticMarkup(<ScanResultView job={job} language="vi" />);
    expect(html).toContain("Phân tích thất bại"); expect(html).toContain("role=\"alert\"");
    expect(html).not.toContain("Không có tệp trong phạm vi đã quét");
  });
  it("renders localized terminal states, unknown sizes and escaped provider names", () => {
    const job = fixture(); job.status = "cancelled"; job.result!.partial = true;
    job.result!.largestFiles = [{ relativePath: "<script>越南</script>", sizeBytes: null, isDirectory: false }];
    job.result!.errors = [{ code: "provider_error", relativePath: "fixture" }, { code: "entry_quota", relativePath: null }];
    const html = renderToStaticMarkup(<ScanResultView job={job} language="vi" />);
    expect(html).toContain("Đã hủy"); expect(html).toContain("Không rõ kích thước");
    expect(html).toContain("&lt;script&gt;"); expect(html).not.toContain("<script>");
    expect(html).toContain("giới hạn tài nguyên");
    expect(isTerminal("cancelling")).toBe(false); expect(isTerminal("failed")).toBe(true);
  });
  it("renders real metadata summaries and folder breakdown without file contents", () => {
    const job = fixture();
    job.result!.largestFiles = [{ relativePath: "docs/report.pdf", sizeBytes: 2048, isDirectory: false, category: "documents", modifiedAtMs: 1 }];
    job.result!.largestDirectories = [{ relativePath: "docs", sizeBytes: 2048, isDirectory: true }];
    job.result!.categories = [{ category: "documents", fileCount: 1, logicalBytes: 2048 }];
    job.result!.ages = [{ bucket: "365d+", fileCount: 1, logicalBytes: 2048 }];
    const html = renderToStaticMarkup(<ScanResultView job={job} language="en" />);
    expect(html).toContain("Documents"); expect(html).toContain("Over 365 days"); expect(html).toContain("docs");
    expect(html).not.toContain("365d+");
    expect(html).not.toContain(">dominant-category<");
    expect(html).not.toContain("report contents");
  });
  it("labels same-size groups as unverified metadata candidates", () => {
    const job = fixture();
    job.result!.duplicateCandidates = [{ logicalSizeBytes: 2048, contentHashVerified: false, entries: [
      { relativePath: "one.bin", sizeBytes: 2048, isDirectory: false },
      { relativePath: "two.bin", sizeBytes: 2048, isDirectory: false },
    ] }];
    const html = renderToStaticMarkup(<ScanResultView job={job} language="en" />);
    expect(html).toContain("Possible duplicates");
    expect(html).toContain("Confirming a duplicate requires comparing the contents.");
    expect(html).toContain("one.bin");
  });
  it("renders scope-wide matches independently from the largest-file sample", () => {
    const job = fixture();
    job.progress.filesProcessed = 2;
    job.result!.largestFiles = [{ relativePath: "large.bin", sizeBytes: 10_000, isDirectory: false }];
    job.result!.search = {
      matched: 1,
      unknownMetadata: 1,
      entries: [{ relativePath: "nested/Báo cáo.PDF", sizeBytes: 40, isDirectory: false }],
    };
    const html = renderToStaticMarkup(<ScanResultView job={job} language="en" />);
    expect(html).toContain("File search results");
    expect(html).toContain("nested/Báo cáo.PDF");
    expect(html).toContain("Missing metadata for");
    expect(html).toContain("large.bin");
  });
});
describe("serial IPC polling", () => {
  it("protects cancellation and terminal states from out-of-order status reads", () => {
    const job = fixture();
    expect(isCurrentScanUpdate({ ...job, status: "cancelling" }, { ...job, status: "running" })).toBe(false);
    expect(isCurrentScanUpdate({ ...job, status: "cancelling" }, { ...job, status: "cancelled" })).toBe(true);
    expect(isCurrentScanUpdate(job, { ...job, status: "cancelling" })).toBe(false);
    expect(isCurrentScanUpdate({ ...job, status: "running" }, { ...job, jobId: "other" })).toBe(false);
  });
  it("never overlaps requests and suppresses late results on unmount", async () => {
    vi.useFakeTimers(); let resolve!: (value: number) => void;
    const read = vi.fn(() => new Promise<number>(r => { resolve = r; }));
    const receive = vi.fn(() => false); const error = vi.fn();
    const stop = poll(read, receive, error);
    await vi.advanceTimersByTimeAsync(2000); expect(read).toHaveBeenCalledTimes(1);
    stop(); resolve(1); await Promise.resolve(); expect(receive).not.toHaveBeenCalled();
  });
  it("reuses an in-flight read when StrictMode restarts the poller", async () => {
    vi.useFakeTimers(); let resolve!: (value: number) => void;
    const read = vi.fn(() => new Promise<number>(r => { resolve = r; }));
    const shared = { current: null as Promise<number> | null };
    const firstReceive = vi.fn(); const secondReceive = vi.fn();
    const stopFirst = poll(read, firstReceive, vi.fn(), undefined, shared);
    stopFirst();
    poll(read, secondReceive, vi.fn(), undefined, shared);
    expect(read).toHaveBeenCalledOnce();
    resolve(2); await Promise.resolve();
    expect(firstReceive).not.toHaveBeenCalled(); expect(secondReceive).toHaveBeenCalledWith(2);
  });
  it("stops at terminal result or picker timeout", async () => {
    vi.useFakeTimers(); const read = vi.fn(async () => "cancelled");
    poll(read, value => value === "cancelled", vi.fn(), 120000);
    await vi.advanceTimersByTimeAsync(2000); expect(read).toHaveBeenCalledTimes(1);
    const error = vi.fn(); poll(() => new Promise(() => {}), () => false, error, 1000);
    await vi.advanceTimersByTimeAsync(1001); expect(error).toHaveBeenCalledWith("picker_timeout");
  });
  it("surfaces provider/IPC errors instead of silent retry loops", async () => {
    vi.useFakeTimers(); const read = vi.fn(async () => { throw new Error("denied"); }); const failed = vi.fn();
    poll(read, () => false, failed); await vi.advanceTimersByTimeAsync(5000);
    expect(failed).toHaveBeenCalledOnce(); expect(read).toHaveBeenCalledOnce();
  });
});
