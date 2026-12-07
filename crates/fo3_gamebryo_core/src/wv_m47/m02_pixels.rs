//! Pixel-format conversions and small geometry helpers.

/// Reverses the byte order inside each four-byte group.
pub fn swap_byte_quad_words(quads: &mut [[u8; 4]], mut count: u32) {
    if count == 0 {
        return;
    }
    let mut index = 0usize;
    loop {
        let quad = &mut quads[index];
        let t = quad[3];
        let c = quad[0];
        quad[0] = t;
        quad[3] = c;
        let t = quad[2];
        let c = quad[1];
        quad[1] = t;
        quad[2] = c;
        index += 1;
        count -= 1;
        if count == 0 {
            break;
        }
    }
}

/// One pixel-format component: its kind and its bit count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelComponent {
    pub kind: i32,
    pub bits: u8,
}

/// A pixel format description with four components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelFormat {
    pub components: [PixelComponent; 4],
    pub flags: u8,
    pub bits_per_pixel: u8,
}

impl PixelFormat {
    /// Computes the bit mask for one component kind, accumulating the
    /// shift over the components that come first.
    pub fn component_mask(&self, component: i32) -> u32 {
        let mut shift: u32 = 0;
        for i in 0..4 {
            if self.components[i].kind == component {
                let bits = self.components[i].bits;
                let mut mask: u32 = 0;
                let mut bit = bits.wrapping_sub(1);
                if bits == 0 {
                    return 0;
                }
                while bit != 0 {
                    mask += 1u32 << bit;
                    bit -= 1;
                }
                mask = (mask + 1) << shift;
                if self.flags & 1 != 0 {
                    return mask;
                }
                let mut bytes = mask.to_le_bytes();
                for byte_index in 0..2 {
                    bytes.swap(byte_index, 3 - byte_index);
                }
                let swapped = u32::from_le_bytes(bytes);
                return swapped >> (32 - self.bits_per_pixel);
            }
            shift += self.components[i].bits as u32;
        }
        0
    }
}

/// Channel extraction layout for one packed source format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BitPackLayout {
    pub mask0: u16,
    pub rshift0: u16,
    pub lshift0: u16,
    pub mask1: u16,
    pub rshift1: u16,
    pub lshift1: u16,
    pub mask2: u16,
    pub rshift2: u16,
    pub lshift2: u16,
}

/// Expands packed 16-bit pixels into bytes, three bytes per pixel.
pub fn unpack_pixels(
    count: u32,
    row_count: u32,
    dst: &mut [u8],
    src: &[u16],
    layout: &BitPackLayout,
) {
    let mut dst_index = 0usize;
    let mut src_index = 0usize;
    for _row in 0..row_count {
        for _x in 0..count {
            let pixel = src[src_index];
            dst[dst_index] = (((pixel & layout.mask0) >> layout.rshift0) << layout.lshift0) as u8;
            dst_index += 1;
            dst[dst_index] = (((pixel & layout.mask1) >> layout.rshift1) << layout.lshift1) as u8;
            dst_index += 1;
            dst[dst_index] = (((pixel & layout.mask2) >> layout.rshift2) << layout.lshift2) as u8;
            dst_index += 1;
            src_index += 1;
        }
    }
}

/// Four-channel variant of the packed expansion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FourChannelFormat {
    pub masks: [u16; 4],
    pub shift_right: [u16; 4],
    pub shift_left: [u16; 4],
}

pub fn convert_pixels_to_bytes(
    count: u32,
    rows: u32,
    dest: &mut [u8],
    src: &[u16],
    format: &FourChannelFormat,
) {
    if rows == 0 {
        return;
    }
    let mut dest_index = 0usize;
    let mut src_index = 0usize;
    for _row in 0..rows {
        for _col in 0..count {
            for channel in 0..4 {
                dest[dest_index] = (((src[src_index] & format.masks[channel])
                    >> format.shift_right[channel])
                    << format.shift_left[channel]) as u8;
                dest_index += 1;
            }
            src_index += 1;
        }
    }
}

/// Channel description with separate masks, right shifts and bit
/// counts used as left shifts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChannelSet {
    pub red_mask: u32,
    pub red_shift: u32,
    pub red_bits: u32,
    pub green_mask: u32,
    pub green_shift: u32,
    pub green_bits: u32,
    pub blue_mask: u32,
    pub blue_shift: u32,
    pub blue_bits: u32,
    pub alpha_mask: u32,
    pub alpha_shift: u32,
    pub alpha_bits: u32,
}

