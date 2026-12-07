//! Constructors, initializers, getters, setters and field copies
//! whose element traces are complete.

/// Twelve float fields initialized to a fixed profile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProfileFloats {
    pub values: [f32; 12],
}

impl ProfileFloats {
    pub fn new_profile() -> Self {
        Self {
            values: [
                0.17, 0.0, 1.0, 0.6, 0.05, 1.4, 1.8, 0.1, 0.3, 0.3, 0.03, 0.1,
            ],
        }
    }
}

/// Range limiter fields initialized from fixed bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeLimiter {
    pub minimum: f32,
    pub maximum: f32,
    pub enabled: bool,
    pub factor: f32,
    pub scale_a: f32,
    pub scale_b: f32,
    pub exponent: f32,
}

impl RangeLimiter {
    pub fn new_limiter() -> Self {
        Self {
            minimum: -1_000_000.0,
            maximum: 1_000_000.0,
            enabled: true,
            factor: 0.8,
            scale_a: 1.0,
            scale_b: 1.0,
            exponent: 2.0,
        }
    }
}

/// Mixed float and integer fields zeroed except one float set to one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixedInit {
    pub float_at_8: f32,
    pub int_at_0: i32,
    pub float_at_c: f32,
    pub float_at_10: f32,
    pub float_at_14: f32,
    pub float_at_18: f32,
}

impl MixedInit {
    pub fn new_mixed() -> Self {
        let mut value = Self::default();
        value.float_at_8 = 0.0;
        value.int_at_0 = 0;
        value.float_at_c = 0.0;
        value.float_at_10 = 0.0;
        value.float_at_14 = 0.0;
        value.float_at_18 = 1.0;
        value
    }
}

/// Four integer fields with two fixed values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadInit {
    pub field_at_32: i32,
    pub field_at_31: i32,
    pub field_at_22: i32,
    pub field_at_07: i32,
}

impl QuadInit {
    pub fn new_quad() -> Self {
        Self {
            field_at_32: 0,
            field_at_31: 0,
            field_at_22: 3,
            field_at_07: 2,
        }
    }
}

/// Three integer fields zeroed by construction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TripleZero {
    pub field_at_08: i32,
    pub field_at_04: i32,
    pub field_at_00: i32,
}

impl TripleZero {
    pub fn new_triple_zero() -> Self {
        Self {
            field_at_08: 0,
            field_at_04: 0,
            field_at_00: 0,
        }
    }
}

/// Two counters and a fixed pass count and type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CounterInit {
    pub first: i32,
    pub second: i32,
    pub pass_count: i32,
    pub kind: i32,
}

impl CounterInit {
    pub fn new_counter() -> Self {
        Self {
            first: 0,
            second: 0,
            pass_count: 7,
            kind: 0x16,
        }
    }
}

/// Two counters and an enable flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnableInit {
    pub first: i32,
    pub second: i32,
    pub enabled: bool,
}

impl EnableInit {
    pub fn new_enable() -> Self {
        Self {
            first: 0,
            second: 0,
            enabled: true,
        }
    }
}

/// Five integer fields zeroed by construction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FiveZero {
    pub values: [i32; 5],
}

/// Two fields both initialized to eight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairEight {
    pub first: i32,
    pub second: i32,
}

impl PairEight {
    pub fn new_pair_eight() -> Self {
        let mut value = Self {
            first: 0,
            second: 0,
        };
        value.first = 8;
        value.second = 8;
        value
    }
}

/// A small record initialized with a mix of integers and floats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallRecordInit {
    pub field_at_00: u16,
    pub field_at_02: u16,
    pub field_at_04: f32,
    pub field_at_08: f32,
    pub field_at_0c: f32,
    pub field_at_10: f32,
    pub field_at_14: f32,
}

impl SmallRecordInit {
    pub fn init_record(&mut self) -> &mut Self {
        self.field_at_00 = 8;
        self.field_at_02 = 0xffff;
        self.field_at_04 = 0.0;
        self.field_at_08 = 0.01;
        self.field_at_0c = 0.001;
        self.field_at_10 = 0.01;
        self.field_at_14 = 0.001;
        self
    }
}

/// Ten fields reset to a default pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PoseReset {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: f32,
    pub g: f32,
    pub h: f32,
    pub i: i32,
    pub j: bool,
}

