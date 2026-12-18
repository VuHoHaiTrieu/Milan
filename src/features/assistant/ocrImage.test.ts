import { describe, expect, it } from "vitest";
import { pngDimensions } from "./ocrImage";

function header(width: number, height: number) {
  const bytes = new Uint8Array(24);
  bytes.set([137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82]);
  const view = new DataView(bytes.buffer);
  view.setUint32(16, width);
  view.setUint32(20, height);
  return bytes.buffer;
}

describe("OCR PNG dimensions", () => {
  it("accepts a bounded PNG before calling the browser decoder", () => {
    expect(pngDimensions(header(1920, 1000))).toEqual({ width: 1920, height: 1000 });
  });

  it("rejects invalid headers and excessive decoded size", () => {
    for (const prefix of [new ArrayBuffer(24), header(0, 1), header(4096, 4096), header(0xffffffff, 1)]) {
      expect(() => pngDimensions(prefix)).toThrow("ocr_invalid_image");
    }
  });
});
