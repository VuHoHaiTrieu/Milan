const maxPngBytes = 8 * 1024 * 1024;
const pngHeader = [137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82];

export function candidatePng(file: File): boolean {
  return /\.png$/i.test(file.name) && file.size >= 33 && file.size <= maxPngBytes;
}

export function pngDimensions(bytes: ArrayBuffer): { width: number; height: number } {
  const prefix = new Uint8Array(bytes);
  if (prefix.length < 24 || pngHeader.some((byte, offset) => prefix[offset] !== byte)) {
    throw new Error("ocr_invalid_image");
  }
  const view = new DataView(bytes);
  const width = view.getUint32(16);
  const height = view.getUint32(20);
  if (!width || !height || width > 4096 || height > 4096 || width * height > 2_000_000) {
    throw new Error("ocr_invalid_image");
  }
  return { width, height };
}

export async function decodeOcrImage(file: File) {
  if (!candidatePng(file)) throw new Error("ocr_invalid_image");
  const { width, height } = pngDimensions(await file.slice(0, 24).arrayBuffer());
  const bitmap = await createImageBitmap(file).catch(() => { throw new Error("ocr_invalid_image"); });
  try {
    if (bitmap.width !== width || bitmap.height !== height) throw new Error("ocr_invalid_image");
    const canvas = document.createElement("canvas");
    canvas.width = width;
    canvas.height = height;
    const context = canvas.getContext("2d", { willReadFrequently: true });
    if (!context) throw new Error("ocr_failed");
    context.fillStyle = "white";
    context.fillRect(0, 0, width, height);
    context.drawImage(bitmap, 0, 0);
    const rgba = context.getImageData(0, 0, width, height).data;
    const pixels = new Uint8Array(width * height);
    for (let i = 0, offset = 0; i < pixels.length; i++, offset += 4) {
      pixels[i] = (77 * rgba[offset] + 150 * rgba[offset + 1] + 29 * rgba[offset + 2]) >> 8;
    }
    canvas.width = 0;
    return { width, height, pixels };
  } finally {
    bitmap.close();
  }
}
