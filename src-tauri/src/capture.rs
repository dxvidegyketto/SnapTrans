use image::ImageFormat;
use std::io::Cursor;
use xcap::Monitor;

pub fn capture_region(x: i32, y: i32, width: u32, height: u32) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("A kijelölt terület mérete 0.".into());
    }

    let monitors = Monitor::all().map_err(|e| format!("Monitor hiba: {e}"))?;
    let monitor = monitors
        .into_iter()
        .find(|m| {
            let mx = m.x();
            let my = m.y();
            let mw = m.width() as i32;
            let mh = m.height() as i32;
            x >= mx && x < mx + mw && y >= my && y < my + mh
        })
        .ok_or_else(|| "Nem található monitor a megadott koordinátákon.".to_string())?;

    let full_img = monitor
        .capture_image()
        .map_err(|e| format!("Képernyőkép hiba: {e}"))?;

    let rel_x = (x - monitor.x()).max(0) as u32;
    let rel_y = (y - monitor.y()).max(0) as u32;
    let max_w = full_img.width().saturating_sub(rel_x);
    let max_h = full_img.height().saturating_sub(rel_y);
    let crop_w = width.min(max_w);
    let crop_h = height.min(max_h);

    if crop_w == 0 || crop_h == 0 {
        return Err("A kijelölés a képernyőn kívülre esik.".into());
    }

    let cropped = image::imageops::crop_imm(&full_img, rel_x, rel_y, crop_w, crop_h).to_image();

    let mut png_bytes = Vec::new();
    cropped
        .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .map_err(|e| format!("PNG kódolási hiba: {e}"))?;

    Ok(png_bytes)
}