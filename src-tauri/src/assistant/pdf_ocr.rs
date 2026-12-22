use super::image_ocr::{PdfReading, recognize_bitmap};
use crate::desktop_com::WinRtApartment;
use std::time::{Duration, Instant};
use windows::{
    Data::Pdf::{PdfDocument, PdfPageRenderOptions},
    Graphics::Imaging::{BitmapAlphaMode, BitmapDecoder, BitmapPixelFormat},
    Security::Cryptography::CryptographicBuffer,
    Storage::Streams::InMemoryRandomAccessStream,
};

const MAX_PDF_BYTES: usize = 8 * 1024 * 1024;
const MAX_PAGE_NUMBER: u32 = 10_000;
const MAX_RENDER_EDGE: f32 = 1400.0;

pub(crate) fn validate(bytes: &[u8], page: u32) -> Result<(), &'static str> {
    if bytes.len() > MAX_PDF_BYTES || !bytes.starts_with(b"%PDF-") {
        return Err("pdf_invalid_document");
    }
    if !(1..=MAX_PAGE_NUMBER).contains(&page) {
        return Err("pdf_invalid_page");
    }
    Ok(())
}

fn render_dimensions(width: f32, height: f32) -> Result<(u32, u32), &'static str> {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return Err("pdf_invalid_page");
    }
    let longest = width.max(height);
    let scaled = |dimension: f32| (dimension / longest * MAX_RENDER_EDGE).round().max(1.0) as u32;
    Ok((scaled(width), scaled(height)))
}

fn wait(
    pending: impl Fn() -> windows::core::Result<bool>,
    cancel: impl FnOnce(),
    deadline: Instant,
    cancelled: &impl Fn() -> bool,
) -> Result<(), &'static str> {
    loop {
        if cancelled() {
            cancel();
            return Err("ocr_stopped");
        }
        if Instant::now() >= deadline {
            cancel();
            return Err("pdf_timeout");
        }
        if !pending().map_err(|_| "pdf_read_failed")? {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

pub(crate) fn recognize_page(
    bytes: &[u8],
    page_number: u32,
    language: &str,
    cancelled: impl Fn() -> bool,
) -> Result<PdfReading, &'static str> {
    validate(bytes, page_number)?;
    if cancelled() {
        return Err("ocr_stopped");
    }
    let _apartment = WinRtApartment::enter().map_err(|_| "ocr_unavailable")?;
    let deadline = Instant::now() + Duration::from_secs(15);
    macro_rules! finish {
        ($operation:expr) => {{
            let operation = $operation.map_err(|_| "pdf_read_failed")?;
            wait(
                || operation.Status().map(|status| status.0 == 0),
                || {
                    let _ = operation.Cancel();
                },
                deadline,
                &cancelled,
            )?;
            operation.GetResults().map_err(|_| "pdf_read_failed")?
        }};
    }
    let source = InMemoryRandomAccessStream::new().map_err(|_| "pdf_read_failed")?;
    let content = CryptographicBuffer::CreateFromByteArray(bytes).map_err(|_| "pdf_read_failed")?;
    if finish!(source.WriteAsync(&content)) as usize != bytes.len() {
        return Err("pdf_read_failed");
    }
    source.Seek(0).map_err(|_| "pdf_read_failed")?;
    let document = finish!(PdfDocument::LoadFromStreamAsync(&source));
    let page_count = document.PageCount().map_err(|_| "pdf_read_failed")?;
    if page_number > page_count {
        return Err("pdf_invalid_page");
    }
    let page = document
        .GetPage(page_number - 1)
        .map_err(|_| "pdf_invalid_page")?;
    let size = page.Size().map_err(|_| "pdf_invalid_page")?;
    let (width, height) = render_dimensions(size.Width, size.Height)?;
    let options = PdfPageRenderOptions::new().map_err(|_| "pdf_read_failed")?;
    options
        .SetDestinationWidth(width)
        .map_err(|_| "pdf_read_failed")?;
    options
        .SetDestinationHeight(height)
        .map_err(|_| "pdf_read_failed")?;
    let rendered = InMemoryRandomAccessStream::new().map_err(|_| "pdf_read_failed")?;
    finish!(page.RenderWithOptionsToStreamAsync(&rendered, &options));
    let _ = page.Close();
    rendered.Seek(0).map_err(|_| "pdf_read_failed")?;
    let decoder = finish!(BitmapDecoder::CreateAsync(&rendered));
    let decoded_width = decoder.PixelWidth().map_err(|_| "pdf_read_failed")?;
    let decoded_height = decoder.PixelHeight().map_err(|_| "pdf_read_failed")?;
    if decoded_width == 0
        || decoded_height == 0
        || decoded_width > MAX_RENDER_EDGE as u32
        || decoded_height > MAX_RENDER_EDGE as u32
    {
        return Err("pdf_read_failed");
    }
    let bitmap = finish!(
        decoder.GetSoftwareBitmapConvertedAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Ignore)
    );
    let text =
        recognize_bitmap(&bitmap, language, deadline, cancelled).map_err(|error| match error {
            "ocr_timeout" => "pdf_timeout",
            "ocr_failed" | "ocr_invalid_image" => "pdf_read_failed",
            other => other,
        })?;
    Ok(PdfReading {
        page: page_number,
        page_count,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admits_one_bounded_page_and_scales_its_geometry() {
        assert!(validate(b"%PDF-1.4", 1).is_ok());
        assert_eq!(validate(b"%PDF-1.4", 0), Err("pdf_invalid_page"));
        assert_eq!(
            validate(b"%PDF-1.4", MAX_PAGE_NUMBER + 1),
            Err("pdf_invalid_page")
        );
        assert_eq!(validate(b"not a pdf", 1), Err("pdf_invalid_document"));
        assert_eq!(render_dimensions(800.0, 1600.0), Ok((700, 1400)));
        assert!(render_dimensions(f32::INFINITY, 100.0).is_err());
        assert!(render_dimensions(0.0, 100.0).is_err());
    }
}
