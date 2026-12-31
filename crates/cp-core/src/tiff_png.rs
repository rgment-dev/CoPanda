use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::metadata::Orientation;
use image::{DynamicImage, ImageBuffer, ImageEncoder};
use std::io::Cursor;
use tiff::ColorType;
use tiff::decoder::ifd::Value;
use tiff::decoder::{Decoder, DecodingResult, Limits};
use tiff::tags::{
    CompressionMethod, ExtraSamples, PhotometricInterpretation, PlanarConfiguration, SampleFormat,
    Tag,
};

const LARGEST: u64 = 512 * 1024 * 1024;
const LARGEST_TAG: usize = 16 * 1024 * 1024;

const READ: [CompressionMethod; 5] = [
    CompressionMethod::None,
    CompressionMethod::LZW,
    CompressionMethod::Deflate,
    CompressionMethod::OldDeflate,
    CompressionMethod::PackBits,
];

type Reader<'a> = Decoder<Cursor<&'a [u8]>>;

struct Header {
    width: u32,
    height: u32,
    channels: usize,
    drawn: u64,
    premultiplied: bool,
    orientation: Orientation,
    per_meter: Option<[u32; 2]>,
}

pub fn is_tiff(bytes: &[u8]) -> bool {
    bytes.starts_with(b"II*\0") || bytes.starts_with(b"MM\0*")
}

pub fn turns(bytes: &[u8]) -> bool {
    header_of(bytes).is_some()
}

pub fn drawn_bytes(bytes: &[u8]) -> u64 {
    header_of(bytes).map_or(0, |(_, header)| header.drawn)
}

pub fn png_of(bytes: &[u8]) -> Option<Vec<u8>> {
    let (mut reader, header) = header_of(bytes)?;
    let profile = match reader.find_tag(Tag::IccProfile).ok()? {
        Some(profile) => profile.into_u8_vec().ok()?,
        None => Vec::new(),
    };
    let mut drawn = match reader.read_image().ok()? {
        DecodingResult::U8(samples) => shallow(&header, samples)?,
        DecodingResult::U16(samples) => deep(&header, samples)?,
        _ => return None,
    };
    drawn.apply_orientation(header.orientation);
    let on_its_side = (drawn.width(), drawn.height()) != (header.width, header.height);
    let mut png = Vec::new();
    let mut encoder =
        PngEncoder::new_with_quality(&mut png, CompressionType::Fast, FilterType::Adaptive);
    encoder.set_icc_profile(profile).ok()?;
    drawn.write_with_encoder(encoder).ok()?;
    Some(match header.per_meter {
        Some([across, down]) if on_its_side => sized(png, [down, across]),
        Some(per_meter) => sized(png, per_meter),
        None => png,
    })
}

fn header_of(bytes: &[u8]) -> Option<(Reader<'_>, Header)> {
    if !is_tiff(bytes) {
        return None;
    }
    let mut reader = Decoder::new(Cursor::new(bytes)).ok()?;
    // a PNG holds one picture, so the others would be lost
    if reader.more_images() {
        return None;
    }
    let mut tag = |tag: Tag, absent: u16| match reader.find_tag_unsigned::<u16>(tag) {
        Ok(said) => Some(said.unwrap_or(absent)),
        Err(_) => None,
    };
    let compression = CompressionMethod::from_u16_exhaustive(tag(Tag::Compression, 1)?);
    let chunky = tag(Tag::PlanarConfiguration, 1)? == PlanarConfiguration::Chunky.to_u16();
    let black_is_zero = tag(Tag::PhotometricInterpretation, u16::MAX)?
        == PhotometricInterpretation::BlackIsZero.to_u16();
    let orientation = u8::try_from(tag(Tag::Orientation, 1)?).ok();
    let samples = usize::from(tag(Tag::SamplesPerPixel, 1)?);
    let per_meter = per_meter_of(&mut reader);
    let extra = reader
        .find_tag_unsigned_vec::<u16>(Tag::ExtraSamples)
        .ok()?
        .unwrap_or_default();
    let formats = reader
        .find_tag_unsigned_vec::<u16>(Tag::SampleFormat)
        .ok()?
        .unwrap_or_default();
    let counts = |one: &u16| *one == SampleFormat::Uint.to_u16();
    if !READ.contains(&compression) || !chunky || !formats.iter().all(counts) {
        return None;
    }
    let alpha = match extra.as_slice() {
        [] => None,
        [one] => Some(ExtraSamples::from_u16(*one)?),
        _ => return None,
    };
    if alpha == Some(ExtraSamples::Unspecified) {
        return None;
    }
    let (channels, bits) = match reader.colortype().ok()? {
        ColorType::Gray(bits) => (1, bits),
        ColorType::Multiband {
            bit_depth,
            num_samples: 2,
        } if black_is_zero && alpha.is_some() => (2, bit_depth),
        ColorType::RGB(bits) => (3, bits),
        ColorType::RGBA(bits) if alpha.is_some() => (4, bits),
        _ => return None,
    };
    let (width, height) = reader.dimensions().ok()?;
    let drawn = [u64::from(height), channels as u64, u64::from(bits / 8)]
        .into_iter()
        .try_fold(u64::from(width), u64::checked_mul)?;
    if !matches!(bits, 8 | 16) || samples != channels || drawn == 0 || drawn > LARGEST {
        return None;
    }
    let mut limits = Limits::default();
    limits.decoding_buffer_size = usize::try_from(LARGEST).ok()?;
    limits.intermediate_buffer_size = limits.decoding_buffer_size;
    limits.ifd_value_size = LARGEST_TAG;
    let header = Header {
        width,
        height,
        channels,
        drawn,
        premultiplied: alpha == Some(ExtraSamples::AssociatedAlpha),
        orientation: orientation
            .and_then(Orientation::from_exif)
            .unwrap_or(Orientation::NoTransforms),
        per_meter,
    };
    Some((reader.with_limits(limits), header))
}

