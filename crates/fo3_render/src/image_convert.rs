//! CPU image conversion and image-file reading: pixel-format conversion,
//! palette expansion, mipmap generation, bump-map conversion, and the
//! DDS / TGA / BMP file readers.
//!
//! This module is a port of the Gamebryo NiMain image-converter and
//! image-reader translation units. All conversion arithmetic (channel
//! extraction, scaling shifts, palette table construction, mipmap
//! averaging, bump deltas) follows the original element order exactly,
//! including its quirks (documented at each site).

// ---------------------------------------------------------------------------
// Pixel format description
// ---------------------------------------------------------------------------

/// Pixel format family, in the original enumeration order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum PixelFormatKind {
    Rgb = 0,
    Rgba = 1,
    Palette = 2,
    PaletteAlpha = 3,
    Dxt1 = 4,
    Dxt3 = 5,
    Dxt5 = 6,
    Rgb24NonInterleaved = 7,
    Bump = 8,
    BumpLuma = 9,
    RendererSpecific = 10,
    OneChannel = 11,
    TwoChannel = 12,
    ThreeChannel = 13,
    FourChannel = 14,
    DepthStencil = 15,
    Unknown = 16,
}

/// Component kinds, in the original enumeration order.
pub mod component_kind {
    pub const RED: i32 = 0;
    pub const GREEN: i32 = 1;
    pub const BLUE: i32 = 2;
    pub const ALPHA: i32 = 3;
    pub const COMPRESSED: i32 = 4;
    pub const OFFSET_U: i32 = 5;
    pub const OFFSET_V: i32 = 6;
    pub const OFFSET_W: i32 = 7;
    pub const OFFSET_Q: i32 = 8;
    pub const LUMA: i32 = 9;
    pub const HEIGHT: i32 = 10;
    pub const PADDING: i32 = 14;
    pub const INDEX: i32 = 16;
    pub const EMPTY: i32 = 19;
}

/// Component representations, in the original enumeration order.
pub mod representation {
    pub const FIXED: i32 = 0;
    pub const HALF: i32 = 1;
    pub const FLOAT: i32 = 2;
    pub const INDEX: i32 = 3;
    pub const COMPRESSED: i32 = 4;
    pub const UNKNOWN: i32 = 5;
}

/// One channel description inside a pixel format.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ComponentSpec {
    pub kind: i32,
    pub representation: i32,
    pub bits: u8,
    pub signed: bool,
}

impl ComponentSpec {
    pub const EMPTY: ComponentSpec = ComponentSpec {
        kind: component_kind::EMPTY,
        representation: representation::UNKNOWN,
        bits: 0,
        signed: true,
    };

    pub const fn new(kind: i32, representation: i32, bits: u8) -> ComponentSpec {
        ComponentSpec {
            kind,
            representation,
            bits,
            signed: true,
        }
    }
}

/// A pixel format: bit depth, family, and up to four channel descriptions.
/// Mirrors the original 0x44-byte format record; equality compares every
/// field, as the original equality operator does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PixelFormat {
    pub object_flags: u8,
    pub bits_per_pixel: u8,
    pub kind: PixelFormatKind,
    pub tiling: i32,
    pub renderer_hint: u32,
    pub extra_data: u32,
    pub components: [ComponentSpec; 4],
}

impl PixelFormat {
    pub const fn new(kind: PixelFormatKind, bits_per_pixel: u8, components: [ComponentSpec; 4]) -> PixelFormat {
        PixelFormat {
            object_flags: 1,
            bits_per_pixel,
            kind,
            tiling: 0,
            renderer_hint: 0xffff_ffff,
            extra_data: 0,
            components,
        }
    }

    /// The default-constructed format: 8-bit palettized, one index
    /// component of 8 bits, the remaining components empty.
    pub fn default_palettized() -> PixelFormat {
        let mut components = [ComponentSpec::EMPTY; 4];
        components[0] = ComponentSpec::new(component_kind::INDEX, representation::INDEX, 8);
        PixelFormat::new(PixelFormatKind::Palette, 8, components)
    }

    pub fn format(&self) -> PixelFormatKind {
        self.kind
    }

    pub fn bits_per_pixel(&self) -> u32 {
        self.bits_per_pixel as u32
    }

    pub fn little_endian(&self) -> bool {
        (self.object_flags & 1) != 0
    }

    pub fn is_compressed(&self) -> bool {
        (self.kind as i32) >= (PixelFormatKind::Dxt1 as i32)
            && (self.kind as i32) <= (PixelFormatKind::Dxt5 as i32)
    }

    /// True when the format family is one of the two palettized families.
    /// (The original reads the family word and compares against 2 and 3.)
    pub fn is_palettized(&self) -> bool {
        self.kind == PixelFormatKind::Palette || self.kind == PixelFormatKind::PaletteAlpha
    }

    /// Bit count of the component with the given kind, or 0 when absent.
    /// (The original scans the four component records for the kind and
    /// returns the byte stored eight bytes into the matching record.)
    pub fn component_bits(&self, kind: i32) -> u8 {
        for i in 0..4 {
            if self.components[i].kind == kind {
                return self.components[i].bits;
            }
        }
        0
    }

    /// Packed bit position of the component with the given kind: the sum
    /// of the bit counts of every component stored after it (the first
    /// stored component occupies the most significant bits).
    pub fn component_shift(&self, kind: i32) -> u32 {
        let mut shift = 0u32;
        for i in 0..4 {
            if self.components[i].kind == kind {
                for j in (i + 1)..4 {
                    shift += self.components[j].bits as u32;
                }
                return shift;
            }
        }
        0
    }

    /// Packed channel mask of the component with the given kind.
    pub fn component_mask(&self, kind: i32) -> u32 {
        let bits = self.component_bits(kind);
        if bits == 0 {
            return 0;
        }
        if bits >= 32 {
            return 0xffff_ffffu32 << self.component_shift(kind);
        }
        (((1u32 << bits) - 1) << self.component_shift(kind)) as u32
    }

    /// Whether the format family word lies in the range 4..=6 (the
    /// three compressed families). Used by the converter predicates
    /// wherever the original tests its "field 4 in range" helper.
    pub fn is_field4_in_range(&self) -> bool {
        let family = self.kind as i32;
        family >= 4 && family <= 6
    }
}

const fn fixed(kind: i32, bits: u8) -> ComponentSpec {
    ComponentSpec::new(kind, representation::FIXED, bits)
}

const fn spec(kind: i32, representation: i32, bits: u8, signed: bool) -> ComponentSpec {
    ComponentSpec { kind, representation, bits, signed }
}

const fn comp4(a: ComponentSpec, b: ComponentSpec, c: ComponentSpec, d: ComponentSpec) -> [ComponentSpec; 4] {
    [a, b, c, d]
}

const E: ComponentSpec = ComponentSpec::EMPTY;

/// 4-bit palettized format (16 palette entries, no alpha).
pub const FORMAT_PALETTE_4: PixelFormat = PixelFormat::new(
    PixelFormatKind::Palette,
    4,
    comp4(
        ComponentSpec::new(component_kind::INDEX, representation::INDEX, 4),
        E,
        E,
        E,
    ),
);
/// 4-bit palettized format with alpha (16 palette entries).
pub const FORMAT_PALETTE_ALPHA_4: PixelFormat = PixelFormat::new(
    PixelFormatKind::PaletteAlpha,
    4,
    comp4(
        ComponentSpec::new(component_kind::INDEX, representation::INDEX, 4),
        E,
        E,
        E,
    ),
);
/// 8-bit palettized format (256 palette entries, no alpha).
pub const FORMAT_PALETTE_8: PixelFormat = PixelFormat::new(
    PixelFormatKind::Palette,
    8,
    comp4(
        ComponentSpec::new(component_kind::INDEX, representation::INDEX, 8),
        E,
        E,
        E,
    ),
);
/// 8-bit palettized format with alpha (256 palette entries).
pub const FORMAT_PALETTE_ALPHA_8: PixelFormat = PixelFormat::new(
    PixelFormatKind::PaletteAlpha,
    8,
    comp4(
        ComponentSpec::new(component_kind::INDEX, representation::INDEX, 8),
        E,
        E,
        E,
    ),
);
/// 32-bit RGBA format, red in the most significant byte.
pub const FORMAT_RGBA_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    32,
    comp4(
        fixed(component_kind::RED, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::BLUE, 8),
        fixed(component_kind::ALPHA, 8),
    ),
);
/// The converter's built-in source RGBA format (the startup default).
/// Its field values are those of the 32-bit RGBA format above.
pub const FORMAT_SOURCE_RGBA: PixelFormat = FORMAT_RGBA_32;
/// 24-bit RGB format, red in the most significant byte.
pub const FORMAT_RGB_888: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgb,
    24,
    comp4(
        fixed(component_kind::RED, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::BLUE, 8),
        E,
    ),
);
/// 16-bit RGB 5-6-5 format.
pub const FORMAT_RGB_565: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgb,
    16,
    comp4(
        fixed(component_kind::RED, 5),
        fixed(component_kind::GREEN, 6),
        fixed(component_kind::BLUE, 5),
        E,
    ),
);
/// 16-bit RGBA 5-5-5-1 format.
pub const FORMAT_RGBA_5551: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    16,
    comp4(
        fixed(component_kind::RED, 5),
        fixed(component_kind::GREEN, 5),
        fixed(component_kind::BLUE, 5),
        fixed(component_kind::ALPHA, 1),
    ),
);
/// 16-bit RGBA 4-4-4-4 format.
pub const FORMAT_RGBA_4444: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    16,
    comp4(
        fixed(component_kind::RED, 4),
        fixed(component_kind::GREEN, 4),
        fixed(component_kind::BLUE, 4),
        fixed(component_kind::ALPHA, 4),
    ),
);
/// 32-bit RGB format (one unused byte per pixel).
pub const FORMAT_RGB_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgb,
    32,
    comp4(
        fixed(component_kind::RED, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::BLUE, 8),
        E,
    ),
);
/// 32-bit BGRA format: the components are stored blue-first, which is
/// what distinguishes it from FORMAT_RGBA_32 under format equality.
pub const FORMAT_BGRA_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    32,
    comp4(
        fixed(component_kind::BLUE, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::RED, 8),
        fixed(component_kind::ALPHA, 8),
    ),
);
/// DXT1 compressed format.
pub const FORMAT_DXT1: PixelFormat = PixelFormat::new(
    PixelFormatKind::Dxt1,
    0,
    comp4(
        ComponentSpec::new(component_kind::COMPRESSED, representation::COMPRESSED, 0),
        E,
        E,
        E,
    ),
);
/// DXT3 compressed format.
pub const FORMAT_DXT3: PixelFormat = PixelFormat::new(
    PixelFormatKind::Dxt3,
    0,
    comp4(
        ComponentSpec::new(component_kind::COMPRESSED, representation::COMPRESSED, 0),
        E,
        E,
        E,
    ),
);
/// DXT5 compressed format.
pub const FORMAT_DXT5: PixelFormat = PixelFormat::new(
    PixelFormatKind::Dxt5,
    0,
    comp4(
        ComponentSpec::new(component_kind::COMPRESSED, representation::COMPRESSED, 0),
        E,
        E,
        E,
    ),
);
/// 16-bit bump-map format (signed U/V offsets).
pub const FORMAT_BUMP_16: PixelFormat = PixelFormat::new(
    PixelFormatKind::Bump,
    16,
    comp4(
        fixed(component_kind::OFFSET_U, 8),
        fixed(component_kind::OFFSET_V, 8),
        E,
        E,
    ),
);
/// 32-bit bump-with-luminance format: signed U/V offsets, an unsigned
/// luminance component, and an unsigned padding component.
pub const FORMAT_BUMP_LUMA_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::BumpLuma,
    32,
    comp4(
        fixed(component_kind::OFFSET_U, 8),
        fixed(component_kind::OFFSET_V, 8),
        spec(component_kind::LUMA, representation::FIXED, 8, false),
        spec(component_kind::PADDING, representation::UNKNOWN, 8, false),
    ),
);
/// 16-bit BGRA 5-5-5-1 format: the components are stored blue-first.
pub const FORMAT_BGRA_5551: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    16,
    comp4(
        fixed(component_kind::BLUE, 5),
        fixed(component_kind::GREEN, 5),
        fixed(component_kind::RED, 5),
        fixed(component_kind::ALPHA, 1),
    ),
);
/// 16-bit BGRA 4-4-4-4 format: the components are stored blue-first.
pub const FORMAT_BGRA_4444: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    16,
    comp4(
        fixed(component_kind::BLUE, 4),
        fixed(component_kind::GREEN, 4),
        fixed(component_kind::RED, 4),
        fixed(component_kind::ALPHA, 4),
    ),
);
/// 16-bit BGR 5-6-5 format: the components are stored blue-first.
pub const FORMAT_BGR_565: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgb,
    16,
    comp4(
        fixed(component_kind::BLUE, 5),
        fixed(component_kind::GREEN, 6),
        fixed(component_kind::RED, 5),
        E,
    ),
);
/// 32-bit BGR format with a padding byte: the components are stored
/// blue-first and the fourth component is 8 bits of padding.
pub const FORMAT_BGR_32_PADDED: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgb,
    32,
    comp4(
        fixed(component_kind::BLUE, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::RED, 8),
        ComponentSpec::new(component_kind::PADDING, representation::UNKNOWN, 8),
    ),
);
/// 32-bit ARGB format: the components are stored alpha-first.
pub const FORMAT_ARGB_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    32,
    comp4(
        fixed(component_kind::ALPHA, 8),
        fixed(component_kind::RED, 8),
        fixed(component_kind::GREEN, 8),
        fixed(component_kind::BLUE, 8),
    ),
);
/// 128-bit float RGBA format.
pub const FORMAT_RGBA_128: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    128,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::FLOAT, 32),
        ComponentSpec::new(component_kind::GREEN, representation::FLOAT, 32),
        ComponentSpec::new(component_kind::BLUE, representation::FLOAT, 32),
        ComponentSpec::new(component_kind::ALPHA, representation::FLOAT, 32),
    ),
);
/// 64-bit half-float RGBA format.
pub const FORMAT_RGBA_64: PixelFormat = PixelFormat::new(
    PixelFormatKind::Rgba,
    64,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::HALF, 16),
        ComponentSpec::new(component_kind::GREEN, representation::HALF, 16),
        ComponentSpec::new(component_kind::BLUE, representation::HALF, 16),
        ComponentSpec::new(component_kind::ALPHA, representation::HALF, 16),
    ),
);
/// 16-bit half-float single-channel format (DDS numeric FourCC 0x6f).
pub const FORMAT_R_HALF_16: PixelFormat = PixelFormat::new(
    PixelFormatKind::OneChannel,
    16,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::HALF, 16),
        E,
        E,
        E,
    ),
);
/// 32-bit half-float two-channel format (DDS numeric FourCC 0x70).
pub const FORMAT_RG_HALF_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::TwoChannel,
    32,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::HALF, 16),
        ComponentSpec::new(component_kind::GREEN, representation::HALF, 16),
        E,
        E,
    ),
);
/// 32-bit float single-channel format (DDS numeric FourCC 0x72).
pub const FORMAT_R_FLOAT_32: PixelFormat = PixelFormat::new(
    PixelFormatKind::OneChannel,
    32,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::FLOAT, 32),
        E,
        E,
        E,
    ),
);
/// 64-bit float two-channel format (DDS numeric FourCC 0x73).
pub const FORMAT_RG_FLOAT_64: PixelFormat = PixelFormat::new(
    PixelFormatKind::TwoChannel,
    64,
    comp4(
        ComponentSpec::new(component_kind::RED, representation::FLOAT, 32),
        ComponentSpec::new(component_kind::GREEN, representation::FLOAT, 32),
        E,
        E,
    ),
);
/// Preferred-layout 7 target format when the alpha format is 0: an
/// 8-bit single-channel luminance format.
pub const FORMAT_LUMA_8: PixelFormat = PixelFormat::new(
    PixelFormatKind::OneChannel,
    8,
    comp4(
        fixed(component_kind::LUMA, 8),
        E,
        E,
        E,
    ),
);
/// Preferred-layout 7 target format when the alpha format is not 0: an
/// 8-bit single-channel alpha format.
pub const FORMAT_ALPHA_8: PixelFormat = PixelFormat::new(
    PixelFormatKind::OneChannel,
    8,
    comp4(
        fixed(component_kind::ALPHA, 8),
        E,
        E,
        E,
    ),
);

