use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OcrReading {
    pub recognizer: String,
    pub lines: Vec<String>,
    pub regions: Vec<Option<TextRegion>>,
    pub text_angle: Option<f64>,
    pub truncated: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PdfReading {
    pub page: u32,
    pub page_count: u32,
    pub text: OcrReading,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub(crate) struct TextRegion {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[cfg(windows)]
impl TextRegion {
    fn from_word(rect: windows::Foundation::Rect, width: u32, height: u32) -> Option<Self> {
        let right = rect.X + rect.Width;
        let bottom = rect.Y + rect.Height;
        if ![rect.X, rect.Y, right, bottom]
            .into_iter()
            .all(f32::is_finite)
            || rect.Width <= 0.0
            || rect.Height <= 0.0
        {
            return None;
        }
        let x = rect.X.floor().clamp(0.0, width as f32) as u32;
        let y = rect.Y.floor().clamp(0.0, height as f32) as u32;
        let right = right.ceil().clamp(0.0, width as f32) as u32;
        let bottom = bottom.ceil().clamp(0.0, height as f32) as u32;
        if right <= x || bottom <= y {
            return None;
        }
        Some(Self {
            x,
            y,
            width: right - x,
            height: bottom - y,
        })
    }

    fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        let right = (self.x + self.width).max(other.x + other.width);
        let bottom = (self.y + self.height).max(other.y + other.height);
        Self {
            x,
            y,
            width: right - x,
            height: bottom - y,
        }
    }
}

#[cfg(windows)]
pub(crate) fn validate_bitmap(width: u32, height: u32, bytes: usize) -> Result<(), &'static str> {
    if (1..=4096).contains(&width)
        && (1..=4096).contains(&height)
        && width * height <= 2_000_000
        && bytes == (width * height) as usize
    {
        return Ok(());
    }
    Err("ocr_invalid_image")
}

#[cfg(windows)]
mod native {
    use super::{OcrReading, TextRegion, validate_bitmap};
    use crate::desktop_com::WinRtApartment;
    use std::time::{Duration, Instant};
    use windows::{
        Globalization::Language,
        Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
        Media::Ocr::{OcrEngine, OcrLine},
        Security::Cryptography::CryptographicBuffer,
        core::HSTRING,
    };

    fn language(tag: &str) -> Result<Language, &'static str> {
        let locale = match tag {
            "vi" => "vi-VN",
            "en" => "en-US",
            _ => return Err("ocr_invalid_language"),
        };
        Language::CreateLanguage(&HSTRING::from(locale)).map_err(|_| "ocr_unavailable")
    }

    pub(crate) fn languages() -> Result<Vec<&'static str>, &'static str> {
        let _apartment = WinRtApartment::enter().map_err(|_| "ocr_unavailable")?;
        let mut supported = Vec::new();
        for tag in ["vi", "en"] {
            if OcrEngine::IsLanguageSupported(&language(tag)?).map_err(|_| "ocr_unavailable")? {
                supported.push(tag);
            }
        }
        Ok(supported)
    }

    fn line_region(
        line: &OcrLine,
        width: u32,
        height: u32,
        word_budget: &mut u32,
    ) -> Option<TextRegion> {
        let words = line.Words().ok()?;
        let count = words.Size().ok()?;
        if count == 0 || count > *word_budget {
            return None;
        }
        *word_budget -= count;
        let word = |index| {
            TextRegion::from_word(words.GetAt(index).ok()?.BoundingRect().ok()?, width, height)
        };
        let mut region = word(0)?;
        for index in 1..count {
            region = region.union(word(index)?);
        }
        Some(region)
    }

    pub(crate) fn recognize(
        width: u32,
        height: u32,
        pixels: &[u8],
        tag: &str,
        cancelled: impl Fn() -> bool,
    ) -> Result<OcrReading, &'static str> {
        validate_bitmap(width, height, pixels.len())?;
        if cancelled() {
            return Err("ocr_stopped");
        }
        let _apartment = WinRtApartment::enter().map_err(|_| "ocr_unavailable")?;
        let buffer = CryptographicBuffer::CreateFromByteArray(pixels).map_err(|_| "ocr_failed")?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
            &buffer,
            BitmapPixelFormat::Gray8,
            width as i32,
            height as i32,
        )
        .map_err(|_| "ocr_failed")?;
        recognize_bitmap(
            &bitmap,
            tag,
            Instant::now() + Duration::from_secs(12),
            cancelled,
        )
    }

    pub(crate) fn recognize_bitmap(
        bitmap: &SoftwareBitmap,
        tag: &str,
        deadline: Instant,
        cancelled: impl Fn() -> bool,
    ) -> Result<OcrReading, &'static str> {
        if cancelled() {
            return Err("ocr_stopped");
        }
        let width = bitmap
            .PixelWidth()
            .ok()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or("ocr_invalid_image")?;
        let height = bitmap
            .PixelHeight()
            .ok()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or("ocr_invalid_image")?;
        validate_bitmap(width, height, width.saturating_mul(height) as usize)?;
        let locale = language(tag)?;
        if !OcrEngine::IsLanguageSupported(&locale).map_err(|_| "ocr_unavailable")? {
            return Err("ocr_language_unavailable");
        }
        let native_limit = OcrEngine::MaxImageDimension().map_err(|_| "ocr_unavailable")?;
        if width > native_limit || height > native_limit {
            return Err("ocr_invalid_image");
        }
        let engine = OcrEngine::TryCreateFromLanguage(&locale).map_err(|_| "ocr_unavailable")?;
        let recognizer = engine
            .RecognizerLanguage()
            .and_then(|language| language.LanguageTag())
            .map_err(|_| "ocr_unavailable")?
            .to_string_lossy();
        let operation = engine.RecognizeAsync(bitmap).map_err(|_| "ocr_failed")?;
        // WinRT AsyncStatus::Started is 0. On any terminal state GetResults
        // returns the receipt or the native failure, including cancellation.
        while operation.Status().map_err(|_| "ocr_failed")?.0 == 0 {
            let stopped = cancelled();
            if stopped || Instant::now() >= deadline {
                let _ = operation.Cancel();
                return Err(if stopped {
                    "ocr_stopped"
                } else {
                    "ocr_timeout"
                });
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        if cancelled() {
            return Err("ocr_stopped");
        }
        let result = operation.GetResults().map_err(|_| "ocr_failed")?;
        let angle = match result.TextAngle() {
            Ok(value) => value
                .Value()
                .ok()
                .filter(|angle| (-360.0..=360.0).contains(angle)),
            // A null IReference is represented by an empty, successful HRESULT.
            Err(error) if error.code().is_ok() => Some(0.0),
            Err(_) => None,
        };
        let source = result.Lines().map_err(|_| "ocr_failed")?;
        let count = source.Size().map_err(|_| "ocr_failed")?;
        let mut lines = Vec::new();
        let mut remaining = 16 * 1024;
        let mut regions = Vec::new();
        let mut word_budget = 2048;
        let mut truncated = count > 128;
        for index in 0..count.min(128) {
            if cancelled() {
                return Err("ocr_stopped");
            }
            let line = source.GetAt(index).map_err(|_| "ocr_failed")?;
            let text = line.Text().map_err(|_| "ocr_failed")?.to_string_lossy();
            let text: String = text
                .chars()
                .filter(|ch| {
                    !ch.is_control()
                        && !matches!(ch, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
                })
                .collect();
            let text = text.trim();
            if text.len() + 1 > remaining {
                truncated = true;
                break;
            }
            remaining -= text.len() + 1;
            lines.push(text.to_owned());
            regions.push(if text.is_empty() || angle.is_none() {
                None
            } else {
                line_region(&line, width, height, &mut word_budget)
            });
        }
        Ok(OcrReading {
            recognizer,
            lines,
            regions,
            text_angle: angle,
            truncated,
        })
    }
}

#[cfg(windows)]
pub(crate) use native::{languages, recognize, recognize_bitmap};

#[cfg(all(test, windows))]
#[test]
fn validates_grayscale_size_without_overflow() {
    assert_eq!(validate_bitmap(500, 400, 200_000), Ok(()));
    for (width, height, bytes) in [
        (0, 100, 0),
        (500, 400, 199_999),
        (4096, 4096, 0),
        (u32::MAX, u32::MAX, 0),
    ] {
        assert_eq!(
            validate_bitmap(width, height, bytes),
            Err("ocr_invalid_image")
        );
    }
}

#[cfg(all(test, windows))]
#[test]
fn clips_and_combines_only_valid_ocr_regions() {
    use windows::Foundation::Rect;

    let first = TextRegion::from_word(
        Rect {
            X: -1.5,
            Y: 6.2,
            Width: 4.0,
            Height: 3.2,
        },
        20,
        10,
    )
    .unwrap();
    let second = TextRegion::from_word(
        Rect {
            X: 8.0,
            Y: 6.0,
            Width: 9.0,
            Height: 6.0,
        },
        20,
        10,
    )
    .unwrap();
    assert_eq!(
        first.union(second),
        TextRegion {
            x: 0,
            y: 6,
            width: 17,
            height: 4
        }
    );
    for rect in [
        Rect {
            X: f32::NAN,
            Y: 1.0,
            Width: 4.0,
            Height: 2.0,
        },
        Rect {
            X: 0.0,
            Y: 0.0,
            Width: 4.0,
            Height: 0.0,
        },
        Rect {
            X: 25.0,
            Y: 2.0,
            Width: 12.0,
            Height: 2.0,
        },
    ] {
        assert_eq!(TextRegion::from_word(rect, 20, 10), None);
    }
}
