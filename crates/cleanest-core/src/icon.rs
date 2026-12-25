//! Loading application icons as PNG data any user interface can show.

use crate::IconRef;
use crate::platform::wide;
use std::path::Path;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits,
};
use windows::Win32::UI::Shell::SHDefExtractIconW;
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

const LARGEST_IMAGE: u64 = 4 * 1024 * 1024;

/// Returns encoded image data for an icon, at `size` pixels when it is an icon resource.
pub fn load(icon: &IconRef, size: u32) -> Option<Vec<u8>> {
    match icon {
        IconRef::Image(path) => {
            let length = path.metadata().ok()?.len();
            (length <= LARGEST_IMAGE)
                .then(|| std::fs::read(path).ok())
                .flatten()
        }
        IconRef::Resource(path, index) => {
            extract(path, *index, size).or_else(|| extract(path, 0, size))
        }
    }
}

fn extract(path: &Path, index: i32, size: u32) -> Option<Vec<u8>> {
    let name = wide(path);
    let mut icon = HICON::default();
    let result = unsafe {
        SHDefExtractIconW(
            PCWSTR(name.as_ptr()),
            index,
            0,
            Some(&mut icon),
            None,
            size,
        )
    };
    if result.0 != 0 || icon.is_invalid() {
        return None;
    }
    let pixels = read_pixels(icon);
    unsafe { _ = DestroyIcon(icon) };
    let (width, height, pixels) = pixels?;
    encode(width, height, &pixels)
}

fn read_pixels(icon: HICON) -> Option<(u32, u32, Vec<u8>)> {
    let mut info = ICONINFO::default();
    unsafe { GetIconInfo(icon, &mut info) }.ok()?;
    let result = (|| {
        if info.hbmColor.is_invalid() {
            return None;
        }
        let context = unsafe { CreateCompatibleDC(None) };
        let mut header = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                ..Default::default()
            },
            ..Default::default()
        };
        // The first call only fills in the dimensions.
        let read = |bitmap, header: &mut BITMAPINFO, pixels: Option<&mut Vec<u8>>| unsafe {
            GetDIBits(
                context,
                bitmap,
                0,
                header.bmiHeader.biHeight.unsigned_abs(),
                pixels.map(|pixels| pixels.as_mut_ptr().cast()),
                header,
                DIB_RGB_COLORS,
            ) != 0
        };
        let mut result = None;
        if read(info.hbmColor, &mut header, None) {
            let width = header.bmiHeader.biWidth.unsigned_abs();
            let height = header.bmiHeader.biHeight.unsigned_abs();
            if (1..=512).contains(&width) && (1..=512).contains(&height) {
                header.bmiHeader.biWidth = width as i32;
                // Negative means the rows run from top to bottom.
                header.bmiHeader.biHeight = -(height as i32);
                header.bmiHeader.biPlanes = 1;
                header.bmiHeader.biBitCount = 32;
                header.bmiHeader.biCompression = BI_RGB.0;
                header.bmiHeader.biClrUsed = 0;
                let mut color = vec![0_u8; (width * height * 4) as usize];
                let mut mask = color.clone();
                if read(info.hbmColor, &mut header, Some(&mut color)) {
                    // Old icons have no alpha channel and rely on a separate mask.
                    let opaque = color.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 0);
                    let masked = opaque && read(info.hbmMask, &mut header, Some(&mut mask));
                    for (pixel, mask) in color.as_chunks_mut::<4>().0.iter_mut().zip(mask.as_chunks::<4>().0) {
                        pixel.swap(0, 2);
                        if opaque {
                            pixel[3] = if masked && mask[0] != 0 { 0 } else { 255 };
                        }
                    }
                    result = Some((width, height, color));
                }
            }
        }
        unsafe { _ = DeleteDC(context) };
        result
    })();
    unsafe {
        _ = DeleteObject(info.hbmColor.into());
        _ = DeleteObject(info.hbmMask.into());
    }
    result
}

fn encode(width: u32, height: u32, pixels: &[u8]) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    let mut encoder = png::Encoder::new(&mut data, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().ok()?;
    writer.write_image_data(pixels).ok()?;
    writer.finish().ok()?;
    Some(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_a_system_icon() {
        let path = crate::platform::env::windows_dir().join("explorer.exe");
        let data = load(&IconRef::Resource(path, 0), 48).unwrap();
        assert_eq!(&data[1..4], b"PNG");
        assert!(load(&IconRef::Resource("missing.exe".into(), 0), 48).is_none());
    }
}