/// Builds a format from explicit channel masks, sorting the red, green
/// and blue masks into descending order exactly as the original does
/// (the alpha mask is never part of the sort). The family is Rgba when
/// an alpha mask is present, Rgb otherwise.
pub fn create_format_from_masks(
    bits_per_pixel: u8,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
    alpha_mask: u32,
) -> PixelFormat {
    let mut format = PixelFormat::default_palettized();
    format.bits_per_pixel = bits_per_pixel;
    format.kind = if alpha_mask != 0 {
        PixelFormatKind::Rgba
    } else {
        PixelFormatKind::Rgb
    };
    format.object_flags |= 1;
    format.renderer_hint = 0xffff_ffff;
    format.tiling = 0;

    fn count_bits(mut mask: u32) -> u32 {
        let mut bits = 0;
        while mask != 0 {
            bits += mask & 1;
            mask >>= 1;
        }
        bits
    }

    let mut masks = [red_mask, green_mask, blue_mask, alpha_mask];
    let mut bits = [
        count_bits(red_mask),
        count_bits(green_mask),
        count_bits(blue_mask),
        count_bits(alpha_mask),
    ];
    let mut kinds = [
        component_kind::RED,
        component_kind::GREEN,
        component_kind::BLUE,
        component_kind::ALPHA,
    ];

    for i in 0..3 {
        if masks[i] == 0 {
            continue;
        }
        for inner in (i + 1)..3 {
            let mask_outer = masks[i];
            let mask_inner = masks[inner];
            if mask_outer > mask_inner {
                let bits_inner = bits[inner];
                let kind_inner = kinds[inner];
                masks[inner] = mask_outer;
                bits[inner] = bits[i];
                kinds[inner] = kinds[i];
                kinds[i] = kind_inner;
                masks[i] = mask_inner;
                bits[i] = bits_inner;
            }
        }
    }

    let mut component_index = 0usize;
    for mask_index in 0..4 {
        if masks[mask_index] != 0 {
            format.components[component_index] = ComponentSpec {
                kind: kinds[mask_index],
                representation: representation::FIXED,
                bits: bits[mask_index] as u8,
                signed: true,
            };
            component_index += 1;
        }
    }
    for i in component_index..4 {
        format.components[i] = ComponentSpec::EMPTY;
    }
    format
}

// ---------------------------------------------------------------------------
// Per-format channel bit layout
// ---------------------------------------------------------------------------

/// Channel masks and shifts derived from a pixel format. For each of the
/// four channel kinds (red, green, blue, alpha) it stores the packed mask,
/// the packed shift (position inside the packed pixel), and the scaling
/// shift (8 minus the channel bit count) used to scale 8-bit values down
/// into the channel. This is the layout record every converter receives.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct PixelFormatBitLayout {
    pub masks: [u32; 4],
    pub packed_shift: [u8; 4],
    pub scaling_shift: [u8; 4],
    pub channel_bits: [u8; 4],
}

impl PixelFormatBitLayout {
    pub fn from_format(format: &PixelFormat) -> PixelFormatBitLayout {
        let mut layout = PixelFormatBitLayout {
            masks: [0; 4],
            packed_shift: [0; 4],
            scaling_shift: [0; 4],
            channel_bits: [0; 4],
        };
        for kind in 0..4i32 {
            let i = kind as usize;
            layout.masks[i] = format.component_mask(kind);
            layout.packed_shift[i] = format.component_shift(kind) as u8;
            layout.channel_bits[i] = format.component_bits(kind);
            layout.scaling_shift[i] = 8u8.wrapping_sub(format.component_bits(kind));
        }
        layout
    }

    pub fn red_mask(&self) -> u32 {
        self.masks[0]
    }
    pub fn green_mask(&self) -> u32 {
        self.masks[1]
    }
    pub fn blue_mask(&self) -> u32 {
        self.masks[2]
    }
    pub fn alpha_mask(&self) -> u32 {
        self.masks[3]
    }
}

/// Bit-replication channel expansion used by the DDS 16-bit converter:
/// repeats the channel's bit pattern until it fills a byte. `bits` here
/// is the layout record's third per-channel byte (8 minus the channel
/// bit count), exactly as the original expansion routine receives it.
fn expand_channel_replicated(raw: u32, layout: &PixelFormatBitLayout, channel: usize) -> u8 {
    let bits = layout.scaling_shift[channel];
    let shift = layout.packed_shift[channel];
    let mut value = (raw & layout.masks[channel]) >> shift;
    let mut acc: u32 = 0;
    let mut remaining = bits;
    let step = 8 - bits;
    if step == 0 {
        // A channel with no bits: the original's loop cannot advance
        // here; the extracted value is zero in every reachable case.
        return value as u8;
    }
    while step <= remaining {
        acc |= value;
        acc <<= step;
        remaining -= step;
    }
    acc >>= step;
    acc |= value >> ((8 - bits) - remaining);
    value <<= bits;
    (value | acc) as u8
}

// ---------------------------------------------------------------------------
// Palette and pixel data
// ---------------------------------------------------------------------------

/// A colour palette: a list of RGBA entries plus the palette-alpha flag.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Palette {
    pub has_alpha: bool,
    pub entries: Vec<[u8; 4]>,
}

impl Palette {
    pub fn new(has_alpha: bool, entries: Vec<[u8; 4]>) -> Palette {
        Palette { has_alpha, entries }
    }
}

/// A CPU-side image: pixel bytes for every mip level and face, the per
/// level widths, heights and byte offsets, and an optional palette.
/// Offsets follow the original allocation: level sizes accumulate in
/// order, with one extra trailing offset, and each face occupies
/// `offsets[levels]` bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct PixelData {
    pub format: PixelFormat,
    pub palette: Option<Palette>,
    pub pixels: Vec<u8>,
    pub widths: Vec<u32>,
    pub heights: Vec<u32>,
    pub offsets: Vec<u32>,
    pub mipmap_levels: u32,
    pub pixel_stride: u32,
    pub faces: u32,
}

fn level_byte_size(format: &PixelFormat, width: u32, height: u32) -> u32 {
    if format.is_compressed() {
        let block_bytes: u32 = if format.kind == PixelFormatKind::Dxt1 { 8 } else { 16 };
        let block_width = (width + 3) & !3;
        let block_height = (height + 3) & !3;
        ((block_width.wrapping_mul(block_height)) >> 4).wrapping_mul(block_bytes)
    } else {
        let stride = (format.bits_per_pixel as u32) >> 3;
        if stride != 0 {
            width.wrapping_mul(height).wrapping_mul(stride)
        } else {
            width.wrapping_mul(height) >> 1
        }
    }
}

/// The number of mipmap levels in a full chain for the given size:
/// the larger of the two dimensions' bit lengths, or zero when
/// either dimension is zero.
fn calculate_mipmap_levels(width: u32, height: u32) -> u32 {
    if width == 0 || height == 0 {
        return 0;
    }
    fn bit_length(mut value: u32) -> u32 {
        let mut length = 0;
        while value != 0 {
            length += 1;
            value >>= 1;
        }
        length
    }
    bit_length(width).max(bit_length(height))
}

impl PixelData {
    pub fn new(width: u32, height: u32, format: PixelFormat, mipmap_levels: u32, faces: u32) -> PixelData {
        let levels = if mipmap_levels == 0 {
            calculate_mipmap_levels(width, height)
        } else {
            mipmap_levels
        };
        let mut widths = Vec::with_capacity(levels as usize);
        let mut heights = Vec::with_capacity(levels as usize);
        let mut offsets = Vec::with_capacity(levels as usize + 1);
        let mut total: u32 = 0;
        for level in 0..levels {
            let w = (width >> level).max(1);
            let h = (height >> level).max(1);
            widths.push(w);
            heights.push(h);
            offsets.push(total);
            total += level_byte_size(&format, w, h);
        }
        offsets.push(total);
        let face_total = total * faces.max(1);
        PixelData {
            format,
            palette: None,
            pixels: vec![0u8; face_total as usize],
            widths,
            heights,
            offsets,
            mipmap_levels: levels,
            pixel_stride: if format.is_compressed() {
                0
            } else {
                (format.bits_per_pixel as u32) >> 3
            },
            faces: faces.max(1),
        }
    }

    pub fn width(&self, level: u32) -> u32 {
        self.widths[level as usize]
    }

    pub fn height(&self, level: u32) -> u32 {
        self.heights[level as usize]
    }

    pub fn size_in_bytes(&self, level: u32) -> u32 {
        self.offsets[level as usize + 1] - self.offsets[level as usize]
    }

    pub fn pixels_offset(&self, level: u32, face: u32) -> usize {
        (self.offsets[level as usize] + face * self.offsets[self.mipmap_levels as usize]) as usize
    }

    pub fn pixels_range(&self, level: u32, face: u32) -> std::ops::Range<usize> {
        let start = self.pixels_offset(level, face);
        start..start + self.size_in_bytes(level) as usize
    }
}

// ---------------------------------------------------------------------------
// Pixel converter functions
//
// Every converter shares the original signature shape: destination width,
// height and byte size, the destination byte buffer, the optional source
// palette, the destination bit layout, the source bytes, and the source
// bit layout.
// ---------------------------------------------------------------------------

pub type PixelConvertFn = fn(
    width: u32,
    height: u32,
    dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
);

fn read_u16(src: &[u8], index: usize) -> u16 {
    u16::from_le_bytes([src[index * 2], src[index * 2 + 1]])
}

fn read_u32(src: &[u8], index: usize) -> u32 {
    let i = index * 4;
    u32::from_le_bytes([src[i], src[i + 1], src[i + 2], src[i + 3]])
}

fn write_u16(dest: &mut [u8], index: usize, value: u16) {
    dest[index * 2..index * 2 + 2].copy_from_slice(&value.to_le_bytes());
}

fn write_u32(dest: &mut [u8], index: usize, value: u32) {
    dest[index * 4..index * 4 + 4].copy_from_slice(&value.to_le_bytes());
}

/// Generic packed-to-packed channel remap: each 16-bit source pixel's
/// channels are extracted with the source layout and re-scaled into the
/// destination layout (the rescale shifts left by the source scaling
/// shift, then right by the destination scaling shift).
pub fn convert_packed_channels_generic(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    fn channel(pixel: u32, src: &PixelFormatBitLayout, dest: &PixelFormatBitLayout, c: usize) -> u16 {
        let mut value = ((pixel & src.masks[c]) >> src.packed_shift[c]) as u8;
        value = value << src.scaling_shift[c];
        value = value >> dest.scaling_shift[c];
        ((value as u16) << dest.packed_shift[c]) & (dest.masks[c] as u16)
    }
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u16(src, i) as u32;
        let out = channel(pixel, src_layout, dest_layout, 1)
            | channel(pixel, src_layout, dest_layout, 0)
            | channel(pixel, src_layout, dest_layout, 2)
            | channel(pixel, src_layout, dest_layout, 3);
        write_u16(dest, i, out);
    }
}

/// 24-bit source to 16-bit destination. The constant channel is filled
/// from a fully opaque value; the three colour bytes are taken in
/// source order byte 0, byte 1, byte 2 into channels 0, 1, 2.
pub fn convert_rgb_to_16bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let b0 = src[i * 3] as u16;
        let b1 = src[i * 3 + 1] as u16;
        let b2 = src[i * 3 + 2] as u16;
        let mut pixel: u16 = (((0xffu16 >> layout.scaling_shift[3]) << layout.packed_shift[3]) & (layout.masks[3] as u16));
        pixel |= ((b0 >> layout.scaling_shift[0]) << layout.packed_shift[0]) & (layout.masks[0] as u16);
        pixel |= ((b2 >> layout.scaling_shift[2]) << layout.packed_shift[2]) & (layout.masks[2] as u16);
        pixel |= ((b1 >> layout.scaling_shift[1]) << layout.packed_shift[1]) & (layout.masks[1] as u16);
        write_u16(dest, i, pixel);
    }
}

/// 24-bit source to 32-bit destination, with a fully opaque constant
/// channel.
pub fn convert_rgb_to_32bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let b0 = src[i * 3] as u32;
        let b1 = src[i * 3 + 1] as u32;
        let b2 = src[i * 3 + 2] as u32;
        let c0 = ((b0 >> layout.scaling_shift[0]) << layout.packed_shift[0]) & layout.masks[0];
        let c1 = ((b1 >> layout.scaling_shift[1]) << layout.packed_shift[1]) & layout.masks[1];
        let c2 = ((b2 >> layout.scaling_shift[2]) << layout.packed_shift[2]) & layout.masks[2];
        let c3 = ((0xffu32 >> layout.scaling_shift[3]) << layout.packed_shift[3]) & layout.masks[3];
        write_u32(dest, i, c0 | c1 | c2 | c3);
    }
}

/// 32-bit RGBA source to a packed 16-bit destination.
pub fn convert_rgba_to_packed(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let red = src[i * 4] as u32;
        let green = src[i * 4 + 1] as u32;
        let blue = src[i * 4 + 2] as u32;
        let alpha = src[i * 4 + 3] as u32;
        let value = (((red >> layout.scaling_shift[0]) << layout.packed_shift[0]) & layout.masks[0])
            | (((green >> layout.scaling_shift[1]) << layout.packed_shift[1]) & layout.masks[1])
            | (((blue >> layout.scaling_shift[2]) << layout.packed_shift[2]) & layout.masks[2])
            | (((alpha >> layout.scaling_shift[3]) << layout.packed_shift[3]) & layout.masks[3]);
        write_u16(dest, i, value as u16);
    }
}

/// 32-bit RGBA source to a packed 32-bit destination.
pub fn convert_rgba_to_packed32(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let red = src[i * 4] as u32;
        let green = src[i * 4 + 1] as u32;
        let blue = src[i * 4 + 2] as u32;
        let alpha = src[i * 4 + 3] as u32;
        let value = (((red >> layout.scaling_shift[0]) << layout.packed_shift[0]) & layout.masks[0])
            | (((green >> layout.scaling_shift[1]) << layout.packed_shift[1]) & layout.masks[1])
            | (((blue >> layout.scaling_shift[2]) << layout.packed_shift[2]) & layout.masks[2])
            | (((alpha >> layout.scaling_shift[3]) << layout.packed_shift[3]) & layout.masks[3]);
        write_u32(dest, i, value);
    }
}

/// RGBA source to 24-bit destination: swaps the channel order when the
/// destination red mask is 0xff0000, copies the first three bytes when
/// it is 0xff; does nothing unless the destination green mask is 0xff00.
pub fn convert_rgba_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    if dest_layout.green_mask() != 0xff00 {
        return;
    }
    let count = (width * height) as usize;
    if dest_layout.red_mask() == 0xff0000 {
        for i in 0..count {
            dest[i * 3] = src[i * 4 + 2];
            dest[i * 3 + 1] = src[i * 4 + 1];
            dest[i * 3 + 2] = src[i * 4];
        }
    } else if dest_layout.red_mask() == 0xff {
        for i in 0..count {
            dest[i * 3] = src[i * 4];
            dest[i * 3 + 1] = src[i * 4 + 1];
            dest[i * 3 + 2] = src[i * 4 + 2];
        }
    }
}

/// 24-bit source to 24-bit destination: same mask-gated swap/copy rule
/// as convert_rgba_to_24bit, with a 3-byte source stride.
pub fn convert_rgb_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    if dest_layout.green_mask() != 0xff00 {
        return;
    }
    let count = (width * height) as usize;
    if dest_layout.red_mask() == 0xff0000 {
        for i in 0..count {
            dest[i * 3] = src[i * 3 + 2];
            dest[i * 3 + 1] = src[i * 3 + 1];
            dest[i * 3 + 2] = src[i * 3];
        }
    } else if dest_layout.red_mask() == 0xff {
        dest[..count * 3].copy_from_slice(&src[..count * 3]);
    }
}

