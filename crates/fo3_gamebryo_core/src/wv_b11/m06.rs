//! Float condition evaluation, list append/remove, header byte-swaps,
//! split constructors, sub-object writes, array resizes and delta
//! clamping.

// ---- float condition codes 0..5: the negated comparison ----

pub fn float_condition(condition: i32, left: f32, right: f32) -> bool {
    match condition {
        0 => {
            if left != right {
                return false;
            }
        }
        1 => {
            if left == right {
                return false;
            }
        }
        2 => {
            if left <= right {
                return false;
            }
        }
        3 => {
            if left < right {
                return false;
            }
        }
        4 => {
            if left >= right {
                return false;
            }
        }
        5 => {
            if left > right {
                return false;
            }
        }
        _ => {}
    }
    true
}

// ---- append to the global doubly linked list (arena model) ----

pub struct ListNode {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub value: i32,
}

pub struct GlobalList {
    pub nodes: Vec<ListNode>,
    pub tail: Option<usize>,
    pub head: Option<usize>,
    pub count: i32,
}

pub fn append_to_global_list(list: &mut GlobalList, value: i32) {
    if value == 0 {
        return;
    }
    let node_index = list.nodes.len();
    list.nodes.push(ListNode {
        prev: None,
        next: None,
        value: 0,
    });
    list.nodes[node_index].value = value;
    list.nodes[node_index].next = None;
    list.nodes[node_index].prev = list.tail;
    if let Some(tail) = list.tail {
        list.nodes[tail].next = Some(node_index);
        list.count += 1;
        list.tail = Some(node_index);
    } else {
        list.count += 1;
        list.head = Some(node_index);
        list.tail = Some(node_index);
    }
}

// ---- remove a key from the global list, walking prev links ----

pub struct KeyNode {
    pub next: Option<usize>,
    pub prev: Option<usize>,
    pub key: i32,
}

pub struct KeyList {
    pub nodes: Vec<KeyNode>,
    pub end: Option<usize>,
    pub count: i32,
}

pub fn remove_from_global_list(list: &mut KeyList, key: i32) {
    if key == 0 {
        return;
    }
    if list.count == 0 {
        return;
    }
    let mut it = list.end;
    let mut found = false;
    while let Some(index) = it {
        if found {
            break;
        }
        if list.nodes[index].key == key {
            // unlink the node (the list's erase step)
            let prev = list.nodes[index].prev;
            let next = list.nodes[index].next;
            if let Some(p) = prev {
                list.nodes[p].next = next;
            }
            if let Some(n) = next {
                list.nodes[n].prev = prev;
            }
            if list.end == Some(index) {
                list.end = prev;
            }
            list.count -= 1;
            found = true;
        } else {
            it = list.nodes[index].prev;
        }
    }
}

// ---- header byte-swap: the word first, then the six halfwords ----

pub struct SwapHeader {
    pub half_00: u16,
    pub half_02: u16,
    pub half_04: u16,
    pub half_06: u16,
    pub half_08: u16,
    pub half_0a: u16,
    pub word_0c: u32,
}

impl SwapHeader {
    pub fn byte_swap_all(&mut self) {
        self.word_0c = self.word_0c.swap_bytes();
        self.half_00 = self.half_00.swap_bytes();
        self.half_02 = self.half_02.swap_bytes();
        self.half_04 = self.half_04.swap_bytes();
        self.half_06 = self.half_06.swap_bytes();
        self.half_08 = self.half_08.swap_bytes();
        self.half_0a = self.half_0a.swap_bytes();
    }
}

// ---- split constructor: pair unpacked into two bytes ----

pub struct SplitRecord {
    pub value_04: f32,
    pub value_08: i32,
    pub value_0c: i32,
    pub byte_10: u8,
    pub byte_11: u8,
    pub value_14: f32,
    pub flag_18: bool,
    pub value_1c: i32,
}

impl SplitRecord {
    pub fn new(a: f32, b: i32, pair: u32, d: f32, e: bool, f: i32) -> Self {
        Self {
            value_04: a,
            value_08: b,
            value_0c: 0,
            byte_10: pair as u8,
            byte_11: (pair >> 8) as u8,
            value_14: d,
            flag_18: e,
            value_1c: f,
        }
    }
}

// ---- write two fields, then the sub-object's field or zero ----

pub struct SubField {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub field_0c: i32,
}

pub struct SubFieldOwner {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
    pub sub: Option<Box<SubField>>,
    pub field_10: i32,
}

