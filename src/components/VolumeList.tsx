import type { DeviceSnapshot } from "../app/device";
import { calculateUsagePercent, formatBytes, isNearlyFull } from "../app/format";

export default function VolumeList({ volumes, language, android = false }: { volumes: DeviceSnapshot["storage"]; language: "vi" | "en"; android?: boolean }) {
  const vi = language === "vi";
  const unavailable = vi ? "Chưa khả dụng" : "Unavailable";
  return volumes.length === 0 ? <p className="muted">{unavailable}</p> : <ul className="volume-list">{volumes.map((drive, index) => {
    const { totalBytes, availableBytes } = drive;
    const used = totalBytes.value !== null && availableBytes.value !== null ? totalBytes.value - availableBytes.value : null;
    const percent = calculateUsagePercent(used, totalBytes.value);
    const name = android ? (vi ? "Bộ nhớ trong" : "Internal storage") : [drive.name.value, drive.mountPoint.value].filter(Boolean).join(" · ") || unavailable;
    return <li key={`${drive.mountPoint.value}-${index}`}><strong>{name}</strong>
      {percent !== null && <progress max={100} value={percent} data-warning={isNearlyFull(percent)} aria-label={`${name} · ${vi ? "Đã dùng" : "Used"}`} />}
      <small>{vi ? "Trống" : "Free"} {availableBytes.value === null ? unavailable : formatBytes(availableBytes.value)} ·
        {vi ? " Đã dùng " : " Used "}{used === null ? unavailable : formatBytes(used)} ·
        {vi ? " Tổng " : " Total "}{totalBytes.value === null ? unavailable : formatBytes(totalBytes.value)}</small>
    </li>;
  })}</ul>;
}