impl PoseReset {
    pub fn reset_pose(&mut self) {
        self.a = 0;
        self.b = 0;
        self.c = 0;
        self.d = 0;
        self.e = 0;
        self.f = 1.0;
        self.g = 0.0;
        self.h = 0.0;
        self.i = 0;
        self.j = false;
    }
}

/// A view whose two vectors start at the largest float value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaxView {
    pub a: [f32; 3],
    pub unknown: i32,
    pub c: i32,
    pub b: [f32; 3],
}

impl MaxView {
    pub fn new_max_view() -> Self {
        Self {
            a: [3.402_813_5e38; 3],
            unknown: 0,
            c: 0,
            b: [3.402_813_5e38; 3],
        }
    }
}

/// Eleven fields set by a member initializer list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberInitList {
    pub f00: i32,
    pub f90: i32,
    pub f92: i32,
    pub f94: i32,
    pub f96: i32,
    pub fa0: i32,
    pub fa2: i32,
    pub fa8: i32,
    pub fac: i32,
    pub fb0: i32,
    pub fb4: i32,
}

impl MemberInitList {
    pub fn new_member_init() -> Self {
        Self {
            f00: 2,
            f90: 0xb,
            f92: 1,
            f94: 0,
            f96: 0,
            fa0: 0xa,
            fa2: 1,
            fa8: 0xd,
            fac: 7,
            fb0: 7,
            fb4: 9,
        }
    }
}

/// A flags word initialized to all four low bits set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlagsInit {
    pub flags: u16,
}

impl FlagsInit {
    pub fn new_flags() -> Self {
        Self { flags: 0xf }
    }
}

/// A single integer field zeroed by construction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SingleZero {
    pub value: i32,
}

/// Two integer fields zeroed by a reset.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairZero {
    pub field44: i32,
    pub field48: i32,
}

impl PairZero {
    pub fn reset_fields(&mut self) -> &mut Self {
        self.field44 = 0;
        self.field48 = 0;
        self
    }
}

/// Copies eight floats from a source array by construction.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CopyEightFloats {
    pub values: [f32; 8],
}

impl CopyEightFloats {
    pub fn from_source(source: &[f32]) -> Self {
        let mut value = Self::default();
        for i in 0..8 {
            value.values[i] = source[i];
        }
        value
    }
}

/// Three floats scaled in place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalableTriple {
    pub values: [f32; 3],
}

impl ScalableTriple {
    pub fn scale_in_place(&mut self, scale: f32) {
        self.values[0] *= scale;
        self.values[1] *= scale;
        self.values[2] *= scale;
    }
}

/// Three floats with componentwise add-assign and subtract-assign.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TripleFloats {
    pub values: [f32; 3],
}

impl TripleFloats {
    pub fn add_assign_other(&mut self, other: &TripleFloats) -> &mut Self {
        self.values[0] = other.values[0] + self.values[0];
        self.values[1] = other.values[1] + self.values[1];
        self.values[2] = other.values[2] + self.values[2];
        self
    }
    pub fn subtract_assign_slice(&mut self, other: &[f32]) -> &mut Self {
        self.values[0] -= other[0];
        self.values[1] -= other[1];
        self.values[2] -= other[2];
        self
    }
}

/// Gradient endpoints: start, first delta, second start and second
/// delta are returned as a four-tuple of computed values.
pub fn gradient_endpoints(a: f32, b: f32, c: f32, d: f32) -> [f32; 4] {
    let e0 = a;
    let e4 = b - a;
    let e8 = c;
    let e12 = d - c;
    [e0, e4, e8, e12]
}

/// A field that maps the value three to zero and everything else to
/// three.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreeToggle {
    pub value: i32,
}

impl ThreeToggle {
    pub fn set_toggled(&mut self, value: i32) {
        self.value = if value != 3 { 3 } else { 0 };
    }
}

/// Second holder with the same three-toggle behaviour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreeToggleSecond {
    pub value: i32,
}

impl ThreeToggleSecond {
    pub fn set_toggled(&mut self, value: i32) {
        self.value = if value != 3 { 3 } else { 0 };
    }
}

/// Third holder with the same three-toggle behaviour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThreeToggleThird {
    pub value: i32,
}