impl SubFieldOwner {
    pub fn write_to(&self, writer: &mut dyn crate::wv_b11::m05::GlobalStream) {
        writer.write_block(&self.field_08.to_ne_bytes());
        writer.write_block(&self.field_10.to_ne_bytes());
        let mut value = 0i32;
        if let Some(sub) = &self.sub {
            value = sub.field_0c;
        }
        writer.write_form_id(&value.to_ne_bytes());
    }
}

// ---- copy a halfword array into a resized destination ----

pub struct HalfwordArray {
    pub data: Vec<u16>,
    pub size: u32,
    pub capacity: u32,
}

impl HalfwordArray {
    pub fn copy_into(&self, out: &mut HalfwordArray, resize: &mut dyn FnMut(&mut HalfwordArray, u32)) {
        resize(out, self.size);
        for i in 0..self.size as usize {
            out.data[i] = self.data[i];
        }
    }
}

// ---- clamp a negative delta against the actor's current value ----

pub trait ActorValues {
    fn modifier(&mut self, index: i32) -> f32;
    fn base(&mut self, index: i32) -> f32;
}

pub fn clamp_negative_delta(
    actor: &mut dyn ActorValues,
    index: i32,
    delta: f32,
    flag5: &mut dyn FnMut(i32) -> bool,
) -> f32 {
    let mut result = delta;
    if delta < 0.0 && flag5(index) {
        let current = actor.modifier(index) + actor.base(index);
        if current < -delta {
            result = -current;
        }
    }
    result
}

// ---- map iterator advance: read the node, then move to the next ----

pub struct IterNode {
    pub next: Option<Box<IterNode>>,
    pub key: u16,
    pub payload: [u8; 4],
}

pub struct IterTable {
    pub count: u32,
    pub buckets: Vec<Option<IterNode>>,
}

pub fn iterator_next<'a>(
    table: &'a IterTable,
    position: &mut Option<&'a IterNode>,
    key: &mut u16,
    value: &mut [u8; 4],
    bucket_of: &mut dyn FnMut(&IterTable, u16) -> usize,
) {
    let node = position.unwrap();
    *key = node.key;
    value.copy_from_slice(&node.payload);
    if let Some(next) = node.next.as_deref() {
        *position = Some(next);
        return;
    }
    let mut index = bucket_of(table, node.key) + 1;
    while index < table.count as usize {
        if let Some(next) = table.buckets[index].as_ref() {
            *position = Some(next);
            return;
        }
        index += 1;
    }
    *position = None;
}

// ---- lazy target create-or-clear with a record ----

pub trait TargetRecord {
    fn apply(&mut self, record: u64);
}

pub struct LazyTargetOwner<T: TargetRecord> {
    pub fields: [u32; 12],
    pub target: Option<T>,
}

impl<T: TargetRecord> LazyTargetOwner<T> {
    pub fn apply_or_clear(&mut self, record: Option<u64>, create: &mut dyn FnMut() -> T) {
        match record {
            Some(record) => {
                if self.target.is_none() {
                    self.target = Some(create());
                }
                self.target.as_mut().unwrap().apply(record);
            }
            None => {
                self.target = None;
            }
        }
    }
}

// ---- guarded actor query: form kind must be 0x15 ----

pub struct QueryForm {
    pub field_00: i32,
    pub byte_04: u8,
}

pub struct QueryRef {
    pub fields: [i32; 7],
    pub form: Option<Box<QueryForm>>,
}

pub trait QueryActor {
    fn query(&mut self, value: i32, owner: &QueryRef) -> bool;
}

pub fn guarded_actor_query(
    id: i32,
    value: i32,
    out: &mut bool,
    find_ref: &mut dyn FnMut(i32) -> Option<QueryRef>,
    find_actor: &mut dyn FnMut(&QueryRef) -> Option<Box<dyn QueryActor>>,
) -> bool {
    *out = false;
    let found = find_ref(id);
    let found = match found {
        None => return false,
        Some(r) => r,
    };
    match &found.form {
        Some(form) => {
            if form.byte_04 != 0x15 {
                return false;
            }
        }
        None => return false,
    }
    if let Some(mut actor) = find_actor(&found) {
        *out = actor.query(value, &found);
    }
    true
}

// ---- variant copy assignment with a type switch ----

#[derive(Clone, Copy)]
pub struct VariantValue {
    pub tag: u8,
    pub byte_01: u8,
    pub byte_02: u8,
    pub byte_03: u8,
    pub payload: u32,
    pub field_08: u32,
    pub field_0c: f32,
}

impl VariantValue {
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
    pub fn copy_from(&mut self, other: &Self) -> &mut Self {
        self.set_type(other.type_tag());
        self.field_08 = other.field_08;
        self.field_0c = other.field_0c;
        match self.tag {
            0 | 1 => self.payload = other.payload,
            2 => self.payload = other.payload,
            _ => {}
        }
        self
    }
}

