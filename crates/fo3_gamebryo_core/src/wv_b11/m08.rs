//! Follow/escort/eat/ambush data comparisons, global slot cleanup,
//! value clamping by setting flags, member cleanups, lazy object
//! creation with a heap guard, and variant accessors.

// ---- follow data: float first, then the optional field ----

pub trait FollowField {
    fn field_differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct FollowData<T: FollowField> {
    pub field: Option<T>,
    pub value: f32,
    pub is_follow: bool,
}

impl<T: FollowField> FollowData<T> {
    pub fn differs_from(&mut self, data: Option<&mut FollowData<T>>) -> bool {
        let other = match data {
            None => return true,
            Some(d) => {
                if !d.is_follow {
                    return true;
                }
                d
            }
        };
        if self.value != other.value {
            return true;
        }
        if let Some(field) = self.field.as_mut() {
            if field.field_differs(other.field.as_mut()) {
                return true;
            }
        } else if other.field.is_some() {
            return true;
        }
        false
    }
}

pub trait LocationField {
    fn location_differs(&mut self, other: Option<&mut Self>) -> bool;
}

pub struct LocationData<T: LocationField> {
    pub location: Option<T>,
    pub is_kind: bool,
}

impl<T: LocationField> LocationData<T> {
    pub fn differs_from(&mut self, data: Option<&mut LocationData<T>>) -> bool {
        let other = match data {
            None => return true,
            Some(d) => {
                if !d.is_kind {
                    return true;
                }
                d
            }
        };
        if let Some(location) = self.location.as_mut() {
            if location.location_differs(other.location.as_mut()) {
                return true;
            }
        } else if other.location.is_some() {
            return true;
        }
        false
    }
}

// ---- global slot cleanup: destroy each live slot, clear the flag ----

pub trait DestroySlot {
    fn destroy(&mut self, flag: i32);
}

pub fn cleanup_global_slots(
    slots: &mut [Option<Box<dyn DestroySlot>>; 137],
    flag: &mut u8,
) {
    let mut index = 0usize;
    loop {
        if let Some(slot) = slots[index].as_mut() {
            slot.destroy(1);
            slots[index] = None;
        }
        index += 1;
        if index >= 137 {
            break;
        }
    }
    *flag = 0;
}

// ---- setting clamp: bit 4 clamps to [0,100], else bit 3 to [one,10] ----

pub struct ClampSetting {
    pub fields: [i32; 17],
    pub flags: u32,
}

pub fn clamp_setting_value(setting: &ClampSetting, value: f32) -> f32 {
    let mut result = value;
    let flags = setting.flags;
    if ((flags >> 4) as u8) & 1 != 0 {
        let t = if result < 100.0 { result } else { 100.0 };
        result = if 0.0 > t { 0.0 } else { t };
        return result;
    }
    if ((flags >> 3) as u8) & 1 != 0 {
        let one = if ((flags >> 15) as u8) & 1 != 0 { 1.0 } else { 0.0 };
        let m = if result < 10.0 { result } else { 10.0 };
        result = if one > m { one } else { m };
    }
    result
}

// ---- five-member cleanup in field order, then the tail calls ----

pub trait DestroyMember {
    fn destroy(&mut self);
}

pub trait ReleaseItem {
    fn release(&mut self, flag: i32);
}

pub struct CleanupOwner {
    pub fields: [u32; 10],
    pub item: Option<Box<dyn ReleaseItem>>,
    pub first: Option<Box<dyn DestroyMember>>,
    pub second: Option<Box<dyn DestroyMember>>,
    pub third: Option<Box<dyn DestroyMember>>,
    pub field_38: u32,
    pub field_3c: u32,
}

impl CleanupOwner {
    pub fn cleanup(
        &mut self,
        free: &mut dyn FnMut(Box<dyn DestroyMember>),
        member_drain: &mut dyn FnMut(&mut CleanupOwner),
        self_destroy: &mut dyn FnMut(&mut CleanupOwner),
    ) {
        if let Some(mut first) = self.first.take() {
            first.destroy();
            free(first);
        }
        if let Some(mut second) = self.second.take() {
            second.destroy();
            free(second);
        }
        if let Some(mut third) = self.third.take() {
            third.destroy();
            free(third);
        }
        if let Some(item) = self.item.as_mut() {
            item.release(1);
        }
        member_drain(self);
        self_destroy(self);
    }
}

// ---- lazy list: create on first item, delete on null ----

pub trait ItemList {
    fn add_item(&mut self, item: u64, flags: i32);
}

pub struct LazyListOwner {
    pub fields: [i32; 11],
    pub list: Option<Box<dyn ItemList>>,
}

impl LazyListOwner {
    pub fn apply_item(
        &mut self,
        item: Option<u64>,
        create: &mut dyn FnMut() -> Box<dyn ItemList>,
    ) {
        match item {
            Some(item) => {
                if self.list.is_none() {
                    self.list = Some(create());
                }
                self.list.as_mut().unwrap().add_item(item, 0);
            }
            None => {
                self.list = None;
            }
        }
    }
}

// ---- replace the owned object with a copy of the cast source's ----

pub trait CopyObject {
    fn destroy(&mut self);
    fn copy_from(&mut self, source: &Self, flags: i32);
}

pub struct ReplaceOwner<T: CopyObject> {
    pub field_00: i32,
    pub object: Option<T>,
}

pub struct ReplaceSource<T: CopyObject> {
    pub object: Option<T>,
}

impl<T: CopyObject> ReplaceOwner<T> {
    pub fn replace_from(
        &mut self,
        source: Option<&ReplaceSource<T>>,
        create: &mut dyn FnMut() -> T,
        free: &mut dyn FnMut(T),
    ) {
        if let Some(source) = source {
            if let Some(mut old) = self.object.take() {
                old.destroy();
                free(old);
                self.object = None;
            }
            if let Some(source_object) = &source.object {
                let mut object = create();
                object.copy_from(source_object, 0);
                self.object = Some(object);
            }
        }
    }
}

// ---- replace with flags: same replace, then copy the source flags ----

pub struct FlaggedReplaceOwner<T: CopyObject> {
    pub table: u64,
    pub value: Option<T>,
    pub flags: i32,
}

pub struct FlaggedReplaceSource<T: CopyObject> {
    pub table: u64,
    pub value: Option<T>,
    pub flags: i32,
}

impl<T: CopyObject> FlaggedReplaceOwner<T> {
    pub fn replace_from(
        &mut self,
        source: Option<&FlaggedReplaceSource<T>>,
        create: &mut dyn FnMut() -> T,
        free: &mut dyn FnMut(T),
    ) {
        if let Some(source) = source {
            if let Some(mut old) = self.value.take() {
                old.destroy();
                free(old);
                self.value = None;
            }
            if let Some(source_value) = &source.value {
                let mut object = create();
                object.copy_from(source_value, 0);
                self.value = Some(object);
            }
            self.flags = source.flags;
        }
    }
}

// ---- value-only replace: copy the float first, then replace the child ----

pub struct ValueReplaceOwner<T: CopyObject> {
    pub field_00: u32,
    pub child: Option<T>,
    pub value: f32,
}

pub struct ValueReplaceSource<T: CopyObject> {
    pub child: Option<T>,
    pub value: f32,
}

impl<T: CopyObject> ValueReplaceOwner<T> {
    pub fn replace_from(
        &mut self,
        source: Option<&ValueReplaceSource<T>>,
        create: &mut dyn FnMut() -> T,
        free: &mut dyn FnMut(T),
    ) {
        if let Some(source) = source {
            self.value = source.value;
            if let Some(mut old) = self.child.take() {
                old.destroy();
                free(old);
                self.child = None;
            }
            if let Some(source_child) = &source.child {
                let mut child = create();
                child.copy_from(source_child, 0);
                self.child = Some(child);
            }
        }
    }
}

// ---- two sub-objects with the check/apply/recheck sequence ----

pub trait CheckSub {
    fn check(&mut self) -> bool;
    fn apply(&mut self);
    fn finish(&mut self);
}

pub struct DualCheckOwner {
    pub fields: [i32; 23],
    pub sub_5c: Box<dyn CheckSub>,
    pub sub_68: Box<dyn CheckSub>,
}

fn run_check_sequence(sub: &mut dyn CheckSub) {
    if sub.check() {
        sub.apply();
        if sub.check() {
            sub.finish();
        }
    }
}

impl DualCheckOwner {
    pub fn run(&mut self) {
        run_check_sequence(self.sub_5c.as_mut());
        run_check_sequence(self.sub_68.as_mut());
    }
}

// ---- lazy object with an assertion on the kind and a heap guard ----

pub trait ConstructibleObject {
    fn construct(&mut self);
}

pub struct LazyObjectOwner<T: ConstructibleObject> {
    pub fields: [i32; 8],
    pub kind: u8,
    pub byte_21: u8,
    pub word_22: u16,
    pub field_24: i32,
    pub object: Option<T>,
}

impl<T: ConstructibleObject> LazyObjectOwner<T> {
    pub fn get_or_create(
        &mut self,
        assert_kind: &mut dyn FnMut(&str, i32),
        allocate: &mut dyn FnMut() -> T,
    ) -> &mut T {
        if self.kind != 16 {
            assert_kind("kind", 0x600);
        }
        if self.object.is_none() {
            let mut created = allocate();
            created.construct();
            self.object = Some(created);
        }
        self.object.as_mut().unwrap()
    }
}

// ---- entry name: non-empty name wins, else the fallback field ----

pub struct EntryName {
    pub data: Option<String>,
    pub length: u16,
    pub capacity: u16,
}

impl EntryName {
    pub fn text<'a>(&'a self, empty: &'a str) -> &'a str {
        self.data.as_deref().unwrap_or(empty)
    }
}

pub struct NameEntry {
    pub fields: [i32; 7],
    pub name: EntryName,
    pub field_24: i32,
    pub field_28: i32,
    pub field_2c: i32,
    pub field_30: i32,
    pub field_34: i32,
    pub fallback: Option<String>,
}

pub fn entry_name<'a>(
    table: &'a [Option<&'a NameEntry>; 73],
    index: u32,
    empty: &'a str,
) -> Option<&'a str> {
    if index <= 72 {
        if let Some(entry) = table[index as usize] {
            if !entry.name.text(empty).is_empty() {
                return Some(entry.name.text(empty));
            }
            return entry.fallback.as_deref();
        }
    }
    None
}

