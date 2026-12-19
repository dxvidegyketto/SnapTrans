use windows::{
    Graphics::Imaging::BitmapDecoder,
    Media::Ocr::OcrEngine,
    Storage::Streams::{DataWriter, InMemoryRandomAccessStream},
};

pub fn extract_text(png_bytes: &[u8]) -> Result<String, String> {
    let stream = InMemoryRandomAccessStream::new()
        .map_err(|e| format!("Stream hiba: {e}"))?;

    let writer = DataWriter::CreateDataWriter(&stream)
        .map_err(|e| format!("DataWriter hiba: {e}"))?;
    writer
        .WriteBytes(png_bytes)
        .map_err(|e| format!("Írási hiba: {e}"))?;
    writer
        .StoreAsync()
        .map_err(|e| format!("StoreAsync hiba: {e}"))?
        .get()
        .map_err(|e| format!("StoreAsync get hiba: {e}"))?;
    writer
        .FlushAsync()
        .map_err(|e| format!("FlushAsync hiba: {e}"))?
        .get()
        .map_err(|e| format!("FlushAsync get hiba: {e}"))?;
    writer
        .DetachStream()
        .map_err(|e| format!("DetachStream hiba: {e}"))?;

    stream.Seek(0).map_err(|e| format!("Seek hiba: {e}"))?;

    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|e| format!("BitmapDecoder hiba: {e}"))?
        .get()
        .map_err(|e| format!("BitmapDecoder get hiba: {e}"))?;

    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|e| format!("SoftwareBitmap hiba: {e}"))?
        .get()
        .map_err(|e| format!("SoftwareBitmap get hiba: {e}"))?;

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|e| format!("OCR motor hiba (ellenőrizd a Windows nyelvi csomagokat): {e}"))?;

    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|e| format!("OCR felismerés hiba: {e}"))?
        .get()
        .map_err(|e| format!("OCR eredmény hiba: {e}"))?;

  let text = result
        .Text()
        .map_err(|e| format!("OCR szöveg hiba: {e}"))?
        .to_string();

    Ok(text.split_whitespace().collect::<Vec<_>>().join(" "))
}
