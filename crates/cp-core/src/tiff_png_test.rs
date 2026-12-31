use super::*;
use image::ImageDecoder;
use image::codecs::png::PngDecoder;
use tiff::encoder::colortype::{self, ColorType as Written};
use tiff::encoder::{
    Compression, ImageEncoder as Page, Rational, TiffEncoder, TiffKindStandard, TiffValue,
};
use tiff::tags::ResolutionUnit;

type OnePage<'a, C> = Page<'a, Cursor<&'a mut Vec<u8>>, C, TiffKindStandard>;

fn written<C: Written>(
    (width, height): (u32, u32),
    samples: &[C::Inner],
    compression: Compression,
    dressed: impl FnOnce(&mut OnePage<'_, C>),
) -> Vec<u8>
where
    [C::Inner]: TiffValue,
{
    let mut bytes = Vec::new();
    let mut encoder = TiffEncoder::new(Cursor::new(&mut bytes))
        .expect("a file")
        .with_compression(compression);
    let mut page = encoder.new_image::<C>(width, height).expect("a page");
    dressed(&mut page);
    page.write_data(samples).expect("written");
    bytes
}

fn plain<C: Written>(size: (u32, u32), samples: &[C::Inner]) -> Vec<u8>
where
    [C::Inner]: TiffValue,
{
    written::<C>(size, samples, Compression::Uncompressed, |_| {})
}

fn with_alpha<C: Written>(size: (u32, u32), samples: &[C::Inner], alpha: ExtraSamples) -> Vec<u8>
where
    [C::Inner]: TiffValue,
{
    written::<C>(size, samples, Compression::Uncompressed, |page| {
        page.extra_samples(&[alpha]).expect("an alpha");
    })
}

fn seen(tiff: &[u8]) -> DynamicImage {
    assert!(turns(tiff));
    let png = png_of(tiff).expect("a PNG");
    image::load_from_memory_with_format(&png, image::ImageFormat::Png).expect("a readable PNG")
}

fn left_as_it_is(tiff: &[u8]) {
    assert!(is_tiff(tiff));
    assert!(!turns(tiff));
    assert_eq!(png_of(tiff), None);
    assert_eq!(drawn_bytes(tiff), 0);
}

#[test]
fn every_way_of_packing_the_same_pixels_gives_them_back() {
    let samples = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120];
    for (named, compression) in [
        ("none", Compression::Uncompressed),
        ("lzw", Compression::Lzw),
        ("deflate", Compression::Deflate(Default::default())),
        ("packbits", Compression::Packbits),
    ] {
        let tiff = written::<colortype::RGB8>((2, 2), &samples, compression, |_| {});
        assert_eq!(drawn_bytes(&tiff), 12);
        let DynamicImage::ImageRgb8(image) = seen(&tiff) else {
            panic!("three channels of 8 bits, {named}");
        };
        assert_eq!(image.into_raw(), samples, "{named}");
    }
}

#[test]
fn sixteen_bits_a_channel_stay_sixteen() {
    let samples = [1, 257, 65_535, 4_660, 22_136, 39_612];
    let tiff = plain::<colortype::RGB16>((2, 1), &samples);
    let DynamicImage::ImageRgb16(image) = seen(&tiff) else {
        panic!("three channels of 16 bits");
    };
    assert_eq!(image.into_raw(), samples);

    let DynamicImage::ImageLuma16(image) = seen(&plain::<colortype::Gray16>((2, 1), &[3, 60_001]))
    else {
        panic!("one channel of 16 bits");
    };
    assert_eq!(image.into_raw(), [3, 60_001]);
}

#[test]
fn transparency_is_kept_as_it_was_written() {
    let samples = [200, 100, 50, 128, 9, 8, 7, 0, 1, 2, 3, 255];
    let tiff = with_alpha::<colortype::RGB8>((3, 1), &samples, ExtraSamples::UnassociatedAlpha);
    let DynamicImage::ImageRgba8(image) = seen(&tiff) else {
        panic!("four channels");
    };
    assert_eq!(image.into_raw(), samples);
}

