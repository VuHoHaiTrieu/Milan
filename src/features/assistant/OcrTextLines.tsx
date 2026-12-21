import { useEffect, useRef, useState } from "react";
import { Button } from "../../components/atlas";
import type { OcrReading } from "../../app/device";

export default function OcrTextLines({ reading, bitmap, language }: {
  reading: OcrReading;
  bitmap: { width: number; height: number; pixels: Uint8Array };
  language: "vi" | "en";
}) {
  const [selected, setSelected] = useState<number | null>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const region = selected === null ? null : reading.regions?.[selected];

  useEffect(() => {
    const context = canvas.current?.getContext("2d");
    if (!context || !region) return;
    const { width, height, pixels } = bitmap;
    const frame = context.createImageData(width, height);
    for (let index = 0, offset = 0; index < pixels.length; index++, offset += 4) {
      frame.data[offset] = pixels[index];
      frame.data[offset + 1] = pixels[index];
      frame.data[offset + 2] = pixels[index];
      frame.data[offset + 3] = 255;
    }
    context.putImageData(frame, 0, 0);
    context.save();
    context.translate(width / 2, height / 2);
    context.rotate((reading.textAngle ?? 0) * Math.PI / 180);
    context.translate(-width / 2, -height / 2);
    context.strokeStyle = "#14211c";
    context.lineWidth = 5;
    context.strokeRect(region.x, region.y, region.width, region.height);
    context.strokeStyle = "#c5ef99";
    context.lineWidth = 2;
    context.strokeRect(region.x, region.y, region.width, region.height);
    context.restore();
  }, [bitmap, region, reading.textAngle]);

  return <>
    <ol>{reading.lines.map((line, index) => <li key={index} dir="auto">
      {reading.regions?.[index] ? <Button aria-pressed={selected === index}
        onClick={() => setSelected(current => current === index ? null : index)}>
        {line}
      </Button> : line}
    </li>)}</ol>
    {region && <canvas ref={canvas} className="assistant-ocr-region" width={bitmap.width} height={bitmap.height}
      role="img" aria-label={language === "vi" ? `Vị trí dòng ${(selected ?? 0) + 1}` : `Position of line ${(selected ?? 0) + 1}`} />}
  </>;
}
