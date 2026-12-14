import { describe, expect, it } from "vitest";
import { renderToStaticMarkup } from "react-dom/server";
import { safePercent, TimedChart } from "./visualization";

describe("visualization value safety", () => {
  it("keeps valid values inside the display range", () => {
    expect(safePercent(0)).toBe(0);
    expect(safePercent(100)).toBe(100);
    expect(safePercent(-10)).toBe(0);
    expect(safePercent(120)).toBe(100);
  });
  it("does not turn unknown or invalid values into zero", () => {
    expect(safePercent(null)).toBeNull();
    expect(safePercent(undefined)).toBeNull();
    expect(safePercent(Number.NaN)).toBeNull();
    expect(safePercent(Number.POSITIVE_INFINITY)).toBeNull();
  });
  it("keeps unavailable battery values separate from a zero-percent fill", () => {
    expect(safePercent(null)).toBeNull();
    expect(safePercent(0)).toBe(0);
  });
  it("breaks a time series at a missing sample and labels its units", () => {
    const html = renderToStaticMarkup(<TimedChart title="Network traffic" language="en" series={["Receive"]} unit="KiB/s" empty="Waiting" samples={[
      { at: 1000, values: [1] }, { at: 3000, values: [null] }, { at: 8000, values: [4] },
    ]} />);
    const curve = html.match(/class="chart-series" d="([^"]+)"/)?.[1] ?? "";
    expect(curve.match(/M/g)).toHaveLength(2);
    expect(curve).not.toContain("L");
    expect(html).toContain("KiB/s");
  });
});