/// 24-bit source to RGBA destination, writing 0xff alpha; swaps the
/// channel order when the source red mask is 0xff0000; does nothing
/// unless the source green mask is 0xff00.
pub fn convert_rgb_to_rgba(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    if src_layout.green_mask() != 0xff00 {
        return;
    }
    let count = (width * height) as usize;
    if src_layout.red_mask() == 0xff0000 {
        for i in 0..count {
            dest[i * 4] = src[i * 3 + 2];
            dest[i * 4 + 1] = src[i * 3 + 1];
            dest[i * 4 + 2] = src[i * 3];
            dest[i * 4 + 3] = 0xff;
        }
    } else {
        for i in 0..count {
            dest[i * 4] = src[i * 3];
            dest[i * 4 + 1] = src[i * 3 + 1];
            dest[i * 4 + 2] = src[i * 3 + 2];
            dest[i * 4 + 3] = 0xff;
        }
    }
}

/// 16-bit packed source to 24-bit destination (three bytes per pixel),
/// using the source layout's masks and shifts.
pub fn convert_packed16_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u16(src, i) as u32;
        dest[i * 3] = (((pixel & src_layout.masks[0]) >> src_layout.packed_shift[0]) << src_layout.scaling_shift[0]) as u8;
        dest[i * 3 + 1] = (((pixel & src_layout.masks[1]) >> src_layout.packed_shift[1]) << src_layout.scaling_shift[1]) as u8;
        dest[i * 3 + 2] = (((pixel & src_layout.masks[2]) >> src_layout.packed_shift[2]) << src_layout.scaling_shift[2]) as u8;
    }
}

/// 16-bit packed source (with alpha) to RGBA destination.
pub fn convert_packed16_to_rgba(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u16(src, i) as u32;
        for c in 0..4 {
            dest[i * 4 + c] =
                (((pixel & src_layout.masks[c]) >> src_layout.packed_shift[c]) << src_layout.scaling_shift[c]) as u8;
        }
    }
}

/// 16-bit packed source (no alpha) to RGBA destination; the fourth byte
/// of every pixel is forced to 0xff.
pub fn convert_packed16_to_rgba_opaque(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u16(src, i) as u32;
        for c in 0..3 {
            dest[i * 4 + c] =
                (((pixel & src_layout.masks[c]) >> src_layout.packed_shift[c]) << src_layout.scaling_shift[c]) as u8;
        }
        dest[i * 4 + 3] = 0xff;
    }
}

/// 32-bit packed source to 24-bit destination.
pub fn convert_packed32_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u32(src, i);
        for c in 0..3 {
            dest[i * 3 + c] =
                (((pixel & src_layout.masks[c]) >> src_layout.packed_shift[c]) << src_layout.scaling_shift[c]) as u8;
        }
    }
}

/// 32-bit packed source (with alpha) to RGBA destination.
pub fn convert_packed32_to_rgba(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u32(src, i);
        for c in 0..4 {
            dest[i * 4 + c] =
                (((pixel & src_layout.masks[c]) >> src_layout.packed_shift[c]) << src_layout.scaling_shift[c]) as u8;
        }
    }
}

/// 32-bit packed source (no alpha) to RGBA destination; the fourth byte
/// of every pixel is written as -1 (0xff).
pub fn convert_packed32_to_rgba_opaque(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    _dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    src_layout: &PixelFormatBitLayout,
) {
    let count = (width * height) as usize;
    for i in 0..count {
        let pixel = read_u32(src, i);
        for c in 0..3 {
            dest[i * 4 + c] =
                (((pixel & src_layout.masks[c]) >> src_layout.packed_shift[c]) << src_layout.scaling_shift[c]) as u8;
        }
        dest[i * 4 + 3] = 0xff;
    }
}

/// 32-bit RGBA source to a packed 16-bit destination. Note the original
/// reads the blue byte into the channel-3 slot (not channel 2); that
/// indexing is preserved.
pub fn convert_rgba_to_packed16(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let r = src[i * 4] as u16;
        let g = src[i * 4 + 1] as u16;
        let b = src[i * 4 + 2] as u16;
        let value = ((r >> layout.scaling_shift[0]) << layout.packed_shift[0]) & (layout.masks[0] as u16)
            | ((g >> layout.scaling_shift[1]) << layout.packed_shift[1]) & (layout.masks[1] as u16)
            | ((b >> layout.scaling_shift[3]) << layout.packed_shift[3]) & (layout.masks[3] as u16);
        write_u16(dest, i, value);
    }
}

/// Bump-format source (2 bytes per pixel) to a 32-bit destination. The
/// third channel is filled from a fully opaque constant.
pub fn convert_bump_to_32bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let b0 = src[i * 2] as u32;
        let b1 = src[i * 2 + 1] as u32;
        let mut value = ((b0 >> layout.scaling_shift[0]) << layout.packed_shift[0]) & layout.masks[0];
        value |= ((b1 >> layout.scaling_shift[1]) << layout.packed_shift[1]) & layout.masks[1];
        value |= ((0xffff_ffffu32 >> layout.scaling_shift[3]) << layout.packed_shift[3]) & layout.masks[3];
        write_u32(dest, i, value);
    }
}

/// Bump-format source (2 bytes per pixel) to a 16-bit destination. The
/// third channel is filled from a fully opaque constant.
pub fn convert_bump_to_16bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let b0 = src[i * 2];
        let b1 = src[i * 2 + 1];
        let comp1 = ((b0 >> layout.scaling_shift[0]) << layout.packed_shift[0]) & (layout.masks[0] as u8);
        let comp2 = ((b1 >> layout.scaling_shift[1]) << layout.packed_shift[1]) & (layout.masks[1] as u8);
        let comp3 = ((0xffu8 >> layout.scaling_shift[3]) << layout.packed_shift[3]) & (layout.masks[3] as u8);
        write_u16(dest, i, (comp1 | comp2 | comp3) as u16);
    }
}

/// Bump-luma source (4 bytes per pixel) to a 32-bit destination: red,
/// green and the fourth source byte are packed; the blue byte is
/// skipped, exactly as the original does.
pub fn convert_bump_luma_to_32bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    _palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let layout = dest_layout;
    let count = (width * height) as usize;
    for i in 0..count {
        let red = src[i * 4] as u32;
        let green = src[i * 4 + 1] as u32;
        let alpha = src[i * 4 + 2] as u32;
        let value = (((red >> layout.scaling_shift[0]) << layout.packed_shift[0]) & layout.masks[0])
            | (((alpha >> layout.scaling_shift[3]) << layout.packed_shift[3]) & layout.masks[3])
            | (((green >> layout.scaling_shift[1]) << layout.packed_shift[1]) & layout.masks[1]);
        write_u32(dest, i, value);
    }
}

// ---------------------------------------------------------------------------
// Palette-expansion converters
// ---------------------------------------------------------------------------

/// Unpacks 4-bit palette indices (two per byte, high nibble first) into
/// a temporary index buffer, as several of the paletted converters do.
fn unpack_4bit_indices(width: u32, height: u32, src: &[u8]) -> Vec<u8> {
    let mut indices = vec![0u8; (width * height) as usize];
    let count = ((width >> 1) * height) as usize;
    for i in 0..count {
        indices[i * 2] = src[i] >> 4;
        indices[i * 2 + 1] = src[i] & 0xf;
    }
    indices
}

/// 4-bit paletted source to a 32-bit destination: builds a 16-entry
/// colour table from the palette through the destination layout (alpha
/// comes from a fully opaque value), then maps each unpacked index.
pub fn expand_paletted_image(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let indices = unpack_4bit_indices(width, height, src);
    let bits = dest_layout;
    let mut colours = [0u32; 16];
    for i in 0..16 {
        colours[i] = (((entries[i][0] as u32 >> bits.scaling_shift[0]) << bits.packed_shift[0]) & bits.masks[0])
            | (((entries[i][1] as u32 >> bits.scaling_shift[1]) << bits.packed_shift[1]) & bits.masks[1])
            | (((entries[i][2] as u32 >> bits.scaling_shift[2]) << bits.packed_shift[2]) & bits.masks[2])
            | (((255u32 >> bits.scaling_shift[3]) << bits.packed_shift[3]) & bits.masks[3]);
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u32(dest, i, colours[indices[i] as usize]);
    }
}

/// 4-bit paletted source to a 32-bit destination, using each palette
/// entry's own alpha (unlike expand_paletted_image).
pub fn convert_4bit_paletted_to_32bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let indices = unpack_4bit_indices(width, height, src);
    let format = dest_layout;
    let mut colours = [0u32; 16];
    for i in 0..16 {
        colours[i] = (((entries[i][0] as u32 >> format.scaling_shift[0]) << format.packed_shift[0]) & format.masks[0])
            | (((entries[i][1] as u32 >> format.scaling_shift[1]) << format.packed_shift[1]) & format.masks[1])
            | (((entries[i][2] as u32 >> format.scaling_shift[2]) << format.packed_shift[2]) & format.masks[2])
            | (((entries[i][3] as u32 >> format.scaling_shift[3]) << format.packed_shift[3]) & format.masks[3]);
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u32(dest, i, colours[indices[i] as usize]);
    }
}

/// 4-bit paletted source to 24-bit destination. Does nothing unless the
/// destination green mask is 0xff00; writes palette entries in red,
/// green, blue order when the red mask is 0xff, or blue, green, red
/// order when it is 0xff0000.
pub fn convert_4bit_paletted_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    if dest_layout.green_mask() != 0xff00 {
        return;
    }
    let indices = unpack_4bit_indices(width, height, src);
    let count = (width * height) as usize;
    if dest_layout.red_mask() == 0xff {
        for i in 0..count {
            let entry = entries[indices[i] as usize];
            dest[i * 3] = entry[0];
            dest[i * 3 + 1] = entry[1];
            dest[i * 3 + 2] = entry[2];
        }
    } else if dest_layout.red_mask() == 0xff0000 {
        for i in 0..count {
            let entry = entries[indices[i] as usize];
            dest[i * 3] = entry[2];
            dest[i * 3 + 1] = entry[1];
            dest[i * 3 + 2] = entry[0];
        }
    }
}

/// 8-bit paletted source to a 16-bit destination: builds a 256-entry
/// table from the palette through the destination layout (alpha from a
/// fully opaque value), then maps each source index.
pub fn convert_palette_to_16bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let bits = dest_layout;
    let mut table = [0u16; 256];
    for i in 0..256 {
        table[i] = ((((entries[i][0] as u32 >> bits.scaling_shift[0]) << bits.packed_shift[0]) & bits.masks[0])
            | (((entries[i][1] as u32 >> bits.scaling_shift[1]) << bits.packed_shift[1]) & bits.masks[1])
            | (((entries[i][2] as u32 >> bits.scaling_shift[2]) << bits.packed_shift[2]) & bits.masks[2])
            | (((0xffu32 >> bits.scaling_shift[3]) << bits.packed_shift[3]) & bits.masks[3])) as u16;
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u16(dest, i, table[src[i] as usize]);
    }
}

/// 8-bit paletted source to a 16-bit destination, using each palette
/// entry's own alpha.
pub fn convert_paletted_to_16bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let format = dest_layout;
    let mut table = [0u16; 256];
    for i in 0..256 {
        // Each channel is truncated to a byte after the right shift,
        // then shifted left and masked, exactly as the original does.
        table[i] = (((entries[i][0] >> format.scaling_shift[0]) as u16) << format.packed_shift[0])
            & (format.masks[0] as u16)
            | (((entries[i][1] >> format.scaling_shift[1]) as u16) << format.packed_shift[1])
                & (format.masks[1] as u16)
            | (((entries[i][2] >> format.scaling_shift[2]) as u16) << format.packed_shift[2])
                & (format.masks[2] as u16)
            | (((entries[i][3] >> format.scaling_shift[3]) as u16) << format.packed_shift[3])
                & (format.masks[3] as u16);
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u16(dest, i, table[src[i] as usize]);
    }
}

/// 8-bit paletted source to a 32-bit destination: builds a 256-entry
/// table from the palette through the destination layout, with the
/// alpha channel filled from a fully opaque value.
pub fn convert_paletted_to_32bit_opaque_alpha(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let format = dest_layout;
    let mut table = [0u32; 256];
    for i in 0..256 {
        table[i] = (((0xffu32 >> format.scaling_shift[3]) << format.packed_shift[3]) & format.masks[3])
            | (((entries[i][2] as u32 >> format.scaling_shift[2]) << format.packed_shift[2]) & format.masks[2])
            | (((entries[i][1] as u32 >> format.scaling_shift[1]) << format.packed_shift[1]) & format.masks[1])
            | (((entries[i][0] as u32 >> format.scaling_shift[0]) << format.packed_shift[0]) & format.masks[0]);
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u32(dest, i, table[src[i] as usize]);
    }
}

/// 8-bit paletted source to a packed destination: builds a 256-entry
/// table mapping palette RGBA through the destination layout, then
/// writes one converted pixel per source index.
pub fn convert_palettized_to_format(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let format = dest_layout;
    let mut table = [0u32; 256];
    for i in 0..256 {
        table[i] = (((entries[i][0] as u32 >> format.scaling_shift[0]) << format.packed_shift[0]) & format.masks[0])
            | (((entries[i][1] as u32 >> format.scaling_shift[1]) << format.packed_shift[1]) & format.masks[1])
            | (((entries[i][2] as u32 >> format.scaling_shift[2]) << format.packed_shift[2]) & format.masks[2])
            | (((entries[i][3] as u32 >> format.scaling_shift[3]) << format.packed_shift[3]) & format.masks[3]);
    }
    let count = (width * height) as usize;
    for i in 0..count {
        write_u32(dest, i, table[src[i] as usize]);
    }
}

/// 8-bit paletted source to a 24-bit destination. Does nothing unless
/// the destination green mask is 0xff00; then writes palette entries
/// in red, green, blue order when the destination red mask is 0xff, or
/// blue, green, red order when it is 0xff0000.
pub fn convert_paletted_to_24bit(
    width: u32,
    height: u32,
    _dest_size: u32,
    dest: &mut [u8],
    palette: Option<&Palette>,
    dest_layout: &PixelFormatBitLayout,
    src: &[u8],
    _src_layout: &PixelFormatBitLayout,
) {
    let palette = palette.expect("paletted conversion requires a palette");
    let entries = &palette.entries;
    let layout = dest_layout;
    if layout.masks[1] != 0xff00 {
        return;
    }
    let count = (width * height) as usize;
    if layout.masks[0] == 0xff {
        for i in 0..count {
            let entry = entries[src[i] as usize];
            dest[i * 3] = entry[0];
            dest[i * 3 + 1] = entry[1];
            dest[i * 3 + 2] = entry[2];
        }
    } else if layout.masks[0] == 0xff0000 {
        for i in 0..count {
            let entry = entries[src[i] as usize];
            dest[i * 3] = entry[2];
            dest[i * 3 + 1] = entry[1];
            dest[i * 3 + 2] = entry[0];
        }
    }
}

// ---------------------------------------------------------------------------
// Byte streams
// ---------------------------------------------------------------------------

/// Seek origin, mirroring the stream seek modes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeekOrigin {
    Begin,
    Current,
    End,
}

/// A readable byte stream with the operations the readers use: read,
/// seek, and an endian-swap toggle (the DDS header reader sets it when
/// the magic arrives byte-swapped).
pub trait BinaryStream {
    /// Reads bytes into `buffer`, returns the number of bytes read, and
    /// advances the stream position by that amount.
    fn read(&mut self, buffer: &mut [u8]) -> u32;
    fn seek(&mut self, offset: i32, origin: SeekOrigin);
    fn set_endian_swap(&mut self, swap: bool);
    fn endian_swap(&self) -> bool {
        false
    }
    /// Whether the stream represents a successfully opened file.
    fn is_valid(&self) -> bool {
        true
    }
    /// Reads one 32-bit value, applying the endian swap when set.
    fn read_u32(&mut self) -> u32 {
        let mut bytes = [0u8; 4];
        self.read(&mut bytes);
        if self.endian_swap() {
            u32::from_be_bytes(bytes)
        } else {
            u32::from_le_bytes(bytes)
        }
    }
}

/// An in-memory byte stream over a byte slice, with a validity flag
/// standing in for an opened file handle.
pub struct SliceStream<'a> {
    data: &'a [u8],
    position: usize,
    swap: bool,
    valid: bool,
}