/// Expands 16-bit pixels into RGBA bytes with a constant alpha byte.
pub fn convert_u16_to_rgba_bytes(
    width: u32,
    height: u32,
    dest: &mut [u8],
    src: &[u16],
    channels: &ChannelSet,
) {
    let mut dest_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..height {
        for _x in 0..width {
            let pixel = src[src_index] as u32;
            src_index += 1;
            dest[dest_index] = (((pixel & channels.red_mask) >> channels.red_shift)
                << channels.red_bits) as u8;
            dest_index += 1;
            dest[dest_index] = (((pixel & channels.green_mask) >> channels.green_shift)
                << channels.green_bits) as u8;
            dest_index += 1;
            dest[dest_index] = (((pixel & channels.blue_mask) >> channels.blue_shift)
                << channels.blue_bits) as u8;
            dest_index += 1;
            dest[dest_index] = 0xff;
            dest_index += 1;
        }
    }
}

/// Expands 32-bit pixels into RGB bytes.
pub fn convert_u32_to_rgb_bytes(
    width: u32,
    height: u32,
    dest: &mut [u8],
    src: &[u32],
    channels: &ChannelSet,
) {
    let mut dest_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..height {
        for _x in 0..width {
            let pixel = src[src_index];
            src_index += 1;
            dest[dest_index] = (((pixel & channels.red_mask) >> channels.red_shift)
                << channels.red_bits) as u8;
            dest_index += 1;
            dest[dest_index] = (((pixel & channels.green_mask) >> channels.green_shift)
                << channels.green_bits) as u8;
            dest_index += 1;
            dest[dest_index] = (((pixel & channels.blue_mask) >> channels.blue_shift)
                << channels.blue_bits) as u8;
            dest_index += 1;
        }
    }
}

/// Expands 32-bit pixels into RGBA bytes with an all-ones alpha byte.
pub fn convert_packed_to_rgba(
    width: u32,
    height: u32,
    output: &mut [u8],
    source: &[u32],
    channels: &ChannelSet,
) {
    if height > 0 {
        let mut output_index = 0usize;
        let mut source_index = 0usize;
        let mut rows_remaining = height;
        loop {
            if width > 0 {
                let mut pixels_remaining = width;
                loop {
                    let pixel = source[source_index];
                    output[output_index] = (((pixel & channels.red_mask) >> channels.red_shift)
                        << channels.red_bits) as u8;
                    output_index += 1;
                    output[output_index] = (((pixel & channels.green_mask)
                        >> channels.green_shift)
                        << channels.green_bits) as u8;
                    output_index += 1;
                    output[output_index] = (((pixel & channels.blue_mask) >> channels.blue_shift)
                        << channels.blue_bits) as u8;
                    output_index += 1;
                    output[output_index] = 0xff;
                    output_index += 1;
                    source_index += 1;
                    pixels_remaining -= 1;
                    if pixels_remaining == 0 {
                        break;
                    }
                }
            }
            rows_remaining -= 1;
            if rows_remaining == 0 {
                break;
            }
        }
    }
}

/// Packs byte triples (with a skipped fourth byte) into 32-bit pixels
/// using the destination channel layout; the third source byte feeds
/// the alpha channel and no blue byte is consumed separately.
pub fn convert_bytes_to_packed_u32(
    width: u32,
    height: u32,
    dest: &mut [u32],
    dest_channels: &ChannelSet,
    src: &[u8],
) {
    let mut dest_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..height {
        for _x in 0..width {
            let red = src[src_index] as u32;
            src_index += 1;
            let green = src[src_index] as u32;
            src_index += 1;
            let alpha = src[src_index] as u32;
            src_index += 2;
            dest[dest_index] = (((red >> dest_channels.red_bits) << dest_channels.red_shift)
                & dest_channels.red_mask)
                | (((alpha >> dest_channels.alpha_bits) << dest_channels.alpha_shift)
                    & dest_channels.alpha_mask)
                | (((green >> dest_channels.green_bits) << dest_channels.green_shift)
                    & dest_channels.green_mask);
            dest_index += 1;
        }
    }
}