#[test]
fn a_color_multiplied_by_its_alpha_comes_out_whole() {
    let tiff = with_alpha::<colortype::RGB8>(
        (3, 1),
        &[100, 50, 25, 128, 0, 0, 0, 0, 1, 2, 3, 255],
        ExtraSamples::AssociatedAlpha,
    );
    let DynamicImage::ImageRgba8(image) = seen(&tiff) else {
        panic!("four channels");
    };
    assert_eq!(
        image.into_raw(),
        [199, 100, 50, 128, 0, 0, 0, 0, 1, 2, 3, 255]
    );

    let tiff = with_alpha::<colortype::RGB16>(
        (1, 1),
        &[16_384, 8_192, 40_000, 32_768],
        ExtraSamples::AssociatedAlpha,
    );
    let DynamicImage::ImageRgba16(image) = seen(&tiff) else {
        panic!("four channels of 16 bits");
    };
    assert_eq!(image.into_raw(), [32_768, 16_384, 65_535, 32_768]);
}

#[test]
fn a_gray_picture_keeps_its_transparency_too() {
    let tiff =
        with_alpha::<colortype::Gray8>((2, 1), &[60, 120, 7, 255], ExtraSamples::AssociatedAlpha);
    let DynamicImage::ImageLumaA8(image) = seen(&tiff) else {
        panic!("a gray and an alpha");
    };
    assert_eq!(image.into_raw(), [128, 120, 7, 255]);
}

#[test]
fn the_color_profile_goes_along() {
    let profile: Vec<u8> = (0..3_000_u32).map(|at| (at % 251) as u8).collect();
    let tiff = written::<colortype::RGB8>((1, 1), &[1, 2, 3], Compression::Lzw, |page| {
        page.encoder()
            .write_tag(Tag::IccProfile, profile.as_slice())
            .expect("a profile");
    });
    let png = png_of(&tiff).expect("a PNG");
    let kept = PngDecoder::new(Cursor::new(png.as_slice()))
        .and_then(|mut png| png.icc_profile())
        .expect("a readable PNG");
    assert_eq!(kept, Some(profile));

    let png = png_of(&plain::<colortype::RGB8>((1, 1), &[1, 2, 3])).expect("a PNG");
    let none = PngDecoder::new(Cursor::new(png.as_slice()))
        .and_then(|mut png| png.icc_profile())
        .expect("a readable PNG");
    assert_eq!(none, None);
}

#[test]
fn a_picture_stored_on_its_side_is_drawn_upright() {
    let tiff = written::<colortype::Gray8>((2, 1), &[10, 20], Compression::Uncompressed, |page| {
        page.encoder()
            .write_tag(Tag::Orientation, 6_u16)
            .expect("a side");
    });
    let DynamicImage::ImageLuma8(image) = seen(&tiff) else {
        panic!("one channel");
    };
    assert_eq!(image.dimensions(), (1, 2));
    assert_eq!(image.into_raw(), [10, 20]);
}

#[test]
fn what_a_png_cannot_hold_is_left_as_it_is() {
    left_as_it_is(&plain::<colortype::CMYK8>((1, 1), &[1, 2, 3, 4]));
    left_as_it_is(&plain::<colortype::RGB32Float>((1, 1), &[0.1, 0.2, 0.3]));
    left_as_it_is(&plain::<colortype::Gray32>((1, 1), &[7]));
    left_as_it_is(&plain::<colortype::GrayI8>((1, 1), &[-7]));
    left_as_it_is(&with_alpha::<colortype::RGB8>(
        (1, 1),
        &[1, 2, 3, 4],
        ExtraSamples::Unspecified,
    ));
}

#[test]
fn a_fourth_sample_nobody_named_is_not_taken_for_transparency() {
    left_as_it_is(&plain::<colortype::RGBA8>((1, 1), &[200, 100, 50, 0]));
}

#[test]
fn a_file_with_more_samples_than_its_colors_is_left_as_it_is() {
    left_as_it_is(&with_alpha::<colortype::RGBA8>(
        (2, 1),
        &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
        ExtraSamples::UnassociatedAlpha,
    ));
}