impl<'a> SliceStream<'a> {
    pub fn new(data: &'a [u8]) -> SliceStream<'a> {
        SliceStream {
            data,
            position: 0,
            swap: false,
            valid: true,
        }
    }

    pub fn invalid() -> SliceStream<'a> {
        SliceStream {
            data: &[],
            position: 0,
            swap: false,
            valid: false,
        }
    }

    pub fn is_valid(&self) -> bool {
        self.valid
    }

    pub fn position(&self) -> usize {
        self.position
    }
}

impl<'a> BinaryStream for SliceStream<'a> {
    fn read(&mut self, buffer: &mut [u8]) -> u32 {
        let available = self.data.len().saturating_sub(self.position);
        let count = available.min(buffer.len());
        buffer[..count].copy_from_slice(&self.data[self.position..self.position + count]);
        self.position += count;
        count as u32
    }

    fn seek(&mut self, offset: i32, origin: SeekOrigin) {
        let base = match origin {
            SeekOrigin::Begin => 0i64,
            SeekOrigin::Current => self.position as i64,
            SeekOrigin::End => self.data.len() as i64,
        };
        self.position = (base + offset as i64).max(0) as usize;
    }

    fn set_endian_swap(&mut self, swap: bool) {
        self.swap = swap;
    }

    fn endian_swap(&self) -> bool {
        self.swap
    }

    fn is_valid(&self) -> bool {
        self.valid
    }
}

// ---------------------------------------------------------------------------
// Image readers
// ---------------------------------------------------------------------------

/// The image-properties record produced by a reader's header query:
/// width, height, pixel format, mipmap flag and face count.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct ImageProperties {
    pub width: u32,
    pub height: u32,
    pub format: Option<PixelFormat>,
    pub mipmap: bool,
    pub faces: u32,
}

/// An image file reader registered with the converter.
pub trait ImageReader {
    /// Whether this reader handles the given file extension.
    fn can_read_file(&self, extension: &str) -> bool;
    /// Reads and decodes the whole image from the stream, reusing
    /// `dest` when supplied and suitable.
    fn read_file(&mut self, stream: &mut dyn BinaryStream, dest: Option<PixelData>) -> Option<PixelData>;
    /// Reads only the header, reporting the image properties.
    fn read_header_properties(
        &mut self,
        stream: &mut dyn BinaryStream,
        properties: &mut ImageProperties,
    ) -> bool;
}

/// Case-insensitive string equality, as the original string compare.
fn extension_equals(extension: &str, target: &str) -> bool {
    extension.eq_ignore_ascii_case(target)
}

/// Extracts the extension (including the dot) from a file name.
fn file_extension(path: &str) -> String {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    match name.rfind('.') {
        Some(index) => name[index..].to_string(),
        None => String::new(),
    }
}

/// Standardizes a file path the way the original path helper does:
/// backslashes become forward slashes.
fn standardize_file_path(path: &str) -> String {
    path.replace('\\', "/")
}

// ---------------------------------------------------------------------------
// The device image converter
// ---------------------------------------------------------------------------

/// Format preferences consulted by the format-selection functions:
/// preferred pixel layout, alpha format, and mipmap flag.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct FormatPrefs {
    pub preferred_pixel_layout: i32,
    pub alpha_format: i32,
    pub mip_flag: i32,
}

/// Whether a source format can be converted to a destination format.
/// Validates equality, endianness, compression, the 24-bit mask rule,
/// and the per-source-family destination rules, in the original order.
pub fn can_convert_pixel_format(source: &PixelFormat, dest: &PixelFormat) -> bool {
    let dest_format = dest.format();
    let dest_bpp = dest.bits_per_pixel();
    let bits = PixelFormatBitLayout::from_format(dest);
    if source == dest {
        return true;
    }
    if !source.little_endian() || !dest.little_endian() || dest.is_compressed() {
        return false;
    }
    if dest_bpp == 24 && (bits.green_mask() != 0xff00 || (bits.red_mask() != 0xff && bits.red_mask() != 0xff0000)) {
        return false;
    }
    if *source == FORMAT_PALETTE_4 || *source == FORMAT_PALETTE_ALPHA_4 {
        if dest_format == PixelFormatKind::Rgb || dest_format == PixelFormatKind::Rgba {
            if dest_bpp != 24 && dest_bpp != 32 {
                return false;
            }
        } else if *dest != FORMAT_PALETTE_4 && *dest != FORMAT_PALETTE_ALPHA_4 {
            return false;
        }
    } else if *source == FORMAT_PALETTE_8 || *source == FORMAT_PALETTE_ALPHA_8 {
        if dest_format == PixelFormatKind::Rgb || dest_format == PixelFormatKind::Rgba {
            if dest_bpp != 16 && dest_bpp != 24 && dest_bpp != 32 {
                return false;
            }
        } else if *dest != FORMAT_PALETTE_8 && *dest != FORMAT_PALETTE_ALPHA_8 {
            return false;
        }
    } else if *source == FORMAT_RGB_888 || *source == FORMAT_SOURCE_RGBA || source.is_field4_in_range() {
        if dest_format == PixelFormatKind::Rgb
            || dest_format == PixelFormatKind::Rgba
            || dest_format == PixelFormatKind::Bump
            || dest_format == PixelFormatKind::BumpLuma
        {
            if dest_bpp != 16 && dest_bpp != 24 && dest_bpp != 32 {
                return false;
            }
        } else {
            return false;
        }
    } else if *source == FORMAT_BUMP_16 || *source == FORMAT_BUMP_LUMA_32 {
        if dest_format == PixelFormatKind::Bump || dest_format == PixelFormatKind::BumpLuma {
            if dest_bpp != 16 && dest_bpp != 24 && dest_bpp != 32 {
                return false;
            }
        } else {
            return false;
        }
    } else if *source == FORMAT_RGBA_4444 || *source == FORMAT_BGRA_5551 {
        if dest_bpp != 16 {
            return false;
        }
    } else {
        return false;
    }
    true
}

/// The supported source formats are the 4-bit palettized, 8-bit
/// palettized and 24-bit RGB formats.
pub fn is_supported_source_format(format: &PixelFormat) -> bool {
    *format == FORMAT_PALETTE_4 || *format == FORMAT_PALETTE_8 || *format == FORMAT_RGB_888
}

/// The supported destination formats are the 4-bit palettized-with
/// alpha, 8-bit palettized-with-alpha and source RGBA formats.
pub fn is_supported_destination_format(format: &PixelFormat) -> bool {
    *format == FORMAT_PALETTE_ALPHA_4 || *format == FORMAT_PALETTE_ALPHA_8 || *format == FORMAT_SOURCE_RGBA
}

fn source_has_alpha(source: &PixelFormat) -> bool {
    let mut alpha;
    if source.is_palettized() {
        alpha = source.kind == PixelFormatKind::PaletteAlpha;
    } else {
        alpha = source.component_bits(component_kind::ALPHA) > 0;
    }
    if source.is_compressed() {
        alpha = true;
    }
    alpha
}

fn pick_compressed_format(dest: &PixelFormat, alpha: bool) -> &'static PixelFormat {
    match dest.kind {
        PixelFormatKind::Dxt1 => &FORMAT_DXT1,
        PixelFormatKind::Dxt3 => &FORMAT_DXT3,
        PixelFormatKind::Dxt5 => &FORMAT_DXT5,
        _ => {
            if alpha {
                &FORMAT_DXT5
            } else {
                &FORMAT_DXT1
            }
        }
    }
}

/// Format selection (the converter's own destination-format function):
/// maps the preferred layout and the source alpha/compression state to
/// one of the built-in formats.
pub fn select_format(prefs: &FormatPrefs, source: &PixelFormat, dest: &PixelFormat) -> &'static PixelFormat {
    let alpha = source_has_alpha(source);
    let layout = prefs.preferred_pixel_layout;
    if layout == 14 {
        return &FORMAT_RGBA_128;
    }
    if layout == 13 {
        return &FORMAT_RGBA_64;
    }
    if layout == 2 {
        return &FORMAT_BGRA_32;
    }
    if layout == 1 {
        return if alpha { &FORMAT_BGRA_4444 } else { &FORMAT_BGR_565 };
    }
    if layout == 0 || layout == 5 {
        return if alpha { &FORMAT_DXT5 } else { &FORMAT_DXT1 };
    }
    if layout == 3 {
        return pick_compressed_format(dest, alpha);
    }
    if layout == 4 {
        return &FORMAT_BUMP_LUMA_32;
    }
    if layout == 6 {
        if dest.is_palettized() || dest.is_field4_in_range() {
            return pick_compressed_format(dest, alpha);
        }
        let bpp = dest.bits_per_pixel;
        if bpp == 16 {
            return if alpha { &FORMAT_BGRA_4444 } else { &FORMAT_BGR_565 };
        }
        if bpp == 64 {
            return &FORMAT_RGBA_64;
        }
        if bpp == 128 {
            return &FORMAT_RGBA_128;
        }
    }
    &FORMAT_BGRA_32
}

/// Format selection (the second platform variant): a larger layout
/// table, including the float formats for layouts 7 through 14, and a
/// fall-back that returns the destination format itself.
pub fn select_platform_destination_format(
    prefs: &FormatPrefs,
    _source: &PixelFormat,
    dest: &PixelFormat,
) -> PixelFormat {
    let layout = prefs.preferred_pixel_layout;
    if layout == 7 {
        if prefs.alpha_format == 0 {
            return FORMAT_LUMA_8;
        }
        return FORMAT_ALPHA_8;
    }
    if layout == 8 {
        return FORMAT_R_HALF_16;
    }
    if layout == 9 {
        return FORMAT_R_FLOAT_32;
    }
    if layout == 10 {
        return FORMAT_RG_HALF_32;
    }
    if layout == 11 {
        return FORMAT_RG_FLOAT_64;
    }
    if layout == 14 {
        return FORMAT_RGBA_128;
    }
    if layout == 13 {
        return FORMAT_RGBA_64;
    }
    if layout == 12 {
        return FORMAT_RGBA_64;
    }
    if layout == 2 {
        if prefs.alpha_format == 0 {
            return FORMAT_BGR_32_PADDED;
        }
        return FORMAT_BGRA_32;
    }
    if layout == 1 {
        if prefs.alpha_format == 1 {
            return FORMAT_BGRA_5551;
        }
        if prefs.alpha_format == 2 {
            return FORMAT_BGRA_4444;
        }
        return FORMAT_BGR_565;
    }
    if layout == 0 || layout == 5 {
        if prefs.alpha_format == 2 {
            return FORMAT_DXT5;
        }
        return FORMAT_DXT1;
    }
    if layout == 3 {
        if dest.kind == PixelFormatKind::Dxt1 {
            return FORMAT_DXT1;
        }
        if dest.kind == PixelFormatKind::Dxt3 {
            return FORMAT_DXT3;
        }
        if dest.kind == PixelFormatKind::Dxt5 {
            return FORMAT_DXT5;
        }
        if prefs.alpha_format == 2 {
            return FORMAT_DXT5;
        }
        return FORMAT_DXT1;
    }
    if layout == 4 {
        return FORMAT_BUMP_LUMA_32;
    }
    if layout == 6 {
        if dest.is_field4_in_range() || dest.is_palettized() {
            if dest.kind == PixelFormatKind::Dxt1 {
                return FORMAT_DXT1;
            }
            if dest.kind == PixelFormatKind::Dxt3 {
                return FORMAT_DXT3;
            }
            if dest.kind == PixelFormatKind::Dxt5 {
                return FORMAT_DXT5;
            }
            if prefs.alpha_format == 2 {
                return FORMAT_DXT5;
            }
            return FORMAT_DXT1;
        }
        if dest.bits_per_pixel == 16 {
            let alpha = if dest.is_palettized() {
                dest.kind == PixelFormatKind::PaletteAlpha
            } else {
                dest.component_bits(component_kind::ALPHA) > 0
            };
            let alpha = if dest.is_field4_in_range() { true } else { alpha };
            if prefs.alpha_format == 1 {
                return FORMAT_BGRA_5551;
            }
            if prefs.alpha_format == 2 {
                return FORMAT_BGRA_4444;
            }
            if prefs.alpha_format == 0 {
                return FORMAT_BGR_565;
            }
            if alpha {
                return FORMAT_BGRA_4444;
            }
            return FORMAT_BGR_565;
        }
        if dest.bits_per_pixel == 32 {
            if prefs.alpha_format == 0 {
                return FORMAT_BGR_32_PADDED;
            }
            if prefs.alpha_format == 1 || prefs.alpha_format == 2 {
                return FORMAT_BGRA_32;
            }
            if dest.kind == PixelFormatKind::Rgb {
                return FORMAT_BGR_32_PADDED;
            }
            if dest.kind == PixelFormatKind::Rgba {
                return FORMAT_BGRA_32;
            }
        }
    }
    *dest
}

/// Format selection (the third platform variant): like select_format
/// but keyed on the source format's alpha state in a different order
/// and with different fall-backs.
pub fn select_format_with_source_alpha(
    prefs: &FormatPrefs,
    source: &PixelFormat,
    dest: &PixelFormat,
) -> &'static PixelFormat {
    let alpha = source_has_alpha(source);
    let layout = prefs.preferred_pixel_layout;
    if layout == 14 {
        return &FORMAT_RGBA_128;
    }
    if layout == 13 {
        return &FORMAT_RGBA_64;
    }
    if layout == 12 {
        return &FORMAT_RGBA_64;
    }
    if layout == 1 {
        return if alpha { &FORMAT_BGRA_4444 } else { &FORMAT_BGR_565 };
    }
    if layout == 0 || layout == 5 {
        if prefs.alpha_format == 2 {
            return &FORMAT_DXT5;
        }
        return &FORMAT_DXT1;
    }
    if layout == 3 {
        if dest.kind == PixelFormatKind::Dxt1 {
            return &FORMAT_DXT1;
        }
        if dest.kind == PixelFormatKind::Dxt3 {
            return &FORMAT_DXT3;
        }
        if dest.kind == PixelFormatKind::Dxt5 {
            return &FORMAT_DXT5;
        }
        if prefs.alpha_format == 2 {
            return &FORMAT_DXT5;
        }
        return &FORMAT_DXT1;
    }
    if layout == 6 {
        if dest.is_field4_in_range() || dest.is_palettized() {
            if dest.kind == PixelFormatKind::Dxt1 {
                return &FORMAT_DXT1;
            }
            if dest.kind == PixelFormatKind::Dxt3 {
                return &FORMAT_DXT3;
            }
            if dest.kind == PixelFormatKind::Dxt5 {
                return &FORMAT_DXT5;
            }
            if prefs.alpha_format == 2 {
                return &FORMAT_DXT5;
            }
            return &FORMAT_DXT1;
        }
        if dest.bits_per_pixel == 16 {
            let dest_alpha = if dest.is_palettized() {
                dest.kind == PixelFormatKind::PaletteAlpha
            } else {
                dest.component_bits(component_kind::ALPHA) > 0
            };
            let dest_alpha = if dest.is_field4_in_range() { true } else { dest_alpha };
            let alpha_mode = prefs.alpha_format;
            let use_alpha = alpha_mode == 1 || alpha_mode == 2 || (alpha_mode != 0 && dest_alpha);
            if use_alpha {
                return &FORMAT_BGRA_4444;
            }
            return &FORMAT_BGR_565;
        }
    }
    &FORMAT_ARGB_32
}

// ---------------------------------------------------------------------------
// Mip-level conversion
// ---------------------------------------------------------------------------

/// Copies one same-format image into another and carries the palette
/// across (cloning it when the destination has none, assigning when it
/// has one). Returns false when the source has no palette.
fn copy_levels_with_palette(dest: &mut PixelData, source: &PixelData, first: u32, last: u32) -> bool {
    for face in 0..source.faces {
        for level in first..=last {
            let range = source.pixels_range(level, face);
            let data = source.pixels[range].to_vec();
            let dest_range = dest.pixels_range(level, face);
            dest.pixels[dest_range].copy_from_slice(&data);
        }
    }
    if source.palette.is_some() {
        dest.palette = source.palette.clone();
        true
    } else {
        false
    }
}

