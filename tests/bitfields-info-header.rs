use embedded_graphics::{image::GetPixel, pixelcolor::Rgb888, prelude::*};
use tinybmp::{Bmp, ChannelMasks, RawBmp};

/// Creates a 2x2 px RGB565 image with a `BITMAPINFOHEADER` that is followed by 3 color masks.
fn rgb565_info_header(image_size_field: u32) -> Vec<u8> {
    let mut data = Vec::new();

    // File header
    data.extend_from_slice(b"BM");
    data.extend_from_slice(&74u32.to_le_bytes()); // file size
    data.extend_from_slice(&0u32.to_le_bytes()); // reserved
    data.extend_from_slice(&66u32.to_le_bytes()); // image data start

    // BITMAPINFOHEADER
    data.extend_from_slice(&40u32.to_le_bytes()); // header size
    data.extend_from_slice(&2i32.to_le_bytes()); // width
    data.extend_from_slice(&2i32.to_le_bytes()); // height
    data.extend_from_slice(&1u16.to_le_bytes()); // planes
    data.extend_from_slice(&16u16.to_le_bytes()); // bits per pixel
    data.extend_from_slice(&3u32.to_le_bytes()); // BI_BITFIELDS
    data.extend_from_slice(&image_size_field.to_le_bytes());
    data.extend_from_slice(&[0; 16]); // resolution and color counts

    // Color masks
    data.extend_from_slice(&0xF800u32.to_le_bytes());
    data.extend_from_slice(&0x07E0u32.to_le_bytes());
    data.extend_from_slice(&0x001Fu32.to_le_bytes());

    // Image data, bottom row first
    for color in [0x001Fu16, 0xFFFF, 0xF800, 0x07E0] {
        data.extend_from_slice(&color.to_le_bytes());
    }

    data
}

fn assert_image(data: &[u8]) {
    let raw = RawBmp::from_slice(data).unwrap();
    assert_eq!(raw.header().channel_masks, Some(ChannelMasks::RGB565));
    assert!(raw.color_table().is_none());
    assert_eq!(raw.image_data().len(), 8);

    let bmp = Bmp::<Rgb888>::from_slice(data).unwrap();
    let colors: Vec<_> = [(0, 0), (1, 0), (0, 1), (1, 1)]
        .into_iter()
        .map(|p| bmp.pixel(p.into()).unwrap())
        .collect();
    assert_eq!(
        colors,
        [Rgb888::RED, Rgb888::GREEN, Rgb888::BLUE, Rgb888::WHITE]
    );
}

#[test]
fn correct_image_size_field() {
    assert_image(&rgb565_info_header(8));
}

/// Some encoders write the file size into the image size field.
///
/// See <https://github.com/embedded-graphics/tinybmp/issues/54>.
#[test]
fn image_size_field_contains_file_size() {
    assert_image(&rgb565_info_header(74));
}

#[test]
fn image_size_field_is_zero() {
    assert_image(&rgb565_info_header(0));
}