/// Format with per-channel right shifts, left shifts and masks for
/// packing into 16 bits; the blue channel uses the fourth entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pack16Format {
    pub right_shift0: u32,
    pub left_shift0: u32,
    pub mask0: u32,
    pub right_shift1: u32,
    pub left_shift1: u32,
    pub mask1: u32,
    pub right_shift3: u32,
    pub left_shift3: u32,
    pub mask3: u32,
}

/// Packs RGB byte quadruples (fourth byte skipped by the stride of the
/// walk) into 16-bit pixels.
pub fn convert_rgb_to_packed16(
    width: u32,
    height: u32,
    dest: &mut [u16],
    format: &Pack16Format,
    src: &[u8],
) {
    let mut dest_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..height {
        for _x in 0..width {
            let r = src[src_index] as u32;
            src_index += 1;
            let g = src[src_index] as u32;
            src_index += 1;
            let b = src[src_index] as u32;
            src_index += 2;
            dest[dest_index] = (((r >> format.right_shift0) << format.left_shift0 & format.mask0)
                | ((g >> format.right_shift1) << format.left_shift1 & format.mask1)
                | ((b >> format.right_shift3) << format.left_shift3 & format.mask3))
                as u16;
            dest_index += 1;
        }
    }
}

/// Layout for building a 32-bit pixel from two source bytes and an
/// all-ones third component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoByteLayout {
    pub shr0: u32,
    pub shl0: u32,
    pub mask0: u32,
    pub shr1: u32,
    pub shl1: u32,
    pub mask1: u32,
    pub shr2: u32,
    pub shl2: u32,
    pub mask2: u32,
}

pub fn convert_bytes_to_packed32(
    count: u32,
    rows: u32,
    dst: &mut [u32],
    layout: &TwoByteLayout,
    src: &[u8],
) {
    let mut dst_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..rows {
        for _x in 0..count {
            let b0 = src[src_index] as u32;
            src_index += 1;
            let b1 = src[src_index] as u32;
            src_index += 1;
            let mut r = ((b0 >> layout.shr0) << layout.shl0) & layout.mask0;
            r |= ((b1 >> layout.shr1) << layout.shl1) & layout.mask1;
            r |= ((0xffff_ffffu32 >> layout.shr2) << layout.shl2) & layout.mask2;
            dst[dst_index] = r;
            dst_index += 1;
        }
    }
}

/// Descriptor for the 16-bit variant of the two-byte packing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoByteDesc {
    pub mask0: u32,
    pub shift_from_b0: u32,
    pub shift_from_b0_out: u32,
    pub mask1: u32,
    pub shift_from_b1: u32,
    pub shift_from_b1_out: u32,
    pub mask2: u32,
    pub shift_ones: u32,
    pub shift_ones_out: u32,
}

pub fn convert_bytes_to_packed16_desc(
    count: u32,
    rows: u32,
    dst: &mut [u16],
    desc: &TwoByteDesc,
    src: &[u8],
) {
    let mut dst_index = 0usize;
    let mut src_index = 0usize;
    for _y in 0..rows {
        for _x in 0..count {
            let b0 = src[src_index] as u32;
            src_index += 1;
            let b1 = src[src_index] as u32;
            src_index += 1;
            let comp1 = (((b0 >> desc.shift_from_b0) as u8 as u32) << desc.shift_from_b0_out)
                & desc.mask0;
            let comp2 = (((b1 >> desc.shift_from_b1) as u8 as u32) << desc.shift_from_b1_out)
                & desc.mask1;
            let comp3 = ((0xffff_ffffu32 >> desc.shift_ones) << desc.shift_ones_out) & desc.mask2;
            dst[dst_index] = (comp1 | comp2 | comp3) as u16;
            dst_index += 1;
        }
    }
}

/// A three-component float vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// Adds a scaled copy of each source point into the destination.
pub fn add_scaled_points(dest: &mut [Vec3], scale: f32, src: &[Vec3], count: u32) {
    for i in 0..count as usize {
        dest[i].x += src[i].x * scale;
        dest[i].y += src[i].y * scale;
        dest[i].z += src[i].z * scale;
    }
}

/// Clamps the first three values of an array to at most one.
pub fn clamp_three_to_one(values: &mut [f32]) {
    if values[0] > 1.0f32 {
        values[0] = 1.0f32;
    }
    if values[1] > 1.0f32 {
        values[1] = 1.0f32;
    }
    if values[2] > 1.0f32 {
        values[2] = 1.0f32;
    }
}

