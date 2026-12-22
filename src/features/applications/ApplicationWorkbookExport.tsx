import { useRef, useState } from "react";
import { saveApplicationWorkbook } from "../../app/device";
import { Button, Dialog } from "../../components/atlas";

type Language = "vi" | "en";

function errorMessage(code: string, language: Language) {
  const vi = language === "vi";
  if (code === "report_expired") return vi ? "Danh sách đã hết hạn. Hãy đọc lại danh sách và thử lại." : "The inventory has expired. Read it again and retry.";
  if (code === "report_already_exists") return vi ? "Tệp đã tồn tại. Hãy chọn tên mới." : "The file already exists. Choose a new name.";
  if (code === "report_incomplete_file") return vi ? "Chưa xác minh được tệp. Tệp đích có thể chưa hoàn chỉnh." : "The file could not be verified. It may be incomplete.";
  if (code === "report_invalid_path") return vi ? "Chọn tên .xlsx mới trong thư mục cục bộ có thể truy cập." : "Choose a new .xlsx file in an accessible local folder.";
  if (code === "assistant_busy") return vi ? "Milan đang xử lý yêu cầu khác." : "Milan is handling another request.";
  return vi ? "Không thể lưu bảng tính." : "Could not save the workbook.";
}

export default function ApplicationWorkbookExport({
  id, rows, reportedSizes, language, disabled, onBusyChange,
}: {
  id: number;
  rows: number;
  reportedSizes: number;
  language: Language;
  disabled: boolean;
  onBusyChange?: (busy: boolean) => void;
}) {
  const vi = language === "vi";
  const [preview, setPreview] = useState(false);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [savedName, setSavedName] = useState<string | null>(null);
  const inFlight = useRef(false);
  const title = vi ? "Xuất dung lượng ứng dụng (.xlsx)" : "Export application sizes (.xlsx)";

  async function save() {
    if (inFlight.current || disabled) return;
    inFlight.current = true;
    setPreview(false);
    setSaving(true);
    onBusyChange?.(true);
    setSavedName(null);
    setError(null);
    try {
      const receipt = await saveApplicationWorkbook(id, crypto.randomUUID(), language);
      if (receipt) setSavedName(receipt.name);
    } catch (reason) {
      setError(reason instanceof Error ? reason.message : String(reason));
    } finally {
      inFlight.current = false;
      setSaving(false);
      onBusyChange?.(false);
    }
  }

  return <div className="button-row">
    <Button disabled={disabled || saving} onClick={() => setPreview(true)}>{title}</Button>
    {saving && <span role="status">{vi ? "Đang lưu bảng tính…" : "Saving the workbook…"}</span>}
    {savedName && <span role="status">{vi ? "Đã lưu và kiểm tra tệp" : "Saved and verified"} <strong dir="auto">{savedName}</strong></span>}
    {error && <span className="notice error" role="alert">{errorMessage(error, language)}</span>}
    {preview && <Dialog label={title} closeLabel={vi ? "Đóng" : "Close"} onClose={() => setPreview(false)}>
      <p>{vi
        ? `Xuất toàn bộ ${rows} mục trong lần đọc hiện tại, gồm ${reportedSizes} mục có dung lượng. Bảng sắp xếp theo dung lượng giảm dần và tính tổng phần đã báo cáo, gồm cả ước tính từ bộ cài.`
        : `Export all ${rows} entries from the current inventory, including ${reportedSizes} with reported sizes. The workbook sorts by size and totals reported values, including installer estimates.`}</p>
      <Button tone="primary" disabled={disabled} onClick={() => void save()}>{vi ? "Chọn vị trí lưu tệp mới" : "Choose where to save a new file"}</Button>
    </Dialog>}
  </div>;
}