fn per_meter_of(reader: &mut Reader<'_>) -> Option<[u32; 2]> {
    let units_in_a_meter = match reader.find_tag_unsigned::<u16>(Tag::ResolutionUnit).ok()? {
        None | Some(2) => 1.0 / 0.0254,
        Some(3) => 100.0,
        Some(_) => return None,
    };
    let mut per_meter = |tag: Tag| {
        let Value::Rational(over, under) = reader.find_tag(tag).ok()?? else {
            return None;
        };
        let dots = (f64::from(over) / f64::from(under) * units_in_a_meter).round();
        (dots >= 1.0 && dots <= f64::from(i32::MAX)).then_some(dots as u32)
    };
    Some([per_meter(Tag::XResolution)?, per_meter(Tag::YResolution)?])
}

const BEFORE_THE_SIZE: usize = 8 + 25;

fn sized(mut png: Vec<u8>, [across, down]: [u32; 2]) -> Vec<u8> {
    let mut said = b"pHYs".to_vec();
    said.extend(across.to_be_bytes());
    said.extend(down.to_be_bytes());
    said.push(1);
    let check = crc_of(&said);
    let chunk = 9_u32
        .to_be_bytes()
        .into_iter()
        .chain(said)
        .chain(check.to_be_bytes());
    png.splice(BEFORE_THE_SIZE..BEFORE_THE_SIZE, chunk);
    png
}

fn crc_of(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(u32::MAX, |crc, byte| {
        (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
            (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
        })
    })
}

fn shallow(header: &Header, mut samples: Vec<u8>) -> Option<DynamicImage> {
    if header.premultiplied {
        straighten(&mut samples, header.channels, u8::MAX);
    }
    let (width, height) = (header.width, header.height);
    Some(match header.channels {
        1 => DynamicImage::ImageLuma8(ImageBuffer::from_raw(width, height, samples)?),
        2 => DynamicImage::ImageLumaA8(ImageBuffer::from_raw(width, height, samples)?),
        3 => DynamicImage::ImageRgb8(ImageBuffer::from_raw(width, height, samples)?),
        _ => DynamicImage::ImageRgba8(ImageBuffer::from_raw(width, height, samples)?),
    })
}

fn deep(header: &Header, mut samples: Vec<u16>) -> Option<DynamicImage> {
    if header.premultiplied {
        straighten(&mut samples, header.channels, u16::MAX);
    }
    let (width, height) = (header.width, header.height);
    Some(match header.channels {
        1 => DynamicImage::ImageLuma16(ImageBuffer::from_raw(width, height, samples)?),
        2 => DynamicImage::ImageLumaA16(ImageBuffer::from_raw(width, height, samples)?),
        3 => DynamicImage::ImageRgb16(ImageBuffer::from_raw(width, height, samples)?),
        _ => DynamicImage::ImageRgba16(ImageBuffer::from_raw(width, height, samples)?),
    })
}

// macOS keeps the color already multiplied by its alpha, and a PNG wants it whole
fn straighten<T>(samples: &mut [T], channels: usize, full: T)
where
    T: Copy + Into<u32> + TryFrom<u32>,
{
    let whole: u32 = full.into();
    for pixel in samples.chunks_exact_mut(channels) {
        let Some((alpha, colors)) = pixel.split_last_mut() else {
            continue;
        };
        let alpha: u32 = (*alpha).into();
        if alpha == 0 || alpha == whole {
            continue;
        }
        for color in colors {
            let straight = ((*color).into() * whole + alpha / 2) / alpha;
            *color = T::try_from(straight.min(whole)).unwrap_or(full);
        }
    }
}

#[cfg(test)]
#[path = "tiff_png_test.rs"]
mod tests;