// ---- edge lookup in a triangle strip ----

#[derive(Clone, Copy)]
pub struct TriangleInfo {
    pub vertices: [u16; 3],
    pub connections: [u16; 3],
    pub flags: u32,
}

#[derive(Clone, Copy)]
pub struct EdgeInfo {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
}

pub struct EdgeOwner {
    pub fields: [i32; 15],
    pub triangles: Vec<TriangleInfo>,
    pub field_40: i32,
    pub field_44: i32,
    pub field_48: i32,
    pub edges: Vec<EdgeInfo>,
}

impl EdgeOwner {
    pub fn edge_at(&self, triangle: u16, edge: u32) -> Option<&EdgeInfo> {
        if self.triangles[triangle as usize].flags & (1u32 << edge) != 0 {
            let index = self.triangles[triangle as usize].connections[edge as usize];
            if index != 0xffff {
                return Some(&self.edges[index as usize]);
            }
        }
        None
    }
}

// ---- endian fields: three halfwords and two words ----

pub struct EndianFields {
    pub field_00: i32,
    pub half_04: u16,
    pub first: u16,
    pub second: u16,
    pub third: u16,
    pub fourth: u32,
    pub fifth: u32,
}

impl EndianFields {
    pub fn byte_swap_all(&mut self) {
        self.first = self.first.swap_bytes();
        self.second = self.second.swap_bytes();
        self.third = self.third.swap_bytes();
        self.fourth = self.fourth.swap_bytes();
        self.fifth = self.fifth.swap_bytes();
    }
}

// ---- kind-gated detail value setter, creating the detail on demand ----

pub struct DetailValue {
    pub field_00: i32,
    pub field_04: i32,
    pub value: i32,
    pub field_0c: i32,
    pub field_10: i32,
    pub field_14: i32,
    pub field_18: i32,
    pub field_1c: i32,
}

pub struct DetailOwner {
    pub fields: [i32; 8],
    pub kind: u8,
    pub byte_21: u8,
    pub word_22: u16,
    pub field_24: i32,
    pub detail: Option<Box<DetailValue>>,
}

impl DetailOwner {
    pub fn set_detail_value(&mut self, value: i32, create: &mut dyn FnMut() -> Box<DetailValue>) {
        if self.kind == 15 || self.kind == 28 {
            if self.detail.is_none() {
                self.detail = Some(create());
            }
            self.detail.as_mut().unwrap().value = value;
        }
    }
}

// ---- magic-gated object creation and registration ----

pub trait MagicStream {
    fn read_magic(&mut self) -> u32;
}

pub trait CreatedObject {
    fn load(&mut self, stream: &mut dyn MagicStream);
}

pub fn create_on_magic(
    stream: Option<&mut dyn MagicStream>,
    create: &mut dyn FnMut() -> Box<dyn CreatedObject>,
    register: &mut dyn FnMut(Box<dyn CreatedObject>),
) {
    if let Some(stream) = stream {
        if stream.read_magic() == 0x4144_5443 {
            let mut created = create();
            created.load(stream);
            register(created);
        }
    }
}

// ---- smart record write: store the value, then assign the pointer ----

pub struct SmartDest<T> {
    pub field_04: u16,
    pub field_06: u16,
    pub ptr: Option<T>,
}

pub fn write_smart_record<T: Clone>(
    dest: &mut SmartDest<T>,
    value: u16,
    object: Option<T>,
    assign: &mut dyn FnMut(&mut Option<T>, Option<T>),
) {
    dest.field_04 = value;
    assign(&mut dest.ptr, object);
}

// ---- variant stream write with a type-dependent tail ----

pub trait VariantStream {
    fn write_block(&mut self, bytes: &[u8]);
    fn write_string(&mut self, text: &str, flag: i32);
}

pub struct VariantWrite {
    pub kind: u8,
    pub byte_01: i8,
    pub byte_02: i8,
    pub byte_03: i8,
    pub number: u32,
    pub text: String,
    pub field_08: u32,
    pub field_0c: u32,
}

impl VariantWrite {
    pub fn write_to(&self, stream: &mut dyn VariantStream) {
        stream.write_block(&self.kind.to_le_bytes());
        stream.write_block(&self.field_08.to_le_bytes());
        stream.write_block(&self.field_0c.to_le_bytes());
        match self.kind {
            0 | 1 => stream.write_string(&self.text, 0),
            2 => stream.write_block(&self.number.to_le_bytes()),
            _ => {}
        }
    }
}

// ---- stream of records: write the count header, read each record ----