// ---- variant copy through the typed accessors ----

#[derive(Clone, Copy)]
pub struct AccessorVariant {
    pub tag: u8,
    pub byte_01: u8,
    pub byte_02: u8,
    pub byte_03: u8,
    pub payload: u32,
    pub field_08: u32,
    pub field_0c: f32,
}

impl AccessorVariant {
    pub fn type_tag(&self) -> u8 {
        self.tag
    }
    pub fn set_type(&mut self, kind: u8) {
        if self.type_tag() != kind {
            self.tag = kind;
            match self.type_tag() {
                0 => self.payload = 0,
                1 => self.payload = 0,
                2 => self.payload = 0,
                _ => {}
            }
        }
    }
    pub fn get0(&self) -> u32 {
        if self.type_tag() == 0 {
            self.payload
        } else {
            0
        }
    }
    pub fn get1(&self) -> u32 {
        if self.type_tag() == 1 {
            self.payload
        } else {
            0
        }
    }
    pub fn get2(&self) -> u32 {
        if self.type_tag() == 2 {
            self.payload
        } else {
            0
        }
    }
    pub fn set0(&mut self, value: u32) {
        if self.type_tag() == 0 {
            self.payload = value;
        }
    }
    pub fn set1(&mut self, value: u32) {
        if self.type_tag() == 1 {
            self.payload = value;
        }
    }
    pub fn set2(&mut self, value: u32) {
        if self.type_tag() == 2 {
            self.payload = value;
        }
    }
    pub fn copy_via_accessors(&mut self, other: Option<&Self>) {
        if let Some(other) = other {
            self.set_type(other.type_tag());
            self.set0(other.get0());
            self.set1(other.get1());
            self.set2(other.get2());
            self.field_08 = other.field_08;
            self.field_0c = other.field_0c;
        }
    }
}