impl ThreeToggleThird {
    pub fn set_toggled(&mut self, value: i32) {
        self.value = if value != 3 { 3 } else { 0 };
    }
}

/// A float field clamped between zero and one on assignment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClampedField {
    pub value: f32,
}

impl ClampedField {
    pub fn set_clamped(&mut self, value: f32) {
        self.value = value.max(0.0).min(1.0);
    }
}

/// Four float fields copied from a source only where the current
/// value is not minus one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ConditionalCopy {
    pub values: [f32; 4],
}

impl ConditionalCopy {
    pub fn copy_source_values(&mut self, source: &[f32]) {
        for i in 0..4 {
            if self.values[i] != -1.0f32 {
                self.values[i] = source[i];
            }
        }
    }
}

/// An index array holder: construction stores the array and its count
/// and fills the first array with minus one.
#[derive(Debug, Default)]
pub struct IndexArrayHolder<'a> {
    pub indices: &'a mut [i32],
    pub index_count: i32,
}

impl<'a> IndexArrayHolder<'a> {
    pub fn new(indices: &'a mut [i32], num_indices: i32) -> Self {
        for i in 0..num_indices as usize {
            indices[i] = -1;
        }
        Self {
            indices,
            index_count: num_indices,
        }
    }
}

/// Simple field getters and setters.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntField {
    pub value: i32,
}

impl IntField {
    pub fn get(&self) -> i32 {
        self.value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatField {
    pub value: f32,
}

impl FloatField {
    pub fn get(&self) -> f32 {
        self.value
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HandleField {
    pub handle: usize,
}

impl HandleField {
    pub fn get(&self) -> usize {
        self.handle
    }
}

/// A four-component value held by a holder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuadHolder {
    pub value: [f32; 4],
}

impl QuadHolder {
    pub fn get_value(&self) -> [f32; 4] {
        self.value
    }
}

/// A holder exposing a reference to its member.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberHolder {
    pub member: i32,
}

impl MemberHolder {
    pub fn get_member(&mut self) -> &mut i32 {
        &mut self.member
    }
}

/// A holder exposing a reference to its twentieth field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldTwentyHolder {
    pub field20: i32,
}

impl FieldTwentyHolder {
    pub fn get_field20(&mut self) -> &mut i32 {
        &mut self.field20
    }
}

/// A holder exposing a reference to its twelfth field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FieldTwelveHolder {
    pub field_at_0c: i32,
}

impl FieldTwelveHolder {
    pub fn get_field(&mut self) -> &mut i32 {
        &mut self.field_at_0c
    }
}

/// Reads an unsigned short field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ShortField {
    pub value: u16,
}

impl ShortField {
    pub fn get(&self) -> u16 {
        self.value
    }
}

/// Writes a byte field out through a pointer and returns the pointer.
pub fn write_byte_field(field: u8, out: &mut u8) -> &mut u8 {
    *out = field;
    out
}

/// Sets a flag byte to one.
pub fn set_flag_byte(flag: &mut u8) {
    *flag = 1;
}

/// Assigns a stored pointer and a zeroed point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerAndPoint {
    pub pointer: usize,
    pub point: [f32; 3],
}

impl PointerAndPoint {
    pub fn new_pointer_and_point(pointer: usize) -> Self {
        Self {
            pointer,
            point: [0.0; 3],
        }
    }
}

/// A pair of identifier and handle fields copied from another pair.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdentifiedPair {
    pub identifier: u32,
    pub handle: u32,
}

impl IdentifiedPair {
    pub fn assign(&mut self, other: &IdentifiedPair) -> &mut Self {
        self.identifier = other.identifier;
        self.handle = other.handle;
        self
    }
}

/// A map item receiving a key and a value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapItem<V> {
    pub key: u32,
    pub value: V,
}

impl<V> MapItem<V> {
    pub fn set(&mut self, key: u32, value: V) {
        self.key = key;
        self.value = value;
    }
}

/// Two integer fields set together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TwoInts {
    pub first: i32,
    pub third: i32,
}

impl TwoInts {
    pub fn set_values(&mut self, first: i32, third: i32) {
        self.first = first;
        self.third = third;
    }
}

/// Stores a referenced-object handle, replacing any previous one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceHolder {
    pub referenced: usize,
}