fn at_resolution(unit: ResolutionUnit, across: u32, down: u32, side: u16) -> Vec<u8> {
    written::<colortype::Gray8>((2, 1), &[10, 20], Compression::Uncompressed, |page| {
        page.resolution_unit(unit);
        page.x_resolution(Rational { n: across, d: 1 });
        page.y_resolution(Rational { n: down, d: 1 });
        page.encoder()
            .write_tag(Tag::Orientation, side)
            .expect("a side");
    })
}

fn size_said_by(png: &[u8]) -> Option<[u32; 2]> {
    let at = png.windows(4).position(|four| four == b"pHYs")? + 4;
    let four = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().expect("four bytes"));
    assert_eq!(png[at + 8], 1, "in meters");
    Some([four(at), four(at + 4)])
}

#[test]
fn the_size_on_paper_goes_along() {
    for (unit, across, down, side, expected) in [
        (ResolutionUnit::Inch, 144, 144, 1, Some([5_669, 5_669])),
        (ResolutionUnit::Inch, 72, 144, 1, Some([2_835, 5_669])),
        (ResolutionUnit::Inch, 72, 144, 6, Some([5_669, 2_835])),
        (ResolutionUnit::Centimeter, 50, 50, 1, Some([5_000, 5_000])),
        (ResolutionUnit::None, 144, 144, 1, None),
        (ResolutionUnit::Inch, 0, 0, 1, None),
    ] {
        let tiff = at_resolution(unit, across, down, side);
        let png = png_of(&tiff).expect("a PNG");
        assert_eq!(size_said_by(&png), expected, "{across}x{down}");
        assert_eq!(seen(&tiff).as_bytes(), [10, 20]);
    }
}

#[test]
fn the_check_of_a_chunk_is_the_one_a_png_asks_for() {
    assert_eq!(crc_of(b"IEND"), 0xAE42_6082);
}

#[test]
fn a_file_of_several_pictures_loses_none() {
    let mut bytes = Vec::new();
    let mut encoder = TiffEncoder::new(Cursor::new(&mut bytes)).expect("a file");
    for shade in [1, 2] {
        encoder
            .write_image::<colortype::Gray8>(1, 1, &[shade])
            .expect("a page");
    }
    left_as_it_is(&bytes);
}

fn with_tag(mut tiff: Vec<u8>, tag: Tag, value: u16) -> Vec<u8> {
    let entry = tag.to_u16().to_le_bytes();
    let at = tiff
        .windows(4)
        .position(|four| four[..2] == entry && four[2..] == [3, 0])
        .expect("the tag");
    tiff[at + 8..at + 10].copy_from_slice(&value.to_le_bytes());
    tiff
}

#[test]
fn a_compression_nobody_reads_is_told_from_the_header() {
    let tiff = plain::<colortype::RGB8>((1, 1), &[1, 2, 3]);
    for method in [
        CompressionMethod::JPEG,
        CompressionMethod::ModernJPEG,
        CompressionMethod::Fax3,
        CompressionMethod::ZSTD,
        CompressionMethod::Unknown(9_999),
    ] {
        left_as_it_is(&with_tag(tiff.clone(), Tag::Compression, method.to_u16()));
    }
}

#[test]
fn a_size_no_memory_could_hold_is_told_from_the_header() {
    let tiff = plain::<colortype::RGB8>((1, 1), &[1, 2, 3]);
    let wide = tiff
        .windows(4)
        .position(|four| four == [0, 1, 4, 0])
        .expect("the width");
    let mut vast = tiff.clone();
    vast[wide + 8..wide + 12].copy_from_slice(&u32::MAX.to_le_bytes());
    left_as_it_is(&vast);
}

#[test]
fn a_file_cut_short_never_gives_half_a_picture() {
    let tiff = plain::<colortype::RGB8>((8, 8), &[90; 192]);
    for length in 0..tiff.len() {
        let _ = turns(&tiff[..length]);
        if let Some(png) = png_of(&tiff[..length]) {
            assert_eq!(Some(png), png_of(&tiff), "cut at {length}");
        }
    }
}

#[test]
fn only_a_tiff_is_looked_at() {
    for bytes in [&b""[..], b"\x89PNG\r\n\x1a\n rest", b"II*", b"words"] {
        assert!(!is_tiff(bytes));
        assert!(!turns(bytes));
        assert_eq!(png_of(bytes), None);
    }
}