// ---- type/flag dependent actor test ----

pub trait TestChild {
    fn child_value(&mut self) -> i32;
}

pub trait TestActor {
    fn actor_value(&mut self) -> i32;
}

pub struct TypeFlagOwner {
    pub fields: [i32; 8],
    pub kind: i8,
    pub byte_21: u8,
    pub byte_22: u8,
    pub byte_23: u8,
    pub flags: u8,
    pub byte_25: u8,
    pub byte_26: u8,
    pub byte_27: u8,
    pub field_28: i32,
    pub child: Option<Box<dyn TestChild>>,
}

impl TypeFlagOwner {
    pub fn flag6(&self) -> bool {
        (self.flags >> 6) & 1 != 0
    }
    pub fn test_actor(&mut self, actor: &mut dyn TestActor) -> bool {
        match self.kind {
            6 | 13 => {
                let child_value = self.child.as_mut().map_or(0, |c| c.child_value());
                child_value != 6 || actor.actor_value() != 0
            }
            12 => {
                (!self.flag6()
                    && (self.child.is_none()
                        || self.child.as_mut().unwrap().child_value() != 6))
                    || actor.actor_value() != 0
            }
            _ => true,
        }
    }
}

// ---- edge points from the corner indices ----

pub struct MeshEdgePoints {
    pub fields: [u32; 11],
    pub points: Vec<[f32; 3]>,
    pub field_30: u32,
    pub field_34: u32,
    pub field_38: u32,
    pub values: Vec<u16>,
}