impl ReferenceHolder {
    pub fn set_referenced(&mut self, object: usize) {
        self.referenced = object;
    }
}

/// Stores a data handle only when one is supplied, otherwise clears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptionalDataHolder {
    pub data: usize,
}

impl OptionalDataHolder {
    pub fn set_data(&mut self, data: Option<usize>) {
        match data {
            Some(v) => self.data = v,
            None => self.data = 0,
        }
    }
}

/// A second referenced-object holder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReferenceHolderSecond {
    pub referenced: usize,
}

impl ReferenceHolderSecond {
    pub fn set_referenced(&mut self, object: usize) {
        self.referenced = object;
    }
}

/// Adds an increment to a float field from another field.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AccumulatingFields {
    pub field_at_14: f32,
    pub field_at_20: f32,
}

impl AccumulatingFields {
    pub fn add_to_second(&mut self, increment: f32) {
        self.field_at_20 = self.field_at_14 + increment;
    }
    pub fn fields_equal(&self) -> i32 {
        (self.field_at_14 == self.field_at_20) as i32
    }
}

/// Two integer fields compared for equality.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EqualFields {
    pub field_at_18: i32,
    pub field_at_14: i32,
}

impl EqualFields {
    pub fn fields_equal(&self) -> bool {
        self.field_at_18 == self.field_at_14
    }
}

/// A combined low/high word read as one 64-bit value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CombinedWord {
    pub low: u32,
    pub high: u32,
}

impl CombinedWord {
    pub fn combined(&self) -> u64 {
        (self.low as u64) | ((self.high as u64) << 32)
    }
}

/// Writes false to an output flag and returns the result unchanged.
pub fn passthrough_result<T>(out_flag: &mut bool, result: T) -> T {
    *out_flag = false;
    result
}

/// A range whose total is computed from a base and a table entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RangeTotal {
    pub base: i32,
    pub table: [i32; 8],
    pub index: i32,
}

impl RangeTotal {
    pub fn total(&self) -> i32 {
        self.base + self.table[(self.index - 1) as usize] - 0x80
    }
}

/// Six unsigned integers copied from a source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SixInts {
    pub values: [u32; 6],
}

impl SixInts {
    pub fn set_values(&mut self, values: &[u32]) {
        self.values.copy_from_slice(&values[..6]);
    }
}

/// Six signed integers copied from a source.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SixSignedInts {
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub f: i32,
    pub g: i32,
    pub h: i32,
}

impl SixSignedInts {
    pub fn copy_six(&mut self, source: &[i32]) {
        self.c = source[0];
        self.d = source[1];
        self.e = source[2];
        self.f = source[3];
        self.g = source[4];
        self.h = source[5];
    }
}

/// A state byte holding a scaled boolean.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScaledBoolByte {
    pub bytes: [u8; 0x117],
}

impl ScaledBoolByte {
    pub fn set_state(&mut self, value: i8) {
        self.bytes[0x116] = ((value != 0) as u8) * 0x38;
    }
}

/// A value whose getter also raises a ready byte.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RaisingGetter {
    pub value: usize,
    pub ready: u8,
}

impl RaisingGetter {
    pub fn get_value(&mut self) -> usize {
        self.ready = 1;
        self.value
    }
}

/// Two vector fields copied from two inputs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TwoVectorFields {
    pub field60: [f32; 4],
    pub field70: [f32; 4],
}

impl TwoVectorFields {
    pub fn copy_inputs(&mut self, input0: &[f32; 4], input1: &[f32; 4]) {
        self.field60 = *input0;
        self.field70 = *input1;
    }
}

/// Vector fields assembled from two arrays.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AssembledVectors {
    pub at_60: [f32; 4],
    pub at_10: [f32; 4],
    pub at_20: [f32; 4],
    pub at_30: [f32; 4],
    pub at_40: [f32; 4],
}

impl AssembledVectors {
    pub fn assemble(&mut self, arg0: &[[f32; 4]], arg1: &[[f32; 4]]) {
        self.at_60 = arg0[0];
        self.at_10 = arg1[0];
        self.at_20 = arg1[1];
        self.at_30 = arg1[2];
        self.at_40 = arg1[3];
    }
}