/// Converts the given mip level (or all levels when `mip` is -1) of
/// `source` into `dest`. The format-pair dispatch, the palette rules
/// and the early-out conditions follow the original exactly.
pub fn convert_mip_level(dest: &mut PixelData, source: &PixelData, mip: i32) -> bool {
    let source_format = source.format;
    let dest_format = dest.format;
    if source.width(0) != dest.width(0) || source.height(0) != dest.height(0) {
        return false;
    }
    let faces = source.faces;
    if faces != dest.faces {
        return false;
    }
    let (first_level, last_level);
    if mip == -1 {
        if source.mipmap_levels < dest.mipmap_levels {
            return false;
        }
        first_level = 0;
        last_level = dest.mipmap_levels - 1;
    } else {
        if (mip as u32) >= source.mipmap_levels || (mip as u32) >= dest.mipmap_levels {
            return false;
        }
        first_level = mip as u32;
        last_level = mip as u32;
    }

    if source_format == dest_format {
        for face in 0..faces {
            for level in first_level..=last_level {
                let range = source.pixels_range(level, face);
                let data = source.pixels[range].to_vec();
                let dest_range = dest.pixels_range(level, face);
                dest.pixels[dest_range].copy_from_slice(&data);
            }
        }
        if source.palette.is_some() {
            dest.palette = source.palette.clone();
        }
        return true;
    }

    let dest_kind = dest_format.format();
    let source_bpp = source_format.bits_per_pixel();
    let dest_bpp = dest_format.bits_per_pixel();
    let dest_bits = PixelFormatBitLayout::from_format(&dest_format);
    let source_bits = PixelFormatBitLayout::from_format(&source_format);
    if dest_kind == PixelFormatKind::Dxt1 || dest_kind == PixelFormatKind::Dxt3 || dest_kind == PixelFormatKind::Dxt5 {
        return false;
    }
    if dest_bpp == 24
        && (dest_bits.green_mask() != 0xff00 || (dest_bits.red_mask() != 0xff && dest_bits.red_mask() != 0xff0000))
    {
        return false;
    }

    let convert: PixelConvertFn;
    if source_format == FORMAT_PALETTE_4 {
        if source.palette.is_none() {
            return false;
        }
        if dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba {
            if dest_bpp == 24 {
                convert = convert_4bit_paletted_to_24bit;
            } else if dest_bpp == 32 {
                convert = expand_paletted_image;
            } else {
                return false;
            }
        } else {
            if dest_format != FORMAT_PALETTE_ALPHA_4 {
                return false;
            }
            if !copy_levels_with_palette(dest, source, first_level, last_level) {
                return false;
            }
            // The original forces the first palette entry's alpha to
            // 255 once per entry (the entry pointer is never advanced).
            if let Some(palette) = &mut dest.palette {
                let count = palette.entries.len();
                for _ in 0..count {
                    palette.entries[0][3] = 255;
                }
            }
            return true;
        }
    } else if source_format == FORMAT_PALETTE_ALPHA_4 {
        if source.palette.is_none() {
            return false;
        }
        if dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba {
            if dest_bpp == 24 {
                convert = convert_4bit_paletted_to_24bit;
            } else if dest_bpp == 32 {
                convert = convert_4bit_paletted_to_32bit;
            } else {
                return false;
            }
        } else {
            if dest_format != FORMAT_PALETTE_4 {
                return false;
            }
            if !copy_levels_with_palette(dest, source, first_level, last_level) {
                return false;
            }
            // Rebuilds the destination palette as a 16-entry palette
            // without alpha, sharing the source palette's entries.
            if let Some(palette) = &source.palette {
                dest.palette = Some(Palette::new(false, palette.entries.clone()));
            }
            return true;
        }
    } else if source_format == FORMAT_PALETTE_8 {
        if source.palette.is_none() {
            return false;
        }
        if dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba {
            if dest_bpp == 16 {
                convert = convert_palette_to_16bit;
            } else if dest_bpp == 24 {
                convert = convert_paletted_to_24bit;
            } else if dest_bpp == 32 {
                convert = convert_paletted_to_32bit_opaque_alpha;
            } else {
                return false;
            }
        } else {
            if dest_format != FORMAT_PALETTE_ALPHA_8 {
                return false;
            }
            if !copy_levels_with_palette(dest, source, first_level, last_level) {
                return false;
            }
            if let Some(palette) = &mut dest.palette {
                let count = palette.entries.len();
                for _ in 0..count {
                    palette.entries[0][3] = 255;
                }
            }
            return true;
        }
    } else if source_format == FORMAT_PALETTE_ALPHA_8 {
        if source.palette.is_none() {
            return false;
        }
        if dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba {
            if dest_bpp == 16 {
                convert = convert_paletted_to_16bit;
            } else if dest_bpp == 24 {
                convert = convert_paletted_to_24bit;
            } else if dest_bpp == 32 {
                convert = convert_palettized_to_format;
            } else {
                return false;
            }
        } else {
            if dest_format != FORMAT_PALETTE_8 {
                return false;
            }
            if !copy_levels_with_palette(dest, source, first_level, last_level) {
                return false;
            }
            if let Some(palette) = &source.palette {
                dest.palette = Some(Palette::new(false, palette.entries.clone()));
            }
            return true;
        }
    } else if source_format == FORMAT_RGB_888 {
        if !(dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba) {
            return false;
        }
        if dest_bpp == 16 {
            convert = convert_rgb_to_16bit;
        } else if dest_bpp == 24 {
            convert = convert_rgb_to_24bit;
        } else if dest_bpp == 32 {
            convert = convert_rgb_to_32bit;
        } else {
            return false;
        }
    } else if source_format == FORMAT_SOURCE_RGBA {
        if !(dest_kind == PixelFormatKind::Rgb || dest_kind == PixelFormatKind::Rgba) {
            return false;
        }
        if dest_bpp == 16 {
            convert = convert_rgba_to_packed;
        } else if dest_bpp == 24 {
            convert = convert_rgba_to_24bit;
        } else if dest_bpp == 32 {
            convert = convert_rgba_to_packed32;
        } else {
            return false;
        }
    } else if source_format == FORMAT_BUMP_16 {
        if !(dest_kind == PixelFormatKind::Bump || dest_kind == PixelFormatKind::BumpLuma) {
            return false;
        }
        if dest_bpp == 16 {
            convert = convert_bump_to_16bit;
        } else if dest_bpp == 32 {
            convert = convert_bump_to_32bit;
        } else {
            return false;
        }
    } else if source_format == FORMAT_BUMP_LUMA_32 {
        if !(dest_kind == PixelFormatKind::Bump || dest_kind == PixelFormatKind::BumpLuma) {
            return false;
        }
        if dest_bpp == 16 {
            convert = convert_rgba_to_packed16;
        } else if dest_bpp == 32 {
            convert = convert_bump_luma_to_32bit;
        } else {
            return false;
        }
    } else if source_format == FORMAT_RGBA_4444 && dest_format == FORMAT_BGRA_5551 {
        convert = convert_packed_channels_generic;
    } else if source_format == FORMAT_BGRA_5551 && dest_format == FORMAT_RGBA_4444 {
        // The reverse direction reaches the same generic packed
        // channel remap through a five-byte jump forwarder.
        convert = convert_packed_channels_generic;
    } else {
        if !(source_format.format() == PixelFormatKind::Rgb || source_format.format() == PixelFormatKind::Rgba) {
            return false;
        }
        if dest_format == FORMAT_SOURCE_RGBA {
            if source_bpp == 16 {
                if source_bits.alpha_mask() != 0 {
                    convert = convert_packed16_to_rgba;
                } else {
                    convert = convert_packed16_to_rgba_opaque;
                }
            } else if source_bpp == 24 {
                convert = convert_rgb_to_rgba;
            } else if source_bpp == 32 {
                if source_bits.alpha_mask() != 0 {
                    convert = convert_packed32_to_rgba;
                } else {
                    convert = convert_packed32_to_rgba_opaque;
                }
            } else {
                return false;
            }
        } else if dest_format == FORMAT_RGB_888 {
            if source_bpp == 16 {
                convert = convert_packed16_to_24bit;
            } else if source_bpp == 24 {
                convert = convert_rgb_to_24bit;
            } else if source_bpp == 32 {
                convert = convert_packed32_to_24bit;
            } else {
                return false;
            }
        } else {
            return false;
        }
    }

    for face in 0..faces {
        for level in first_level..=last_level {
            let source_range = source.pixels_range(level, face);
            let source_data = source.pixels[source_range].to_vec();
            let dest_range = dest.pixels_range(level, face);
            let size = dest.size_in_bytes(level);
            let dest_width = dest.width(level);
            let dest_height = dest.height(level);
            let (before, rest) = dest.pixels.split_at_mut(dest_range.start);
            let _ = before;
            let dest_slice = &mut rest[..size as usize];
            convert(
                dest_width,
                dest_height,
                size,
                dest_slice,
                source.palette.as_ref(),
                &dest_bits,
                &source_data,
                &source_bits,
            );
        }
    }
    true
}

// ---------------------------------------------------------------------------
// Bump-map conversion
// ---------------------------------------------------------------------------

/// Converts an image to a bump map. The first channel byte of each
/// source pixel is treated as a height value; the destination stores,
/// per pixel, the horizontal delta in byte 0 and the vertical delta in
/// byte 1 (with the edge rules of the original: the last column compares
/// against the previous pixel, the last row against the row above, and
/// the corner combines both). RGBA sources first fill bytes 2 and 3 of
/// each destination pixel from source bytes 3 and 0; 24-bit sources
/// fill them with 255 and source byte 0 when the target format is the
/// 32-bit bump-luma format.
pub fn convert_to_bump_map(source: &PixelData, target_format: &PixelFormat) -> Option<PixelData> {
    let levels = source.mipmap_levels;
    let mut width = source.width(0);
    let mut height = source.height(0);
    let (mut dest, dest_stride, source_stride);
    if source.format == FORMAT_SOURCE_RGBA {
        dest = PixelData::new(width, height, FORMAT_BUMP_LUMA_32, levels, 1);
        let mut out = 0usize;
        for level in 0..levels {
            let level_width = source.width(level);
            let level_height = source.height(level);
            let src_base = source.offsets[level as usize] as usize;
            let dst_base = dest.offsets[level as usize] as usize;
            for _y in 0..level_height {
                for _x in 0..level_width {
                    dest.pixels[dst_base + out + 2] = source.pixels[src_base + out + 3];
                    dest.pixels[dst_base + out + 3] = source.pixels[src_base + out];
                    out += 4;
                }
            }
            out = 0;
        }
        dest_stride = 4;
        source_stride = 4;
    } else if source.format == FORMAT_RGB_888 && *target_format == FORMAT_BUMP_LUMA_32 {
        dest = PixelData::new(width, height, FORMAT_BUMP_LUMA_32, levels, 1);
        let mut out = 0usize;
        let mut in_off = 0usize;
        for level in 0..levels {
            let level_width = source.width(level);
            let level_height = source.height(level);
            let src_base = source.offsets[level as usize] as usize;
            let dst_base = dest.offsets[level as usize] as usize;
            out = 0;
            in_off = 0;
            for _y in 0..level_height {
                for _x in 0..level_width {
                    dest.pixels[dst_base + out + 2] = 255;
                    dest.pixels[dst_base + out + 3] = source.pixels[src_base + in_off];
                    in_off += 3;
                    out += 4;
                }
            }
        }
        dest_stride = 4;
        source_stride = 3;
    } else if source.format == FORMAT_RGB_888 {
        dest = PixelData::new(width, height, FORMAT_BUMP_16, levels, 1);
        dest_stride = 2;
        source_stride = 3;
    } else {
        return None;
    }

    let dest_stride = dest_stride as usize;
    let source_stride = source_stride as usize;
    for level in 0..levels {
        let level_width = source.width(level);
        let level_height = source.height(level);
        width = level_width;
        height = level_height;
        let src_base = source.offsets[level as usize] as usize;
        let dst_base = dest.offsets[level as usize] as usize;
        let mut out = 0usize;
        let mut input = 0usize;
        let mut right = source_stride;
        let mut below = (width as usize) * source_stride;
        let row_width = width - 1;
        let row_height = height - 1;
        let mut y = 0u32;
        for _ in 0..row_height {
            y += 1;
            for _x in 0..row_width {
                let value = source.pixels[src_base + input] as u16;
                let delta = (source.pixels[src_base + below] as u16).wrapping_sub(value);
                dest.pixels[dst_base + out] = source.pixels[src_base + right].wrapping_sub(value as u8);
                dest.pixels[dst_base + out + 1] = delta as u8;
                out += dest_stride;
                input += source_stride;
                right += source_stride;
                below += source_stride;
            }
            if row_width != 0 {
                dest.pixels[dst_base + out] =
                    source.pixels[src_base + input].wrapping_sub(source.pixels[src_base + input - source_stride]);
            } else {
                dest.pixels[dst_base + out] = 0;
            }
            dest.pixels[dst_base + out + 1] =
                source.pixels[src_base + below].wrapping_sub(source.pixels[src_base + input]);
            input += source_stride;
            out += dest_stride;
            right += source_stride;
            below += source_stride;
        }
        below = input - ((row_width as usize) + 1) * source_stride;
        for _x in 0..row_width {
            let value = source.pixels[src_base + input] as u16;
            let delta = value.wrapping_sub(source.pixels[src_base + below] as u16);
            dest.pixels[dst_base + out] = source.pixels[src_base + right].wrapping_sub(value as u8);
            dest.pixels[dst_base + out + 1] = delta as u8;
            out += dest_stride;
            below += source_stride;
            input += source_stride;
            right += source_stride;
        }
        if row_width != 0 {
            dest.pixels[dst_base + out] =
                source.pixels[src_base + input].wrapping_sub(source.pixels[src_base + input - source_stride]);
            if y != 0 {
                dest.pixels[dst_base + out + 1] =
                    source.pixels[src_base + input].wrapping_sub(source.pixels[src_base + below]);
            } else {
                dest.pixels[dst_base + out + 1] = 0;
            }
        } else {
            dest.pixels[dst_base + out] = 0;
            if y != 0 {
                dest.pixels[dst_base + out + 1] =
                    source.pixels[src_base + input].wrapping_sub(source.pixels[src_base + below]);
            } else {
                dest.pixels[dst_base + out + 1] = 0;
            }
        }
    }
    Some(dest)
}

// ---------------------------------------------------------------------------
// The converter object: reader registry and file operations
// ---------------------------------------------------------------------------

/// Opens a file for reading by path. The converter calls this with the
/// standardized path, the read-only mode, and a 0x8000 buffer size,
/// matching the original file factory call.
pub type FileOpener = dyn Fn(&str) -> Option<Box<dyn BinaryStream>>;

/// The device image converter: owns the registered image readers (head
/// insertion, so the last registered is tried first) and provides the
/// file-reading and format-conversion operations.
pub struct DevImageConverter {
    pub readers: Vec<Box<dyn ImageReader>>,
}

impl DevImageConverter {
    /// Creates the converter and registers the BMP, TGA and DDS readers
    /// at the head of the reader list in that order, so the DDS reader
    /// ends up first, then TGA, then BMP.
    pub fn new() -> DevImageConverter {
        let mut converter = DevImageConverter { readers: Vec::new() };
        converter.add_image_reader(Box::new(BmpReader::new()));
        converter.add_image_reader(Box::new(TgaReader::new()));
        converter.add_image_reader(Box::new(DdsReader::new()));
        converter
    }

    /// Registers a reader at the head of the reader list.
    pub fn add_image_reader(&mut self, reader: Box<dyn ImageReader>) {
        self.readers.insert(0, reader);
    }

    /// Whether any registered reader can read the named file: the path
    /// is standardized, the extension is matched against each reader in
    /// list order, and the first matching reader's file is opened to
    /// test readability.
    pub fn can_read_file(&self, filename: &str, open_file: &FileOpener) -> bool {
        let standard = standardize_file_path(filename);
        let extension = file_extension(&standard);
        for reader in &self.readers {
            if reader.can_read_file(&extension) {
                match open_file(&standard) {
                    Some(stream) => return stream.is_valid(),
                    None => return false,
                }
            }
        }
        false
    }