impl MeshEdgePoints {
    pub fn corner_indices(&self, triangle: u16, corner: i32) -> (u16, u16) {
        let row = triangle as usize * 8;
        (
            self.values[row + corner as usize],
            self.values[row + ((corner + 1) % 3) as usize],
        )
    }
    pub fn edge_points(&self, triangle: u16, corner: i32) -> ([f32; 3], [f32; 3]) {
        let (first, second) = self.corner_indices(triangle, corner);
        (
            self.points[first as usize],
            self.points[second as usize],
        )
    }
}

// ---- counted node writer for an owner with an embedded node list ----

pub trait EntryWriter {
    fn write_entry(&mut self, writer: &mut dyn ListWriter);
}

pub struct EntryNode {
    pub object: Option<Box<dyn EntryWriter>>,
    pub next: Option<Box<EntryNode>>,
}

pub trait ListWriter {
    fn write_block(&mut self, bytes: &[u8]) -> i32;
    fn write_value(&mut self, value: i32, zero: i32) -> i32;
    fn save_position(&mut self) -> u64;
    fn finish_count(&mut self, count: u32, saved: u64) -> i32;
}

pub struct EntryListOwner {
    pub field_00: i32,
    pub head: Option<Box<EntryNode>>,
    pub fields_08: [i32; 3],
    pub field_14: i32,
}