/// A four-component colour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Colour {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Colour {
    pub fn add(&self, other: &Colour) -> Colour {
        Colour {
            r: self.r + other.r,
            g: self.g + other.g,
            b: self.b + other.b,
            a: self.a + other.a,
        }
    }
    pub fn subtract(&self, other: &Colour) -> Colour {
        Colour {
            r: self.r - other.r,
            g: self.g - other.g,
            b: self.b - other.b,
            a: self.a - other.a,
        }
    }
}

/// A four-component vector with a component setter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    pub fn set(&mut self, a: f32, b: f32, c: f32, d: f32) -> &mut Self {
        self.x = a;
        self.y = b;
        self.z = c;
        self.w = d;
        self
    }
    /// Writes the negated components into the output array.
    pub fn negate_to(&self, out: &mut [f32; 4]) {
        out[0] = -self.x;
        out[1] = -self.y;
        out[2] = -self.z;
        out[3] = -self.w;
    }
}

/// A plane built from three points: the stored normal is the cross
/// product of the two edges and the distance is its dot product with
/// the first point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlaneFromPoints {
    pub normal: Vec3,
    pub distance: f32,
}

impl PlaneFromPoints {
    pub fn build(&mut self, point0: &Vec3, point1: &Vec3, point2: &Vec3) -> &mut Self {
        let edge1 = Vec3 {
            x: point1.x - point0.x,
            y: point1.y - point0.y,
            z: point1.z - point0.z,
        };
        let edge2 = Vec3 {
            x: point2.x - point1.x,
            y: point2.y - point1.y,
            z: point2.z - point1.z,
        };
        self.normal = Vec3 {
            x: edge1.y * edge2.z - edge1.z * edge2.y,
            y: edge1.z * edge2.x - edge1.x * edge2.z,
            z: edge1.x * edge2.y - edge1.y * edge2.x,
        };
        self.distance =
            self.normal.x * point0.x + self.normal.y * point0.y + self.normal.z * point0.z;
        self
    }
}

/// An oriented box described by a centre, three axes and three
/// extents.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OrientedBox {
    pub center: Vec3,
    pub axis0: Vec3,
    pub axis1: Vec3,
    pub axis2: Vec3,
    pub extent0: f32,
    pub extent1: f32,
    pub extent2: f32,
}

fn clamp_axis(value: f32, extent: f32, squared_distance: &mut f32) -> f32 {
    let mut value = value;
    if value < -extent {
        let delta = value + extent;
        *squared_distance += delta * delta;
        value = -extent;
    } else if value > extent {
        let delta = value - extent;
        *squared_distance += delta * delta;
        value = extent;
    }
    value
}

/// Squared distance from a point to an oriented box, also writing the
/// closest point coordinates in box space.
pub fn squared_distance_to_oriented_box(
    point: &Vec3,
    bx: &OrientedBox,
    out: &mut [f32; 3],
) -> f32 {
    let mut squared_distance = 0.0f32;
    let diff = Vec3 {
        x: point.x - bx.center.x,
        y: point.y - bx.center.y,
        z: point.z - bx.center.z,
    };
    let closest0 = diff.x * bx.axis0.x + diff.y * bx.axis0.y + diff.z * bx.axis0.z;
    let closest0 = clamp_axis(closest0, bx.extent0, &mut squared_distance);
    let closest1 = diff.x * bx.axis1.x + diff.y * bx.axis1.y + diff.z * bx.axis1.z;
    let closest1 = clamp_axis(closest1, bx.extent1, &mut squared_distance);
    let closest2 = diff.x * bx.axis2.x + diff.y * bx.axis2.y + diff.z * bx.axis2.z;
    let closest2 = clamp_axis(closest2, bx.extent2, &mut squared_distance);
    out[0] = closest0;
    out[1] = closest1;
    out[2] = closest2;
    squared_distance
}

/// Clamps a point already in box space, accumulating squared distance.
pub fn clamp_point_to_box(bx: &OrientedBox, point: &mut Vec3, squared_distance: &mut f32) {
    point.x = clamp_axis(point.x, bx.extent0, squared_distance);
    point.y = clamp_axis(point.y, bx.extent1, squared_distance);
    point.z = clamp_axis(point.z, bx.extent2, squared_distance);
}

/// A segment defined by an origin and a direction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Segment {
    pub origin: Vec3,
    pub direction: Vec3,
}