    /// Reads image properties through the first reader that accepts
    /// the file extension. Returns false when no reader matches, when
    /// the file cannot be opened, or when the reader's header read
    /// fails (the loop continues to the next reader only after a failed
    /// header read on an opened file).
    pub fn read_file_with_reader(
        &mut self,
        path: &str,
        open_file: &FileOpener,
        properties: &mut ImageProperties,
    ) -> bool {
        let standard = standardize_file_path(path);
        let extension = file_extension(&standard);
        for reader in &mut self.readers {
            if reader.can_read_file(&extension) {
                match open_file(&standard) {
                    Some(mut stream) => {
                        if !stream.is_valid() {
                            return false;
                        }
                        if reader.read_header_properties(&mut *stream, properties) {
                            return true;
                        }
                    }
                    None => return false,
                }
            }
        }
        false
    }

    /// Reads a whole image file: readers are tried in list order; the
    /// first whose extension matches and whose read succeeds wins. A
    /// caller-supplied stream is used as-is when present.
    pub fn read_file(
        &mut self,
        filename: &str,
        dest: Option<PixelData>,
        supplied_stream: Option<Box<dyn BinaryStream>>,
        open_file: &FileOpener,
    ) -> Option<PixelData> {
        let standard = standardize_file_path(filename);
        let extension = file_extension(&standard);
        let mut supplied = supplied_stream;
        let mut dest = dest;
        for reader in &mut self.readers {
            if reader.can_read_file(&extension) {
                // A caller-supplied stream is reused for every reader
                // attempt (and is not closed on failure); a stream the
                // converter opened itself is closed when the attempt
                // ends, exactly as the original handles the two cases.
                let mut opened: Option<Box<dyn BinaryStream>> = None;
                let stream: &mut dyn BinaryStream = match &mut supplied {
                    Some(stream) => &mut **stream,
                    None => {
                        opened = match open_file(&standard) {
                            Some(stream) => Some(stream),
                            None => return None,
                        };
                        &mut **opened.as_mut().unwrap()
                    }
                };
                if !stream.is_valid() {
                    return None;
                }
                match reader.read_file(stream, dest.take()) {
                    Some(data) => return Some(data),
                    None => {
                        dest = None;
                    }
                }
            }
        }
        None
    }

    /// Converts `source` to the destination pixel format obtained
    /// from the platform destination-format dispatch (the converter's
    /// destination-format query, answered by select_platform_format):
    /// returns the source itself when the dispatched format equals
    /// the source format, None when the dispatch yields no format or
    /// the conversion is not supported, and otherwise a fresh image
    /// converted over all mip levels.
    pub fn convert_image_data(
        &self,
        platform: i32,
        prefs: &FormatPrefs,
        source: &PixelData,
        desired_format: &PixelFormat,
        overrides: &PlatformFormatOverrides,
    ) -> Option<PixelData> {
        let dest_format =
            self.select_platform_format(platform, prefs, &source.format, desired_format, overrides)?;
        if dest_format == source.format {
            return Some(source.clone());
        }
        if !can_convert_pixel_format(&source.format, &dest_format) {
            return None;
        }
        let mut dest = PixelData::new(
            source.width(0),
            source.height(0),
            dest_format,
            source.mipmap_levels,
            source.faces,
        );
        if convert_mip_level(&mut dest, source, -1) {
            Some(dest)
        } else {
            None
        }
    }

    /// Platform format dispatch: platform 0 applies the built-in rule
    /// (a desired format whose family is Palette/PaletteAlpha, or whose
    /// bit depth is 16, together with a mip flag of 4 in the
    /// preferences, selects the source RGBA format; otherwise the
    /// desired format itself); platforms 6, 4 and 5 delegate to the
    /// platform overrides in that order; anything else yields None.
    pub fn select_platform_format(
        &self,
        platform: i32,
        prefs: &FormatPrefs,
        source_format: &PixelFormat,
        desired_format: &PixelFormat,
        overrides: &PlatformFormatOverrides,
    ) -> Option<PixelFormat> {
        match platform {
            0 => {
                if ((desired_format.format() == PixelFormatKind::Palette
                    || desired_format.format() == PixelFormatKind::PaletteAlpha
                    || desired_format.bits_per_pixel == 16)
                    && prefs.preferred_pixel_layout == 4)
                {
                    return Some(FORMAT_SOURCE_RGBA);
                }
                Some(*desired_format)
            }
            6 => overrides.platform6.map(|f| f(prefs, source_format, desired_format)),
            4 => overrides.platform4.map(|f| f(prefs, source_format, desired_format)),
            5 => overrides.platform5.map(|f| f(prefs, source_format, desired_format)),
            _ => None,
        }
    }
}

/// Platform-specific destination-format overrides used by
/// select_platform_format for platforms 6, 4 and 5.
#[derive(Default)]
pub struct PlatformFormatOverrides {
    pub platform6: Option<fn(&FormatPrefs, &PixelFormat, &PixelFormat) -> PixelFormat>,
    pub platform4: Option<fn(&FormatPrefs, &PixelFormat, &PixelFormat) -> PixelFormat>,
    pub platform5: Option<fn(&FormatPrefs, &PixelFormat, &PixelFormat) -> PixelFormat>,
}

/// Whether the value is a power of two (zero is not).
pub fn is_power_of_2(value: u32) -> bool {
    if value == 0 {
        return false;
    }
    (value & (value - 1)) == 0
}

/// Hooks for the steps of the extended conversion that live outside
/// this translation unit: compressed-data expansion and full mipmap
/// generation.
pub struct ConversionHooks {
    pub expand_pixel_data: fn(&PixelData) -> Option<PixelData>,
    pub generate_mipmaps: fn(&PixelData, Option<&PixelData>) -> Option<PixelData>,
}

/// The extended conversion: expands compressed sources whose target
/// family differs, generates mipmaps when requested for power-of-two
/// RGB/RGBA/Bump/BumpLuma targets, converts to a bump map for bump
/// targets, then converts into the destination (reusing a supplied
/// destination when its format and mipmap state allow).
pub fn convert_image_data_extended(
    source: &PixelData,
    dest_format: &PixelFormat,
    dest: Option<PixelData>,
    with_mipmaps: bool,
    hooks: &ConversionHooks,
) -> Option<PixelData> {
    if !source.format.little_endian() || !dest_format.little_endian() {
        return None;
    }

    let expanded;
    let mut current: &PixelData = source;
    if source.format.is_compressed() && dest_format.format() != source.format.format() {
        expanded = (hooks.expand_pixel_data)(source)?;
        current = &expanded;
    }

    let mipmap_data;
    let mut mip_source: &PixelData = current;
    if with_mipmaps
        && current.mipmap_levels <= 1
        && is_power_of_2(current.width(0))
        && is_power_of_2(current.height(0))
        && (dest_format.format() == PixelFormatKind::Rgb
            || dest_format.format() == PixelFormatKind::Rgba
            || dest_format.format() == PixelFormatKind::Bump
            || dest_format.format() == PixelFormatKind::BumpLuma)
    {
        if let Some(generated) = (hooks.generate_mipmaps)(current, dest.as_ref()) {
            mipmap_data = generated;
            mip_source = &mipmap_data;
        }
    }

    if let Some(mut dest_data) = dest {
        if dest_data.format == *dest_format && (!with_mipmaps || dest_data.mipmap_levels > 1) {
            if std::ptr::eq(&dest_data, mip_source) {
                return Some(dest_data);
            }
            if convert_mip_level(&mut dest_data, mip_source, -1) {
                return Some(dest_data);
            }
            return None;
        }
    }

    let bump_data;
    let mut bump_source: &PixelData = mip_source;
    if dest_format.format() == PixelFormatKind::Bump || dest_format.format() == PixelFormatKind::BumpLuma {
        if let Some(bump) = convert_to_bump_map(mip_source, dest_format) {
            bump_data = bump;
            bump_source = &bump_data;
        }
    }

    let mut new_data = PixelData::new(
        bump_source.width(0),
        bump_source.height(0),
        *dest_format,
        bump_source.mipmap_levels,
        bump_source.faces,
    );
    if convert_mip_level(&mut new_data, bump_source, -1) {
        Some(new_data)
    } else {
        None
    }
}

/// Loads a multi-file mipmap chain: the first file's properties decide
/// the allocation; each subsequent file supplies one level's pixels.
pub fn load_mip_levels_from_files(
    converter: &mut DevImageConverter,
    file_names: &[&str],
    level_count: u32,
    current_object: Option<PixelData>,
    open_file: &FileOpener,
) -> Option<PixelData> {
    if file_names.is_empty() || file_names[0].is_empty() {
        return None;
    }
    let mut properties = ImageProperties::default();
    if !converter.read_file_with_reader(file_names[0], open_file, &mut properties) || properties.faces != 1 {
        return None;
    }
    let format = properties.format?;
    let mut dest = PixelData::new(properties.width, properties.height, format, level_count, 1);
    let mut current = current_object;
    for i in 0..level_count {
        if file_names[i as usize].is_empty() {
            return None;
        }
        let source = if i == 0 && current.is_some() {
            current.take().unwrap()
        } else {
            converter.read_file(file_names[i as usize], None, None, open_file)?
        };
        let dest_size = dest.size_in_bytes(i);
        if dest_size != source.size_in_bytes(0) {
            return None;
        }
        let source_range = source.pixels_range(0, 0);
        let data = source.pixels[source_range].to_vec();
        let dest_range = dest.pixels_range(i, 0);
        dest.pixels[dest_range].copy_from_slice(&data);
        if i == 0 && format.is_palettized() {
            dest.palette = source.palette.clone();
        }
    }
    Some(dest)
}

// ---------------------------------------------------------------------------
// Mipmap generation
// ---------------------------------------------------------------------------

/// Generates mip levels for an RGB or RGBA image by box-averaging the
/// preceding level (2x2 average in the general case, 1x2 or 2x1 at the
/// single-pixel edges), exactly as the original does. Returns None for
/// other formats. When the supplied destination is unusable (wrong
/// format, one level, or a face-count mismatch) a new image is
/// allocated.
pub fn generate_mipmaps(source: &PixelData, destination: Option<PixelData>) -> Option<PixelData> {
    let source_format = source.format;
    let format = if source_format.format() == PixelFormatKind::Rgb {
        FORMAT_RGB_888
    } else if source_format.format() == PixelFormatKind::Rgba {
        FORMAT_RGBA_32
    } else {
        return None;
    };

    let mut output = match destination {
        Some(dest)
            if dest.format == format && dest.mipmap_levels > 1 && dest.faces == source.faces =>
        {
            dest
        }
        _ => {
            let levels = full_mip_level_count(source.width(0), source.height(0));
            PixelData::new(source.width(0), source.height(0), format, levels, source.faces)
        }
    };

    if !std::ptr::eq(source, &output) && !convert_mip_level(&mut output, source, -1) {
        return None;
    }

    let levels = output.mipmap_levels;
    let channels: usize = if format == FORMAT_RGB_888 { 3 } else { 4 };
    for face in 0..source.faces {
        for level in 1..levels {
            let (width, height, prior_width, prior_height) = (
                output.width(level),
                output.height(level),
                output.width(level - 1),
                output.height(level - 1),
            );
            let src_offset = output.pixels_offset(level - 1, face);
            let dst_offset = output.pixels_offset(level, face);
            let src_data: Vec<u8> = {
                let range = src_offset..src_offset + output.size_in_bytes(level - 1) as usize;
                output.pixels[range].to_vec()
            };
            let row = (prior_width as usize) * channels;
            let mut src_pos = 0usize;
            let mut dst_pos = dst_offset;
            if prior_width == 1 {
                for _y in 0..height {
                    for c in 0..channels {
                        output.pixels[dst_pos] =
                            ((src_data[src_pos + c] as u32 + src_data[src_pos + channels + c] as u32) >> 1) as u8;
                        dst_pos += 1;
                    }
                    src_pos += channels * 2;
                }
            } else if prior_height == 1 {
                for _x in 0..width {
                    for c in 0..channels {
                        output.pixels[dst_pos] =
                            ((src_data[src_pos + c] as u32 + src_data[src_pos + channels + c] as u32) >> 1) as u8;
                        dst_pos += 1;
                    }
                    src_pos += channels * 2;
                }
            } else {
                for _y in 0..height {
                    for _x in 0..width {
                        for c in 0..channels {
                            output.pixels[dst_pos] = ((src_data[src_pos + c] as u32
                                + src_data[src_pos + channels + c] as u32
                                + src_data[src_pos + row + c] as u32
                                + src_data[src_pos + row + channels + c] as u32)
                                >> 2) as u8;
                            dst_pos += 1;
                        }
                        src_pos += channels * 2;
                    }
                    src_pos += row;
                }
            }
        }
    }
    Some(output)
}

fn full_mip_level_count(width: u32, height: u32) -> u32 {
    let mut levels = 1;
    let mut w = width.max(1);
    let mut h = height.max(1);
    while w > 1 || h > 1 {
        w = (w >> 1).max(1);
        h = (h >> 1).max(1);
        levels += 1;
    }
    levels
}

// ---------------------------------------------------------------------------
// DDS reader
// ---------------------------------------------------------------------------

/// Whether the bit depth is one of the supported depths (16, 24, 32).
/// The four mask arguments are accepted and ignored, as in the
/// original.
pub fn is_valid_bit_depth(
    _red_mask: u32,
    _green_mask: u32,
    _blue_mask: u32,
    _alpha_mask: u32,
    bits_per_pixel: u32,
) -> bool {
    bits_per_pixel == 16 || bits_per_pixel == 24 || bits_per_pixel == 32
}

/// Maps a 16-, 24- or 32-bit format to the canonical format for that
/// depth: 16-bit with an alpha channel and 32-bit map to the source
/// RGBA format; 16-bit without alpha and 24-bit map to the 24-bit RGB
/// format; anything else is returned unchanged.
pub fn normalize_pixel_format(format: PixelFormat) -> PixelFormat {
    match format.bits_per_pixel {
        16 => {
            if format.component_mask(component_kind::ALPHA) != 0 {
                return FORMAT_SOURCE_RGBA;
            }
            FORMAT_RGB_888
        }
        24 => FORMAT_RGB_888,
        32 => FORMAT_SOURCE_RGBA,
        _ => format,
    }
}

/// Expands one channel of a packed pixel through a bit layout using
/// bit replication (the DDS 16-bit path's expansion).
fn expand_channel_from_layout(value: u32, layout: &PixelFormatBitLayout, channel: usize) -> u8 {
    expand_channel_replicated(value, layout, channel)
}

/// DDS 32-bit level conversion: reads the level's bytes into the pixel
/// buffer, then, when the source and destination formats are equal,
/// expands each packed pixel in place into RGBA bytes (alpha forced to
/// 255 when the source has no alpha channel).
pub fn convert_dds_level_32(
    stream: &mut dyn BinaryStream,
    data: &mut PixelData,
    source: PixelFormat,
    dest: PixelFormat,
    level: u32,
    face: u32,
) {
    let offset = data.pixels_offset(level, face);
    let size = data.size_in_bytes(level) as usize;
    {
        let mut buffer = vec![0u8; size];
        let read = stream.read(&mut buffer);
        data.pixels[offset..offset + (read as usize).min(size)]
            .copy_from_slice(&buffer[..(read as usize).min(size)]);
    }
    let layout = PixelFormatBitLayout::from_format(&source);
    let width = data.width(level);
    let height = data.height(level);
    if source == dest {
        let count = (width * height) as usize;
        let mut expanded = vec![0u8; count * 4];
        for i in 0..count {
            let pixel = read_u32(&data.pixels[offset..], i);
            expanded[i * 4] = expand_channel_from_layout(pixel, &layout, 0);
            expanded[i * 4 + 1] = expand_channel_from_layout(pixel, &layout, 1);
            expanded[i * 4 + 2] = expand_channel_from_layout(pixel, &layout, 2);
            if source.component_bits(component_kind::ALPHA) != 0 {
                expanded[i * 4 + 3] = expand_channel_from_layout(pixel, &layout, 3);
            } else {
                expanded[i * 4 + 3] = 255;
            }
        }
        let writable = expanded.len().min(data.pixels.len() - offset);
        data.pixels[offset..offset + writable].copy_from_slice(&expanded[..writable]);
    }
}