impl EntryListOwner {
    pub fn write_to(&mut self, writer: &mut dyn ListWriter) -> i32 {
        let mut block = [0u8; 12];
        for (i, field) in self.fields_08.iter().enumerate() {
            block[i * 4..i * 4 + 4].copy_from_slice(&field.to_ne_bytes());
        }
        writer.write_block(&block);
        writer.write_block(&self.field_14.to_ne_bytes());
        writer.write_value(self.field_00, 0);
        let mut count = 0u32;
        let saved = writer.save_position();
        let mut node = self.head.as_deref_mut();
        while let Some(current) = node {
            if let Some(object) = current.object.as_mut() {
                object.write_entry(writer);
                count += 1;
            }
            node = current.next.as_deref_mut();
        }
        writer.finish_count(count, saved)
    }
}

// ---- kind-gated float setter, creating the record on demand ----

pub struct FloatRecord {
    pub field_00: i32,
    pub value: f32,
    pub field_08: i32,
    pub field_0c: i32,
    pub byte_10: u8,
    pub byte_11: u8,
    pub word_12: u16,
    pub value_14: f32,
    pub field_18: i32,
    pub field_1c: i32,
}

pub struct FloatRecordOwner {
    pub fields: [i32; 8],
    pub kind: u8,
    pub byte_21: u8,
    pub word_22: u16,
    pub field_24: i32,
    pub record: Option<Box<FloatRecord>>,
}

impl FloatRecordOwner {
    pub fn set_float(&mut self, value: f32, create: &mut dyn FnMut() -> Box<FloatRecord>) {
        if self.kind == 15 || self.kind == 28 {
            if self.record.is_none() {
                self.record = Some(create());
            }
            self.record.as_mut().unwrap().value = value;
        }
    }
}

// ---- lazy attachment: create on first value, delete on null ----

pub trait Attachment {
    fn set_value(&mut self, value: u64);
}

pub struct AttachmentOwner<T: Attachment> {
    pub fields: [i32; 13],
    pub attachment: Option<T>,
}

impl<T: Attachment> AttachmentOwner<T> {
    pub fn apply_value(&mut self, value: Option<u64>, create: &mut dyn FnMut() -> T) {
        match value {
            Some(value) => {
                if self.attachment.is_none() {
                    self.attachment = Some(create());
                }
                self.attachment.as_mut().unwrap().set_value(value);
            }
            None => {
                self.attachment = None;
            }
        }
    }
}

// ---- gated fan-out to parts A, B and the virtual part C ----

pub trait GatedPart {
    fn handle(&mut self, arg: u64);
}

pub trait GatedVirtualPart {
    fn update(&mut self, arg: u64);
}

pub struct GatedFanOut {
    pub pad_00: [u8; 0x0c],
    pub id: i32,
    pub pad_10: [u8; 0x18],
    pub part_c: Option<Box<dyn GatedVirtualPart>>,
    pub part_a: Option<Box<dyn GatedPart>>,
    pub part_b: Option<Box<dyn GatedPart>>,
}

impl GatedFanOut {
    pub fn apply(&mut self, arg: u64, manager_accepts: &mut dyn FnMut(i32) -> bool) {
        let id = self.id;
        if manager_accepts(id) {
            if let Some(part) = self.part_a.as_mut() {
                part.handle(arg);
            }
            if let Some(part) = self.part_b.as_mut() {
                part.handle(arg);
            }
            if let Some(part) = self.part_c.as_mut() {
                part.update(arg);
            }
        }
    }
}

// ---- blend weight update through the controller ----

pub struct BlendController {
    pub fields: [i32; 15],
    pub weight: f32,
    pub field_40: i32,
    pub count_44: i32,
}

pub trait BlendLink {
    fn get_controller(&mut self, index: i32) -> Option<&mut BlendController>;
}

pub trait BlendManager {
    fn reset_owner(&mut self, owner: u64);
}

pub struct BlendOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub value_08: f32,
    pub value_0c: f32,
    pub value_10: f32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
    pub field_20: i32,
    pub field_24: i32,
    pub link: Option<Box<dyn BlendLink>>,
    pub manager: Option<Box<dyn BlendManager>>,
    pub owner_id: u64,
}