/// A target setup receiving three vectors and three scalars.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetSetup {
    pub vec80: [f32; 4],
    pub vec60: [f32; 4],
    pub vec70: [f32; 4],
    pub float90: f32,
    pub float94: f32,
    pub int9c: i32,
    pub float98: f32,
}

impl TargetSetup {
    pub fn setup(
        &mut self,
        f98: f32,
        f90: f32,
        f94: f32,
        i9c: i32,
        v80: &[f32; 4],
        v60: &[f32; 4],
        v70: &[f32; 4],
    ) {
        self.vec80 = *v80;
        self.vec60 = *v60;
        self.vec70 = *v70;
        self.float90 = f90;
        self.float94 = f94;
        self.int9c = i9c;
        self.float98 = f98;
    }
}

/// Fields assembled from scalars and two vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScalarVectorSetup {
    pub f84: f32,
    pub v60: [f32; 4],
    pub v70: [f32; 4],
    pub f88: f32,
    pub i80: i32,
}

impl ScalarVectorSetup {
    pub fn setup(&mut self, f1: f32, f2: f32, i1: i32, p1: &[f32; 4], p2: &[f32; 4]) {
        self.f84 = f1;
        self.v60 = *p2;
        self.v70 = *p1;
        self.f88 = f2;
        self.i80 = i1;
    }
}

/// A table entry reset to an empty state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TableEntry {
    pub filter_value: u32,
    pub key: i32,
}

pub fn reset_table_entry(table: &mut [TableEntry], index: i32) {
    table[index as usize] = TableEntry {
        filter_value: 0,
        key: 0x7fff_ffff,
    };
}

/// Three float fields zeroed together.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThreeFloatZero {
    pub at_0c: f32,
    pub at_14: f32,
    pub at_1c: f32,
}

impl ThreeFloatZero {
    pub fn zero_fields(&mut self) {
        self.at_0c = 0.0;
        self.at_14 = 0.0;
        self.at_1c = 0.0;
    }
}

/// Four integer fields zeroed together.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FourIntZero {
    pub values: [i32; 4],
}

impl FourIntZero {
    pub fn zero_fields(&mut self) {
        self.values = [0; 4];
    }
}

/// Selected fields copied from another instance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelectedCopy {
    pub at_00: [f32; 4],
    pub at_10: f32,
    pub at_14: f32,
    pub at_18: f32,
    pub at_1c: f32,
}

impl SelectedCopy {
    pub fn copy_from(&mut self, other: &SelectedCopy) {
        self.at_00 = other.at_00;
        self.at_10 = other.at_10;
        self.at_14 = other.at_14;
        self.at_18 = other.at_18;
        self.at_1c = other.at_1c;
    }
}

/// A base-initialized holder receiving one more field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BasePlusField {
    pub base_first: i32,
    pub base_second: i32,
    pub field_at_2c: i32,
}

impl BasePlusField {
    pub fn new_with_value(first: i32, second: i32, value: i32) -> Self {
        Self {
            base_first: first,
            base_second: second,
            field_at_2c: value,
        }
    }
}

/// A holder built from three vectors, three floats and an integer,
/// on a base tagged with the kind value five.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VecBundle {
    pub base_kind: i32,
    pub vec_a: [f32; 4],
    pub vec_b: [f32; 4],
    pub vec_c: [f32; 4],
    pub f90: f32,
    pub f94: f32,
    pub f98: f32,
    pub i9c: i32,
}

impl VecBundle {
    pub fn new_bundle(
        c: &[f32; 4],
        a: &[f32; 4],
        b: &[f32; 4],
        f1: f32,
        f2: f32,
        f3: f32,
        i1: i32,
    ) -> Self {
        Self {
            base_kind: 5,
            vec_a: *a,
            vec_b: *b,
            vec_c: *c,
            f90: f1,
            f94: f2,
            f98: f3,
            i9c: i1,
        }
    }
}

/// A holder on a base tagged 0x16 receiving a float and a fixed six.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TaggedFloat {
    pub base_tag: i32,
    pub field_at_3c: f32,
    pub field_at_40: i32,
}

impl TaggedFloat {
    pub fn new_tagged(value: f32) -> Self {
        Self {
            base_tag: 0x16,
            field_at_3c: value,
            field_at_40: 6,
        }
    }
}