/// DDS 24-bit level conversion: reads the level's bytes, then, when the
/// source format differs from the destination and the source red mask
/// is 0xff0000, swaps each pixel's byte order in place.
pub fn convert_dds_level_24(
    stream: &mut dyn BinaryStream,
    data: &mut PixelData,
    source: PixelFormat,
    dest: PixelFormat,
    level: u32,
    face: u32,
) {
    let offset = data.pixels_offset(level, face);
    let size = data.size_in_bytes(level) as usize;
    let mut buffer = vec![0u8; size];
    let read = stream.read(&mut buffer);
    let read = (read as usize).min(size);
    data.pixels[offset..offset + read].copy_from_slice(&buffer[..read]);
    let layout = PixelFormatBitLayout::from_format(&source);
    let width = data.width(level);
    let height = data.height(level);
    if source != dest && layout.masks[0] == 0xff0000 {
        for i in 0..(width * height) as usize {
            let base = offset + i * 3;
            data.pixels.swap(base, base + 2);
        }
    }
}

/// DDS 16-bit level conversion: reads the level in chunks of at most
/// 0x200 bytes and expands each 16-bit pixel through the source
/// layout, writing RGBA bytes when the destination is the 32-bit RGBA
/// format or RGB bytes when it is the 24-bit RGB format; any other
/// destination stops the conversion.
pub fn convert_dds_level_16(
    stream: &mut dyn BinaryStream,
    data: &mut PixelData,
    source: PixelFormat,
    dest: PixelFormat,
    level: u32,
    face: u32,
) {
    let layout = PixelFormatBitLayout::from_format(&source);
    let total = (data.height(level) * data.width(level) * 2) as usize;
    let offset = data.pixels_offset(level, face);
    let mut dest_pos = offset;
    let mut done = 0usize;
    while done < total {
        let mut chunk_bytes = 0x200usize;
        if total - done < 0x200 {
            chunk_bytes = total - done;
        }
        let mut buffer = vec![0u8; chunk_bytes];
        stream.read(&mut buffer);
        if dest == FORMAT_RGBA_32 {
            for i in 0..(chunk_bytes >> 1) {
                let pixel = read_u16(&buffer, i) as u32;
                data.pixels[dest_pos] = expand_channel_from_layout(pixel, &layout, 0);
                data.pixels[dest_pos + 1] = expand_channel_from_layout(pixel, &layout, 1);
                data.pixels[dest_pos + 2] = expand_channel_from_layout(pixel, &layout, 2);
                data.pixels[dest_pos + 3] = expand_channel_from_layout(pixel, &layout, 3);
                dest_pos += 4;
            }
        } else if dest == FORMAT_RGB_888 {
            for i in 0..(chunk_bytes >> 1) {
                let pixel = read_u16(&buffer, i) as u32;
                data.pixels[dest_pos] = expand_channel_from_layout(pixel, &layout, 0);
                data.pixels[dest_pos + 1] = expand_channel_from_layout(pixel, &layout, 1);
                data.pixels[dest_pos + 2] = expand_channel_from_layout(pixel, &layout, 2);
                dest_pos += 3;
            }
        } else {
            return;
        }
        done += chunk_bytes;
    }
}

/// The DDS image reader. Stores the most recent header's height, width,
/// mipmap level count, cubemap flag, pixel format, and the endian-swap
/// state the header read produced.
pub struct DdsReader {
    pub image_height: u32,
    pub image_width: u32,
    pub mipmap_levels: u32,
    pub cube_map: bool,
    pub format: PixelFormat,
    pub endian_swap: bool,
}

impl DdsReader {
    /// The reader starts with zeroed dimensions and the DXT1 format.
    pub fn new() -> DdsReader {
        DdsReader {
            image_height: 0,
            image_width: 0,
            mipmap_levels: 0,
            cube_map: false,
            format: FORMAT_DXT1,
            endian_swap: false,
        }
    }

    /// Parses and validates a DDS header: magic 0x20534444 (with an
    /// endian-swap retry), header size 124, flags containing 0x1007,
    /// no volume depth when the volume flag is set, the FourCC format
    /// table or the RGB mask path with bit-depth validation and format
    /// normalization, the caps rules, the cubemap all-faces rule, and
    /// the mipmap rule.
    pub fn read_header(
        &mut self,
        stream: &mut dyn BinaryStream,
        width: &mut u32,
        height: &mut u32,
        format: &mut PixelFormat,
        mipmap: &mut bool,
        faces: &mut u32,
    ) -> bool {
        let magic = stream.read_u32();
        if magic != 0x20534444 {
            let swapped = magic.swap_bytes();
            if swapped != 0x20534444 {
                return false;
            }
            stream.set_endian_swap(true);
            self.endian_swap = true;
        }

        let size = stream.read_u32();
        if size != 124 {
            return false;
        }

        let flags = stream.read_u32();
        if (flags & 0x1007) != 0x1007 {
            return false;
        }

        self.image_height = stream.read_u32();
        self.image_width = stream.read_u32();

        let _pitch = stream.read_u32();
        let depth = stream.read_u32();
        if (flags & 0x800000) != 0 && depth != 0 {
            return false;
        }

        let mipmap_count = stream.read_u32();
        stream.seek(44, SeekOrigin::Current);

        let _pf_size = stream.read_u32();
        let pf_flags = stream.read_u32();
        let four_cc = stream.read_u32();

        self.cube_map = false;

        if (pf_flags & 0x4) != 0 {
            let table_format = match four_cc {
                0x31545844 => FORMAT_DXT1,
                0x33545844 => FORMAT_DXT3,
                0x35545844 => FORMAT_DXT5,
                0x6f => FORMAT_R_HALF_16,
                0x70 => FORMAT_RG_HALF_32,
                0x71 => FORMAT_RGBA_64,
                0x72 => FORMAT_R_FLOAT_32,
                0x73 => FORMAT_RG_FLOAT_64,
                0x74 => FORMAT_RGBA_128,
                _ => return false,
            };
            self.format = table_format;
            *format = self.format;
            stream.seek(20, SeekOrigin::Current);
        } else if (pf_flags & 0x40) != 0 {
            let rgb_bit_count = stream.read_u32();
            let red_mask = stream.read_u32();
            let green_mask = stream.read_u32();
            let blue_mask = stream.read_u32();
            let mut alpha_mask = stream.read_u32();
            if (pf_flags & 0x1) == 0 {
                alpha_mask = 0;
            }
            if !is_valid_bit_depth(red_mask, green_mask, blue_mask, alpha_mask, rgb_bit_count) {
                return false;
            }
            let created = create_format_from_masks(
                rgb_bit_count as u8,
                red_mask,
                green_mask,
                blue_mask,
                alpha_mask,
            );
            self.format = created;
            *format = normalize_pixel_format(created);
        } else {
            return false;
        }

        let caps1 = stream.read_u32();
        if (caps1 & 0x8) == 0 && (caps1 & 0x401000) == 0 {
            return false;
        }

        let caps2 = stream.read_u32();
        if (caps2 & 0x200000) != 0 {
            return false;
        }
        if (caps2 & 0x200) != 0 {
            if (caps2 & 0x400) == 0
                || (caps2 & 0x800) == 0
                || (caps2 & 0x1000) == 0
                || (caps2 & 0x2000) == 0
                || (caps2 & 0x4000) == 0
                || (caps2 & 0x8000) == 0
            {
                return false;
            }
        }
        *faces = if (caps2 & 0x200) != 0 { 6 } else { 1 };

        stream.seek(12, SeekOrigin::Current);

        *width = self.image_width;
        *height = self.image_height;

        if (caps1 & 0x8) != 0 && (caps1 & 0x400000) != 0 && mipmap_count != 1 {
            *mipmap = true;
            self.mipmap_levels = mipmap_count;
        } else {
            *mipmap = false;
            self.mipmap_levels = 1;
        }

        true
    }

    /// Reads the pixel data for all faces and mip levels, converting
    /// through the 16/24/32-bit converters when the file format differs
    /// from the requested format. Cubemap faces are read in the
    /// original rotated order (face 0 last is stored first in the
    /// sequence 1, 2, 3, 4, 5, 0 by storage index).
    pub fn read_pixel_data(
        &mut self,
        stream: &mut dyn BinaryStream,
        dest: Option<PixelData>,
    ) -> Option<PixelData> {
        let mut width = 0u32;
        let mut height = 0u32;
        let mut requested = FORMAT_DXT1;
        let mut header_flag = false;
        let mut face_count = 0u32;
        if !self.read_header(stream, &mut width, &mut height, &mut requested, &mut header_flag, &mut face_count) {
            return None;
        }
        let mut data = match dest {
            Some(existing)
                if existing.widths[0] == self.image_width
                    && existing.heights[0] == self.image_height
                    && existing.format == requested
                    && existing.mipmap_levels == self.mipmap_levels
                    && existing.faces == face_count =>
            {
                existing
            }
            _ => PixelData::new(
                self.image_width,
                self.image_height,
                requested,
                self.mipmap_levels,
                face_count,
            ),
        };
        let mip_count = data.mipmap_levels;
        if requested == self.format {
            for face in 0..face_count {
                let face_index = face_index_rotation(face);
                for mip in 0..mip_count {
                    let offset = data.pixels_offset(mip, face_index);
                    let size = data.size_in_bytes(mip) as usize;
                    let mut buffer = vec![0u8; size];
                    let read = stream.read(&mut buffer);
                    let read = (read as usize).min(size);
                    data.pixels[offset..offset + read].copy_from_slice(&buffer[..read]);
                }
            }
        } else {
            for face in 0..face_count {
                let face_index = face_index_rotation(face);
                for mip in 0..mip_count {
                    match self.format.bits_per_pixel {
                        32 => convert_dds_level_32(stream, &mut data, self.format, requested, mip, face_index),
                        24 => convert_dds_level_24(stream, &mut data, self.format, requested, mip, face_index),
                        16 => convert_dds_level_16(stream, &mut data, self.format, requested, mip, face_index),
                        _ => {}
                    }
                }
            }
        }
        Some(data)
    }
}

/// The cubemap face storage rotation used by the DDS reader: read
/// faces 1..5 map to storage indices 1..5 in order, and the first read
/// face maps to storage index 0.
fn face_index_rotation(face: u32) -> u32 {
    match face.wrapping_sub(1) {
        0 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        _ => 0,
    }
}

impl ImageReader for DdsReader {
    fn can_read_file(&self, extension: &str) -> bool {
        extension_equals(extension, ".dds")
    }

    fn read_file(&mut self, stream: &mut dyn BinaryStream, dest: Option<PixelData>) -> Option<PixelData> {
        self.read_pixel_data(stream, dest)
    }

    fn read_header_properties(&mut self, stream: &mut dyn BinaryStream, properties: &mut ImageProperties) -> bool {
        let (mut width, mut height, mut mipmap, mut faces) = (0u32, 0u32, false, 0u32);
        let mut format = FORMAT_DXT1;
        if !self.read_header(stream, &mut width, &mut height, &mut format, &mut mipmap, &mut faces) {
            return false;
        }
        properties.width = width;
        properties.height = height;
        properties.format = Some(format);
        properties.mipmap = mipmap;
        properties.faces = faces;
        true
    }
}

// ---------------------------------------------------------------------------
// TGA reader (also home of the small per-row pixel converters)
// ---------------------------------------------------------------------------

/// Subtracts the colour-map origin byte from each of the image width's
/// bytes (the 8-bit paletted row converter without a palette).
pub fn convert_index_row_offset(origin: u8, width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..width as usize {
        dest[i] = src[i].wrapping_sub(origin);
    }
}

/// Subtracts the colour-map origin byte from each of width/2 bytes
/// (the 4-bit paletted row converter).
pub fn convert_packed_index_row_offset(origin: u8, width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..(width >> 1) as usize {
        dest[i] = src[i].wrapping_sub(origin);
    }
}

/// Expands a grayscale row: each source byte is written three times.
pub fn expand_gray_row(width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..width as usize {
        dest[i * 3] = src[i];
        dest[i * 3 + 1] = src[i];
        dest[i * 3 + 2] = src[i];
    }
}

/// Converts a row of RGB565 pixels to 24-bit RGB bytes by pure shifts
/// (red << 3, green << 2, blue << 3); full-scale channel values map to
/// 0xf8 / 0xfc, not 0xff.
pub fn convert_rgb565_row_to_rgb888(width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..width as usize {
        let lo = src[i * 2];
        let hi = src[i * 2 + 1];
        dest[i * 3] = (hi & 0x7c) << 1;
        dest[i * 3 + 1] = ((hi & 0x03) << 6) + ((lo & 0xe0) >> 2);
        dest[i * 3 + 2] = (lo & 0x1f) << 3;
    }
}

/// Converts a row of 16-bit palette indices to RGB bytes through the
/// palette (entries are 4 bytes apart; the index is the little-endian
/// 16-bit value minus the colour-map origin).
pub fn convert_paletted16_row_to_rgb(
    origin: u16,
    width: u16,
    palette: &[u8],
    src: &[u8],
    dest: &mut [u8],
) {
    for i in 0..width as usize {
        let index = ((src[i * 2 + 1] as u32) << 8).wrapping_sub(origin as u32) + src[i * 2] as u32;
        let entry = (index as usize) * 4;
        dest[i * 3] = palette[entry];
        dest[i * 3 + 1] = palette[entry + 1];
        dest[i * 3 + 2] = palette[entry + 2];
    }
}

/// Converts a row of 16-bit palette indices to RGBA bytes through the
/// palette.
pub fn convert_paletted16_row_to_rgba(
    origin: u16,
    width: u16,
    palette: &[u8],
    src: &[u8],
    dest: &mut [u8],
) {
    for i in 0..width as usize {
        let index = ((src[i * 2 + 1] as u32) << 8).wrapping_sub(origin as u32) + src[i * 2] as u32;
        let entry = (index as usize) * 4;
        dest[i * 4] = palette[entry];
        dest[i * 4 + 1] = palette[entry + 1];
        dest[i * 4 + 2] = palette[entry + 2];
        dest[i * 4 + 3] = palette[entry + 3];
    }
}

/// Swaps a 24-bit row's byte order (BGR to RGB).
pub fn swap_row_24(width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..width as usize {
        dest[i * 3] = src[i * 3 + 2];
        dest[i * 3 + 1] = src[i * 3 + 1];
        dest[i * 3 + 2] = src[i * 3];
    }
}

/// Swaps a 32-bit row's first and third bytes.
pub fn swap_row_32(width: u16, src: &[u8], dest: &mut [u8]) {
    for i in 0..width as usize {
        dest[i * 4] = src[i * 4 + 2];
        dest[i * 4 + 1] = src[i * 4 + 1];
        dest[i * 4 + 2] = src[i * 4];
        dest[i * 4 + 3] = src[i * 4 + 3];
    }
}

/// The row converter selected by the TGA header read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TgaRowConverter {
    PackedIndexOffset,
    IndexOffset,
    GrayToRgb,
    Paletted16ToRgb,
    Paletted16ToRgba,
    Rgb565ToRgb888,
    Swap24,
    Swap32,
}

/// The TGA image reader: holds the parsed header fields, the selected
/// row converter, the palette bytes and the row buffer.
pub struct TgaReader {
    pub id_length: u8,
    pub colour_map_type: u8,
    pub image_type: u8,
    pub colour_map_origin: u16,
    pub colour_map_length: u16,
    pub colour_map_depth: u8,
    pub x_origin: u16,
    pub y_origin: u16,
    pub image_width: u16,
    pub image_height: u16,
    pub bits_per_pixel: u8,
    pub image_descriptor: u8,
    /// Bytes per pixel code (bits per pixel class: 0, 1, 2, 3 or 4).
    pub bytes_per_pixel_code: u8,
    pub is_32_bit: bool,
    pub has_palette: bool,
    pub bottom_origin: bool,
    pub run_length_encoded: bool,
    pub format: PixelFormat,
    pub palette: Vec<u8>,
    pub row_buffer: Vec<u8>,
    pub row_buffer_capacity: u32,
    pub converter: Option<TgaRowConverter>,
    /// Pixels left in the current run-length packet; the packet state
    /// persists across rows, as the original streaming decoder keeps it.
    pub rle_packet_remaining: u32,
    /// Whether the current run-length packet repeats one pixel (true)
    /// or carries raw pixels (false).
    pub rle_packet_is_run: bool,
    /// The repeated pixel bytes of the current run packet.
    pub rle_packet_pixel: Vec<u8>,
}