impl BlendOwner {
    pub fn update_blend(
        &mut self,
        input: f32,
        base_update: &mut dyn FnMut(&mut BlendOwner, f32) -> bool,
    ) -> bool {
        let result = base_update(self, input);
        if !result {
            if let Some(link) = self.link.as_mut() {
                let t = self.value_10 - self.value_08;
                if t >= 0.0 && t <= 1.0 {
                    let weight = 1.0 - t;
                    if let Some(ctrl) = link.get_controller(2) {
                        if ctrl.weight != weight {
                            ctrl.count_44 += 1;
                            ctrl.weight = weight;
                        }
                    }
                    return true;
                }
                if let Some(manager) = self.manager.as_mut() {
                    manager.reset_owner(self.owner_id);
                }
            }
        }
        result
    }
}

// ---- token conversion by input type ----

pub struct TokenRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub id: u32,
}

pub trait TokenRecordSource {
    fn record(&mut self) -> &mut TokenRecord;
    fn record_id(&mut self) -> u32;
    fn record_code(&mut self) -> u32;
}

pub struct Token {
    pub table: u32,
    pub field_04: u32,
    pub value: u32,
    pub kind: u32,
    pub field_10: u32,
}

impl Token {
    pub fn clear_tail(&mut self) {
        self.field_10 = 0;
    }
}

pub fn convert_token(
    result: Option<&mut Token>,
    input: Option<&Token>,
    source: &mut dyn TokenRecordSource,
    special_table: u32,
) {
    if let Some(result) = result {
        result.table = 0;
        if let Some(input) = input {
            let _record = source.record();
            let id = source.record_id();
            match input.kind {
                6 => {
                    if input.value == id {
                        result.table = special_table;
                        result.kind = 9;
                        result.value = source.record_id();
                        result.field_04 = 0;
                        result.clear_tail();
                    }
                }
                3 | 5 => {
                    if input.value == source.record_code() {
                        result.table = special_table;
                        result.kind = 6;
                        result.value = id;
                        result.field_04 = 0;
                        result.clear_tail();
                    }
                }
                _ => {}
            }
        }
    }
}

// ---- refcounted map find: assign through the smart-pointer seam ----

pub struct RefNode {
    pub next: Option<Box<RefNode>>,
    pub key: u16,
    pub word_06: u16,
    pub value: Option<u64>,
}

pub struct RefMap {
    pub field_04: i32,
    pub buckets: Vec<Option<RefNode>>,
}

impl RefMap {
    pub fn find(
        &self,
        key: u32,
        out: &mut Option<u64>,
        hash: &mut dyn FnMut(&RefMap, u32) -> usize,
        equals: &mut dyn FnMut(&RefMap, u32, u32) -> bool,
        assign: &mut dyn FnMut(&mut Option<u64>, Option<u64>),
    ) -> bool {
        let index = hash(self, key);
        let mut node = self.buckets[index].as_ref();
        while let Some(current) = node {
            if equals(self, key, current.key as u32) {
                assign(out, current.value);
                return true;
            }
            node = current.next.as_deref();
        }
        false
    }
}

// ---- presence-byte location load ----

pub trait LocationLoad {
    fn load(&mut self, file: &mut dyn crate::wv_b11::m04::ValueFile);
}

pub struct PresenceLoadOwner<T: LocationLoad> {
    pub field_00: i32,
    pub location: Option<T>,
}

impl<T: LocationLoad> PresenceLoadOwner<T> {
    pub fn load_from(
        &mut self,
        file: &mut dyn crate::wv_b11::m04::ValueFile,
        create: &mut dyn FnMut() -> T,
    ) {
        let mut present = 0u8;
        file.read_bytes(&mut present.to_ne_bytes());
        if present != 0 {
            let mut created = create();
            created.load(file);
            self.location = Some(created);
        }
    }
}