/// Settings validation: five values must lie in the unit range and
/// seven more must be non-negative, checked in order.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionSettings {
    pub values: [f32; 12],
}

impl MotionSettings {
    pub fn is_valid(&self) -> bool {
        let mut result = true;
        for i in 0..5 {
            result = result && self.values[i] >= 0.0 && self.values[i] <= 1.0;
        }
        for i in 5..12 {
            result = result && self.values[i] >= 0.0;
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_cases() {
        assert_eq!(ProfileFloats::new_profile().values[0], 0.17);
        assert_eq!(RangeLimiter::new_limiter().exponent, 2.0);
        assert_eq!(MixedInit::new_mixed().float_at_18, 1.0);
        assert_eq!(QuadInit::new_quad().field_at_22, 3);
        assert_eq!(CounterInit::new_counter().pass_count, 7);
        assert_eq!(PairEight::new_pair_eight().second, 8);
        let mut record = SmallRecordInit {
            field_at_00: 0,
            field_at_02: 0,
            field_at_04: 0.0,
            field_at_08: 0.0,
            field_at_0c: 0.0,
            field_at_10: 0.0,
            field_at_14: 0.0,
        };
        record.init_record();
        assert_eq!(record.field_at_02, 0xffff);
        assert_eq!(MemberInitList::new_member_init().fb4, 9);
        assert_eq!(FlagsInit::new_flags().flags, 0xf);
        let mut pair = PairZero::default();
        pair.field44 = 5;
        pair.reset_fields();
        assert_eq!(pair.field44, 0);
        let copied = CopyEightFloats::from_source(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        assert_eq!(copied.values[7], 8.0);
        let mut triple = TripleFloats { values: [1.0, 2.0, 3.0] };
        triple.subtract_assign_slice(&[0.5, 0.5, 0.5]);
        assert_eq!(triple.values[0], 0.5);
        assert_eq!(gradient_endpoints(1.0, 4.0, 10.0, 7.0), [1.0, 3.0, 10.0, -3.0]);
        let mut toggle = ThreeToggle::default();
        toggle.set_toggled(3);
        assert_eq!(toggle.value, 0);
        toggle.set_toggled(9);
        assert_eq!(toggle.value, 3);
        let mut clamped = ClampedField::default();
        clamped.set_clamped(2.0);
        assert_eq!(clamped.value, 1.0);
        let mut conditional = ConditionalCopy { values: [-1.0, 2.0, -1.0, 4.0] };
        conditional.copy_source_values(&[9.0, 9.0, 9.0, 9.0]);
        assert_eq!(conditional.values, [-1.0, 9.0, -1.0, 9.0]);
        let mut indices = [7i32; 3];
        let holder = IndexArrayHolder::new(&mut indices, 3);
        assert_eq!(holder.indices, &[-1, -1, -1]);
        assert_eq!(IntField { value: 42 }.get(), 42);
        let mut out = 0u8;
        write_byte_field(9, &mut out);
        assert_eq!(out, 9);
        let mut pair = IdentifiedPair::default();
        pair.assign(&IdentifiedPair { identifier: 3, handle: 4 });
        assert_eq!(pair.handle, 4);
        let mut fields = AccumulatingFields {
            field_at_14: 1.5,
            field_at_20: 0.0,
        };
        fields.add_to_second(0.5);
        assert_eq!(fields.field_at_20, 2.0);
        assert_eq!(CombinedWord { low: 1, high: 2 }.combined(), 0x2_0000_0001);
        let mut flag = true;
        assert_eq!(passthrough_result(&mut flag, 77), 77);
        assert!(!flag);
        assert_eq!(
            RangeTotal {
                base: 0x100,
                table: [0, 0, 10, 0, 0, 0, 0, 0],
                index: 3,
            }
            .total(),
            0x100 + 10 - 0x80
        );
        let mut scaled = ScaledBoolByte { bytes: [0; 0x117] };
        scaled.set_state(1);
        assert_eq!(scaled.bytes[0x116], 0x38);
        scaled.set_state(0);
        assert_eq!(scaled.bytes[0x116], 0);
        let mut settings = MotionSettings { values: [0.5; 12] };
        assert!(settings.is_valid());
        settings.values[11] = -1.0;
        assert!(!settings.is_valid());
    }
}