/// Squared distance from a point to a segment, writing the clamped
/// segment parameter.
pub fn distance_squared_to_segment(point: &Vec3, segment: &Segment, t: &mut f32) -> f32 {
    let mut diff = Vec3 {
        x: point.x - segment.origin.x,
        y: point.y - segment.origin.y,
        z: point.z - segment.origin.z,
    };
    *t = segment.direction.x * diff.x + segment.direction.y * diff.y + segment.direction.z * diff.z;
    if *t <= 0.0f32 {
        *t = 0.0f32;
    } else {
        let a00 = segment.direction.x * segment.direction.x
            + segment.direction.y * segment.direction.y
            + segment.direction.z * segment.direction.z;
        if *t >= a00 {
            *t = 1.0f32;
            diff.x -= segment.direction.x;
            diff.y -= segment.direction.y;
            diff.z -= segment.direction.z;
        } else {
            *t /= a00;
            diff.x -= segment.direction.x * *t;
            diff.y -= segment.direction.y * *t;
            diff.z -= segment.direction.z * *t;
        }
    }
    diff.x * diff.x + diff.y * diff.y + diff.z * diff.z
}

/// Returns 1 when all six components of two arrays are equal.
pub fn six_floats_equal(p: &[f32; 6], q: &[f32; 6]) -> i32 {
    if !(p[0] != q[0] || p[1] != q[1] || p[2] != q[2] || p[3] != q[3] || p[4] != q[4] || p[5] != q[5])
    {
        return 1;
    }
    0
}

/// A transform with translation, rotation rows and per-axis scale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformParts {
    pub translate: Vec3,
    pub rotate_rows: [[f32; 3]; 3],
    pub scale: [f32; 3],
}

/// Equality over translation, every rotation entry and scale.
pub fn transforms_equal(a: &TransformParts, b: &TransformParts) -> bool {
    if !(a.translate.x == b.translate.x
        && a.translate.y == b.translate.y
        && a.translate.z == b.translate.z)
    {
        return false;
    }
    for i in 0..3 {
        let other_row = &b.rotate_rows[i];
        let row = &a.rotate_rows[i];
        if row[0] != other_row[0] || row[1] != other_row[1] || row[2] != other_row[2]
            || a.scale[i] != b.scale[i]
        {
            return false;
        }
    }
    true
}

/// Transforms points by a rotation-scale-translation description.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RsTransform {
    pub m00: f32,
    pub m01: f32,
    pub m02: f32,
    pub m10: f32,
    pub m11: f32,
    pub m12: f32,
    pub m20: f32,
    pub m21: f32,
    pub m22: f32,
    pub scale: f32,
    pub tx: f32,
    pub ty: f32,
    pub tz: f32,
}

pub fn transform_points_rs(input: &[Vec3], output: &mut [Vec3], transform: &RsTransform) {
    for (inp, out) in input.iter().zip(output.iter_mut()) {
        out.x = (transform.m00 * inp.x + inp.y * transform.m01 + inp.z * transform.m02)
            * transform.scale
            + transform.tx;
        out.y = (transform.m10 * inp.x + inp.y * transform.m11 + inp.z * transform.m12)
            * transform.scale
            + transform.ty;
        out.z = (transform.m20 * inp.x + inp.y * transform.m21 + inp.z * transform.m22)
            * transform.scale
            + transform.tz;
    }
}

/// Transforms points by a plain 3x3 matrix.
pub fn transform_points_matrix(input: &[Vec3], output: &mut [Vec3], matrix: &[[f32; 3]; 3]) {
    for (inp, out) in input.iter().zip(output.iter_mut()) {
        out.x = matrix[0][0] * inp.x + inp.y * matrix[0][1] + inp.z * matrix[0][2];
        out.y = matrix[1][0] * inp.x + inp.y * matrix[1][1] + inp.z * matrix[1][2];
        out.z = matrix[2][0] * inp.x + inp.y * matrix[2][1] + inp.z * matrix[2][2];
    }
}

/// Scales every row of a matrix by the first lane of a scalar vector.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowMatrix {
    pub rows: [[f32; 4]; 4],
}