impl TgaReader {
    /// All header fields start zeroed and the format starts at the
    /// 24-bit RGB format.
    pub fn new() -> TgaReader {
        TgaReader {
            id_length: 0,
            colour_map_type: 0,
            image_type: 0,
            colour_map_origin: 0,
            colour_map_length: 0,
            colour_map_depth: 0,
            x_origin: 0,
            y_origin: 0,
            image_width: 0,
            image_height: 0,
            bits_per_pixel: 0,
            image_descriptor: 0,
            bytes_per_pixel_code: 0,
            is_32_bit: false,
            has_palette: false,
            bottom_origin: false,
            run_length_encoded: false,
            format: FORMAT_RGB_888,
            palette: Vec::new(),
            row_buffer: Vec::new(),
            row_buffer_capacity: 0,
            converter: None,
            rle_packet_remaining: 0,
            rle_packet_is_run: false,
            rle_packet_pixel: Vec::new(),
        }
    }

    fn read_exact(&self, stream: &mut dyn BinaryStream, buffer: &mut [u8]) {
        let _ = self;
        stream.read(buffer);
    }

    /// Reads the TGA header from the start of the stream, selects the
    /// pixel format and row converter, and reports width, height,
    /// format, a zero byte-out and a flag of 1 through the outputs.
    pub fn read_header(
        &mut self,
        stream: &mut dyn BinaryStream,
        width: &mut u32,
        height: &mut u32,
        format: &mut PixelFormat,
        byte_out: &mut u8,
        flag: &mut u32,
    ) -> bool {
        stream.seek(0, SeekOrigin::Begin);
        *flag = 1;
        let mut byte = [0u8; 1];
        let mut word = [0u8; 2];
        self.read_exact(stream, &mut byte);
        self.id_length = byte[0];
        self.read_exact(stream, &mut byte);
        self.colour_map_type = byte[0];
        self.read_exact(stream, &mut byte);
        self.image_type = byte[0];
        self.read_exact(stream, &mut word);
        self.colour_map_origin = u16::from_le_bytes(word);
        self.read_exact(stream, &mut word);
        self.colour_map_length = u16::from_le_bytes(word);
        self.read_exact(stream, &mut byte);
        self.colour_map_depth = byte[0];
        self.read_exact(stream, &mut word);
        self.x_origin = u16::from_le_bytes(word);
        self.read_exact(stream, &mut word);
        self.y_origin = u16::from_le_bytes(word);
        self.read_exact(stream, &mut word);
        self.image_width = u16::from_le_bytes(word);
        self.read_exact(stream, &mut word);
        self.image_height = u16::from_le_bytes(word);
        self.read_exact(stream, &mut byte);
        self.bits_per_pixel = byte[0];
        self.read_exact(stream, &mut byte);
        self.image_descriptor = byte[0];

        if self.id_length != 0 {
            stream.seek(self.id_length as i32, SeekOrigin::Current);
        }
        self.bottom_origin = (!(self.image_descriptor >> 5) & 1) != 0;
        match self.image_type {
            1 => {
                self.has_palette = true;
                self.run_length_encoded = false;
            }
            2 | 3 => {
                self.run_length_encoded = false;
                self.has_palette = false;
            }
            9 => {
                self.has_palette = true;
                self.run_length_encoded = true;
            }
            10 | 11 => {
                self.run_length_encoded = true;
                self.has_palette = false;
            }
            _ => return false,
        }
        let has_palette = self.has_palette;
        let bits = if has_palette { self.colour_map_depth } else { self.bits_per_pixel };
        let is_32_bit = bits == 0x20;
        self.is_32_bit = is_32_bit;
        if has_palette {
            if self.colour_map_length == 0x10 {
                self.format = if is_32_bit { FORMAT_PALETTE_ALPHA_4 } else { FORMAT_PALETTE_4 };
            } else {
                self.format = if is_32_bit { FORMAT_PALETTE_ALPHA_8 } else { FORMAT_PALETTE_8 };
            }
        } else {
            self.format = if is_32_bit { FORMAT_RGBA_32 } else { FORMAT_RGB_888 };
        }
        match self.bits_per_pixel {
            4 => {
                self.bytes_per_pixel_code = 0;
                if has_palette {
                    self.converter = Some(TgaRowConverter::PackedIndexOffset);
                } else {
                    return false;
                }
            }
            8 => {
                self.bytes_per_pixel_code = 1;
                if has_palette {
                    self.converter = Some(TgaRowConverter::IndexOffset);
                } else {
                    self.converter = Some(TgaRowConverter::GrayToRgb);
                }
            }
            15 | 16 => {
                self.bytes_per_pixel_code = 2;
                if has_palette {
                    if is_32_bit {
                        self.converter = Some(TgaRowConverter::Paletted16ToRgba);
                    } else {
                        self.converter = Some(TgaRowConverter::Paletted16ToRgb);
                    }
                } else {
                    self.converter = Some(TgaRowConverter::Rgb565ToRgb888);
                }
            }
            24 => {
                self.bytes_per_pixel_code = 3;
                self.converter = Some(TgaRowConverter::Swap24);
            }
            32 => {
                self.bytes_per_pixel_code = 4;
                self.converter = Some(TgaRowConverter::Swap32);
            }
            _ => {}
        }
        *width = self.image_width as u32;
        *height = self.image_height as u32;
        *format = self.format;
        *byte_out = 0;
        true
    }

    /// Applies the selected row converter to one raw row.
    fn convert_row(&self, src: &[u8], dest: &mut [u8]) {
        match self.converter {
            Some(TgaRowConverter::PackedIndexOffset) => {
                convert_packed_index_row_offset(self.colour_map_origin as u8, self.image_width, src, dest)
            }
            Some(TgaRowConverter::IndexOffset) => {
                convert_index_row_offset(self.colour_map_origin as u8, self.image_width, src, dest)
            }
            Some(TgaRowConverter::GrayToRgb) => expand_gray_row(self.image_width, src, dest),
            Some(TgaRowConverter::Paletted16ToRgb) => {
                convert_paletted16_row_to_rgb(self.colour_map_origin, self.image_width, &self.palette, src, dest)
            }
            Some(TgaRowConverter::Paletted16ToRgba) => {
                convert_paletted16_row_to_rgba(self.colour_map_origin, self.image_width, &self.palette, src, dest)
            }
            Some(TgaRowConverter::Rgb565ToRgb888) => {
                convert_rgb565_row_to_rgb888(self.image_width, src, dest)
            }
            Some(TgaRowConverter::Swap24) => swap_row_24(self.image_width, src, dest),
            Some(TgaRowConverter::Swap32) => swap_row_32(self.image_width, src, dest),
            None => {}
        }
    }

    /// Reads the palette (colour map) from the stream into the
    /// reader's palette storage, expanding each raw entry to a 4-byte
    /// entry exactly as the original does per colour-map depth: depth
    /// 8 triples the gray byte with opaque alpha; depths 15 and 16
    /// expand the 5-5-5 packed entry with pure shifts and opaque
    /// alpha; depth 24 swaps the byte order with opaque alpha; depth
    /// 32 swaps the colour bytes and keeps the alpha byte. Any other
    /// depth reads nothing and leaves the palette untouched.
    fn read_palette(&mut self, stream: &mut dyn BinaryStream) {
        let count = self.colour_map_length as usize;
        match self.colour_map_depth {
            8 => {
                let mut raw = vec![0u8; count];
                stream.read(&mut raw);
                self.palette = vec![0u8; count * 4];
                for i in 0..count {
                    let value = raw[i];
                    self.palette[i * 4] = value;
                    self.palette[i * 4 + 1] = value;
                    self.palette[i * 4 + 2] = value;
                    self.palette[i * 4 + 3] = 0xff;
                }
            }
            15 | 16 => {
                let mut raw = vec![0u8; count * 2];
                stream.read(&mut raw);
                self.palette = vec![0u8; count * 4];
                for i in 0..count {
                    let low = raw[i * 2];
                    let high = raw[i * 2 + 1];
                    self.palette[i * 4] = (high & 0xfc) << 1;
                    self.palette[i * 4 + 1] = ((low >> 2) & 0x38) + (high << 6);
                    self.palette[i * 4 + 2] = low << 3;
                    self.palette[i * 4 + 3] = 0xff;
                }
            }
            24 => {
                let mut raw = vec![0u8; count * 3];
                stream.read(&mut raw);
                self.palette = vec![0u8; count * 4];
                for i in 0..count {
                    self.palette[i * 4] = raw[i * 3 + 2];
                    self.palette[i * 4 + 1] = raw[i * 3 + 1];
                    self.palette[i * 4 + 2] = raw[i * 3];
                    self.palette[i * 4 + 3] = 0xff;
                }
            }
            32 => {
                let mut raw = vec![0u8; count * 4];
                stream.read(&mut raw);
                self.palette = vec![0u8; count * 4];
                for i in 0..count {
                    self.palette[i * 4] = raw[i * 4 + 2];
                    self.palette[i * 4 + 1] = raw[i * 4 + 1];
                    self.palette[i * 4 + 2] = raw[i * 4];
                    self.palette[i * 4 + 3] = raw[i * 4 + 3];
                }
            }
            _ => {}
        }
    }

    /// Decodes one run-length-encoded row into the row buffer. The
    /// decoder is a streaming state machine: the pending packet (its
    /// remaining pixel count, its run/raw kind, and for a run packet
    /// the repeated pixel bytes) is kept in the reader, so a packet
    /// continues across rows exactly as in the original. Each call
    /// emits exactly one row of pixels. Packet arithmetic: a run
    /// header (high bit set) covers header - 0x7f pixels of the one
    /// pixel read when the packet starts; a raw header covers
    /// header + 1 pixels read straight into the row buffer.
    fn decode_rle_row(&mut self, stream: &mut dyn BinaryStream) {
        let pixel_size = self.bytes_per_pixel_code as usize;
        let width = self.image_width as usize;
        if width == 0 {
            return;
        }
        let mut produced = 0usize;
        while produced < width {
            if self.rle_packet_remaining == 0 {
                let mut header = [0u8; 1];
                stream.read(&mut header);
                let header = header[0];
                if (header & 0x80) != 0 {
                    self.rle_packet_remaining = (header - 0x7f) as u32;
                    self.rle_packet_is_run = true;
                    self.rle_packet_pixel = vec![0u8; pixel_size];
                    stream.read(&mut self.rle_packet_pixel);
                } else {
                    self.rle_packet_remaining = (header as u32) + 1;
                    self.rle_packet_is_run = false;
                }
            }
            let count = (self.rle_packet_remaining as usize).min(width - produced);
            if self.rle_packet_is_run {
                for i in 0..count {
                    let start = (produced + i) * pixel_size;
                    self.row_buffer[start..start + pixel_size]
                        .copy_from_slice(&self.rle_packet_pixel);
                }
            } else {
                let start = produced * pixel_size;
                stream.read(&mut self.row_buffer[start..start + count * pixel_size]);
            }
            self.rle_packet_remaining -= count as u32;
            produced += count;
        }
    }

    /// Reads a whole TGA image: header, palette (when a colour map is
    /// present), then one converted row per image row, honouring the
    /// bottom-origin row reversal.
    pub fn read_image(&mut self, stream: &mut dyn BinaryStream, image: Option<PixelData>) -> Option<PixelData> {
        let (mut width, mut height, mut byte_out, mut flag) = (0u32, 0u32, 0u8, 0u32);
        let mut header_format = FORMAT_RGB_888;
        if !self.read_header(stream, &mut width, &mut height, &mut header_format, &mut byte_out, &mut flag) {
            return None;
        }
        let mut count = (self.bytes_per_pixel_code as i32) * (self.image_width as i32);
        if self.bytes_per_pixel_code == 0 {
            if self.bits_per_pixel != 4 {
                return None;
            }
            count = (self.image_width as i32) >> 1;
        }
        if self.colour_map_type != 0 {
            if (self.colour_map_length as i32 + self.colour_map_origin as i32 + 1) as u32 >= 0x4000 {
                return None;
            }
            self.read_palette(stream);
        } else if self.has_palette {
            return None;
        }

        let mut result = match image {
            Some(existing)
                if existing.width(0) == self.image_width as u32
                    && existing.height(0) == self.image_height as u32
                    && existing.format == self.format =>
            {
                existing
            }
            _ => PixelData::new(self.image_width as u32, self.image_height as u32, self.format, 1, 1),
        };

        if (self.row_buffer_capacity as i32) < count {
            self.row_buffer_capacity = count as u32;
            self.row_buffer = vec![0u8; count as usize];
        }

        // Rows are written through the image's level-0 storage using
        // its row stride; a zero stride falls back to half the width.
        let image_width = result.width(0);
        let mut step = (result.pixel_stride as i32) * (image_width as i32);
        if step == 0 {
            step = (image_width >> 1) as i32;
        }
        let mut offset: i32 = 0;
        if self.bottom_origin {
            offset += ((self.image_height as i32) - 1) * step;
            step = -step;
        }
        let raw_row_len = count as usize;
        for _row in 0..self.image_height {
            if self.run_length_encoded {
                self.decode_rle_row(stream);
            } else {
                let mut raw = vec![0u8; raw_row_len];
                stream.read(&mut raw);
                self.row_buffer[..raw_row_len].copy_from_slice(&raw);
            }
            let src_row = self.row_buffer.clone();
            let dest_start = (result.offsets[0] as i32 + offset) as usize;
            let dest_row_len = result.size_in_bytes(0) as usize;
            let dest_end = (dest_start + dest_row_len).min(result.pixels.len());
            self.convert_row(&src_row, &mut result.pixels[dest_start..dest_end]);
            offset += step;
        }
        Some(result)
    }
}

impl ImageReader for TgaReader {
    fn can_read_file(&self, extension: &str) -> bool {
        extension_equals(extension, ".tga") || extension_equals(extension, ".targa")
    }

    fn read_file(&mut self, stream: &mut dyn BinaryStream, dest: Option<PixelData>) -> Option<PixelData> {
        self.read_image(stream, dest)
    }

    fn read_header_properties(&mut self, stream: &mut dyn BinaryStream, properties: &mut ImageProperties) -> bool {
        let (mut width, mut height, mut byte_out, mut flag) = (0u32, 0u32, 0u8, 0u32);
        let mut format = FORMAT_RGB_888;
        if !self.read_header(stream, &mut width, &mut height, &mut format, &mut byte_out, &mut flag) {
            return false;
        }
        properties.width = width;
        properties.height = height;
        properties.format = Some(format);
        properties.mipmap = false;
        properties.faces = 1;
        true
    }
}

// ---------------------------------------------------------------------------
// BMP reader
// ---------------------------------------------------------------------------

/// The BMP image reader. Its header state starts zeroed with the
/// 24-bit RGB format. (The reader's header and image read bodies live
/// in a different translation unit; only the extension predicate and
/// construction are part of this one.)
pub struct BmpReader {
    pub height: u32,
    pub width: u32,
    pub format: PixelFormat,
    pub unknown: u32,
    pub x: u32,
    pub y: u32,
    pub flag_a: bool,
    pub flag_b: bool,
}

impl BmpReader {
    pub fn new() -> BmpReader {
        BmpReader {
            height: 0,
            width: 0,
            format: FORMAT_RGB_888,
            unknown: 0,
            x: 0,
            y: 0,
            flag_a: false,
            flag_b: false,
        }
    }
}

impl ImageReader for BmpReader {
    fn can_read_file(&self, extension: &str) -> bool {
        // The original predicate is named as a negation but returns
        // true exactly when the extension is ".bmp".
        extension_equals(extension, ".bmp")
    }

    fn read_file(&mut self, _stream: &mut dyn BinaryStream, _dest: Option<PixelData>) -> Option<PixelData> {
        None
    }

    fn read_header_properties(
        &mut self,
        _stream: &mut dyn BinaryStream,
        _properties: &mut ImageProperties,
    ) -> bool {
        false
    }
}