pub trait RecordStream {
    fn write_block(&mut self, bytes: &[u8]);
    fn read_count(&mut self) -> u32;
}

pub trait StreamRecordLoad {
    fn load(&mut self, stream: &mut dyn RecordStream);
}

pub fn load_record_stream(
    stream: &mut dyn RecordStream,
    header_value: i32,
    create: &mut dyn FnMut() -> Box<dyn StreamRecordLoad>,
) {
    stream.write_block(&header_value.to_ne_bytes());
    let count = stream.read_count();
    for _ in 0..count {
        let mut record = create();
        record.load(stream);
    }
}

// ---- sub-object state dispatch: 0 uses the second call, 3 the argument ----

pub trait StateSub {
    fn state(&mut self) -> i32;
    fn value(&mut self) -> i32;
}

pub trait StateArg {
    fn evaluate(&mut self) -> i32;
}

pub struct StateOwner {
    pub fields: [i32; 11],
    pub sub: Option<Box<dyn StateSub>>,
}

impl StateOwner {
    pub fn dispatch(&mut self, arg: &mut dyn StateArg) -> i32 {
        let mut result = 0i32;
        if let Some(sub) = self.sub.as_mut() {
            let state = sub.state();
            if state != 0 {
                if state == 3 {
                    result = arg.evaluate();
                }
            } else {
                result = sub.value();
            }
        }
        result
    }
}

// ---- capped variadic copy into the owner's value array ----

pub struct VariadicOwner {
    pub fields: [i32; 38],
    pub count_at_98: i32,
    pub values: [i32; 10],
}

pub fn copy_variadic(owner: &mut VariadicOwner, count: i32, args: &[i32]) {
    let mut capped = count;
    if capped >= 10 {
        capped = 10;
    }
    owner.count_at_98 = capped;
    for i in 0..owner.count_at_98 as usize {
        owner.values[i] = args[i];
    }
}

// ---- node splice drain: repeatedly pull the next node into this one ----

pub trait SpliceItem {
    fn release(&mut self);
}

pub trait SpliceNodeOps {
    fn is_empty(&mut self) -> bool;
    fn destroy_self(&mut self);
}

pub struct SpliceNode<T: SpliceItem> {
    pub item: Option<T>,
    pub next: Option<Box<SpliceNode<T>>>,
}

impl<T: SpliceItem> SpliceNode<T> {
    pub fn drain(
        &mut self,
        is_empty: &mut dyn FnMut(&mut SpliceNode<T>) -> bool,
        destroy_node: &mut dyn FnMut(SpliceNode<T>),
        free_item: &mut dyn FnMut(T),
    ) {
        while !is_empty(self) {
            if let Some(mut item) = self.item.take() {
                item.release();
                free_item(item);
            }
            if let Some(mut next) = self.next.take() {
                self.next = next.next.take();
                self.item = next.item.take();
                next.next = None;
                destroy_node(*next);
            } else {
                self.item = None;
            }
        }
    }
}

// ---- counted writer over the global node list ----

pub trait CountWriter {
    fn write_block(&mut self, bytes: &[u8]) -> i32;
    fn save_position(&mut self) -> u64;
    fn finish_count(&mut self, count: u32, saved: u64) -> i32;
}

pub trait NodeObject {
    fn write_to(&mut self, writer: &mut dyn CountWriter) -> i32;
}

pub struct CountNode {
    pub object: Option<Box<dyn NodeObject>>,
    pub next: Option<Box<CountNode>>,
}

pub fn write_counted_nodes(
    writer: &mut dyn CountWriter,
    header_value: i32,
    head: Option<&mut CountNode>,
) -> i32 {
    writer.write_block(&header_value.to_ne_bytes());
    let mut count = 0u32;
    let saved = writer.save_position();
    let mut node = head;
    while let Some(current) = node {
        if let Some(object) = current.object.as_mut() {
            object.write_to(writer);
            count += 1;
        }
        node = current.next.as_deref_mut();
    }
    writer.finish_count(count, saved)
}

// ---- copy-or-default into the embedded sub-object at +0x40 ----

pub trait SubCopy {
    fn copy_from(&mut self, source: &Self, flag: i32);
}

pub struct EmbeddedSubOwner<T: SubCopy + Default> {
    pub fields: [i32; 16],
    pub sub: T,
}

impl<T: SubCopy + Default> EmbeddedSubOwner<T> {
    pub fn apply_source(&mut self, source: Option<&T>) {
        match source {
            Some(source) => self.sub.copy_from(source, 0),
            None => {
                let local = T::default();
                self.sub.copy_from(&local, 0);
            }
        }
    }
}