impl RowMatrix {
    pub fn scale_rows(&mut self, scalar: &[f32; 4], matrix: &RowMatrix) -> [f32; 4] {
        let splat = scalar[0];
        for i in 0..4 {
            for lane in 0..4 {
                self.rows[i][lane] = splat * matrix.rows[i][lane];
            }
        }
        *scalar
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_cases() {
        let mut quads = [[1u8, 2, 3, 4], [5, 6, 7, 8]];
        swap_byte_quad_words(&mut quads, 2);
        assert_eq!(quads, [[4, 3, 2, 1], [8, 7, 6, 5]]);
        let format = PixelFormat {
            components: [
                PixelComponent { kind: 1, bits: 5 },
                PixelComponent { kind: 2, bits: 3 },
                PixelComponent { kind: 0, bits: 0 },
                PixelComponent { kind: 0, bits: 0 },
            ],
            flags: 1,
            bits_per_pixel: 8,
        };
        assert_eq!(format.component_mask(2), 0b111 << 5);
        assert_eq!(format.component_mask(9), 0);
        let layout = BitPackLayout {
            mask0: 0xf800,
            rshift0: 11,
            lshift0: 0,
            mask1: 0x07e0,
            rshift1: 5,
            lshift1: 0,
            mask2: 0x001f,
            rshift2: 0,
            lshift2: 0,
            ..Default::default()
        };
        let mut dst = [0u8; 3];
        unpack_pixels(1, 1, &mut dst, &[0xf800], &layout);
        assert_eq!(dst, [31, 0, 0]);
        let channels = ChannelSet {
            red_mask: 0xf800,
            red_shift: 11,
            red_bits: 3,
            green_mask: 0x07e0,
            green_shift: 5,
            green_bits: 2,
            blue_mask: 0x001f,
            blue_shift: 0,
            blue_bits: 3,
            alpha_mask: 0,
            alpha_shift: 0,
            alpha_bits: 0,
        };
        let mut rgba = [0u8; 4];
        convert_u16_to_rgba_bytes(1, 1, &mut rgba, &[0xffff], &channels);
        assert_eq!(rgba, [0xf8, 0xfc, 0xf8, 0xff]);
        let mut dest32 = [0u32; 1];
        convert_bytes_to_packed_u32(1, 1, &mut dest32, &channels, &[0xff, 0x00, 0x80, 0x11]);
        assert_eq!(dest32[0], ((0xff >> 3) << 11) & 0xf800 | ((0x00 >> 2) << 5) & 0x07e0);
    }

    #[test]
    fn geometry_cases() {
        let mut dest = [Vec3 { x: 1.0, y: 1.0, z: 1.0 }];
        add_scaled_points(&mut dest, 2.0, &[Vec3 { x: 1.0, y: 2.0, z: 3.0 }], 1);
        assert_eq!(dest[0].z, 7.0);
        let mut values = [2.0f32, 0.5, 1.5, 9.0];
        clamp_three_to_one(&mut values);
        assert_eq!(values, [1.0, 0.5, 1.0, 9.0]);
        let colour = Colour { r: 1.0, g: 2.0, b: 3.0, a: 4.0 }
            .subtract(&Colour { r: 0.5, g: 0.5, b: 0.5, a: 0.5 });
        assert_eq!(colour.b, 2.5);
        let mut plane = PlaneFromPoints::default();
        plane.build(
            &Vec3 { x: 0.0, y: 0.0, z: 0.0 },
            &Vec3 { x: 1.0, y: 0.0, z: 0.0 },
            &Vec3 { x: 1.0, y: 1.0, z: 0.0 },
        );
        assert_eq!(plane.normal.z, 1.0);
        let bx = OrientedBox {
            center: Vec3::default(),
            axis0: Vec3 { x: 1.0, y: 0.0, z: 0.0 },
            axis1: Vec3 { x: 0.0, y: 1.0, z: 0.0 },
            axis2: Vec3 { x: 0.0, y: 0.0, z: 1.0 },
            extent0: 1.0,
            extent1: 1.0,
            extent2: 1.0,
        };
        let mut out = [0.0f32; 3];
        let d = squared_distance_to_oriented_box(&Vec3 { x: 3.0, y: 0.0, z: 0.0 }, &bx, &mut out);
        assert_eq!(d, 4.0);
        assert_eq!(out[0], 1.0);
        let segment = Segment {
            origin: Vec3::default(),
            direction: Vec3 { x: 2.0, y: 0.0, z: 0.0 },
        };
        let mut t = 0.0f32;
        let dd = distance_squared_to_segment(&Vec3 { x: 1.0, y: 3.0, z: 0.0 }, &segment, &mut t);
        assert_eq!(dd, 9.0);
        assert_eq!(t, 0.5);
    }
}
