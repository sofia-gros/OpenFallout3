//! Band B2 drafts (registry + grouped record load). Seams are closures.

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RecordData {
    pub words: [u32; 6],
    pub key: u32,
    pub index: u32,
    pub ready: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub struct RecordArray {
    pub data: Vec<RecordData>,
    pub count: u32,
    pub capacity: u32,
}

impl RecordArray {
    pub fn new() -> Self {
        RecordArray { data: Vec::new(), count: 0, capacity: 0 }
    }
}

#[derive(PartialEq, Debug)]
pub struct RegistryItem {
    pub template_index: usize,
    pub array: RecordArray,
    pub index: u32,
    pub flag: bool,
}

#[derive(Default)]
pub struct Registry {
    pub items: Vec<RegistryItem>,
    pub list: Vec<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegistryOutcome {
    ReturnedEarly,
    Appended,
}

/// Canon 0x00612a60: find-or-create a registry item under context 37,
/// then append the record and index it by key.
#[allow(clippy::too_many_arguments)]
pub fn registry_add(
    reg: &mut Registry,
    id: u32,
    input: &RecordData,
    template_count: u32,
    set_context: &mut dyn FnMut(i32) -> i32,
    restore_context: &mut dyn FnMut(i32),
    map_get: &mut dyn FnMut(u32) -> Option<usize>,
    map_insert: &mut dyn FnMut(u32, usize),
    index_insert: &mut dyn FnMut(u32, usize, usize),
    current_count: &mut dyn FnMut() -> u32,
    create_item: &mut dyn FnMut() -> RegistryItem,
    list_alloc_slot: &mut dyn FnMut(&mut Vec<usize>, usize) -> usize,
    array_resize: &mut dyn FnMut(&mut RecordArray, u32, u32),
    array_alloc_slot: &mut dyn FnMut(&mut RecordArray) -> usize,
) -> RegistryOutcome {
    let previous = set_context(37);
    let outcome = registry_add_inner(
        reg,
        id,
        input,
        template_count,
        map_get,
        map_insert,
        index_insert,
        current_count,
        create_item,
        list_alloc_slot,
        array_resize,
        array_alloc_slot,
    );
    restore_context(previous);
    outcome
}

#[allow(clippy::too_many_arguments)]
fn registry_add_inner(
    reg: &mut Registry,
    id: u32,
    input: &RecordData,
    template_count: u32,
    map_get: &mut dyn FnMut(u32) -> Option<usize>,
    map_insert: &mut dyn FnMut(u32, usize),
    index_insert: &mut dyn FnMut(u32, usize, usize),
    current_count: &mut dyn FnMut() -> u32,
    create_item: &mut dyn FnMut() -> RegistryItem,
    list_alloc_slot: &mut dyn FnMut(&mut Vec<usize>, usize) -> usize,
    array_resize: &mut dyn FnMut(&mut RecordArray, u32, u32),
    array_alloc_slot: &mut dyn FnMut(&mut RecordArray) -> usize,
) -> RegistryOutcome {
    let found = map_get(id);
    let fresh = match found {
        Some(item_idx) => reg.items[item_idx].array.count == current_count(),
        None => false,
    };
    let item_idx = if fresh {
        found.expect("checked")
    } else {
        if id >= template_count {
            return RegistryOutcome::ReturnedEarly;
        }
        let mut item = create_item();
        item.template_index = id as usize;
        reg.items.push(item);
        let item_idx = reg.items.len() - 1;
        let slot = list_alloc_slot(&mut reg.list, item_idx);
        reg.list[slot] = item_idx;
        map_insert(id, item_idx);
        reg.items[item_idx].index = (reg.list.len() - 1) as u32;
        let now = current_count();
        if now != reg.items[item_idx].array.capacity {
            if now < reg.items[item_idx].array.count {
                reg.items[item_idx].array.count = now;
            }
            let keep = reg.items[item_idx].array.count;
            array_resize(&mut reg.items[item_idx].array, now, keep);
            reg.items[item_idx].array.capacity = now;
        }
        reg.items[item_idx].flag = false;
        item_idx
    };
    let slot = array_alloc_slot(&mut reg.items[item_idx].array);
    reg.items[item_idx].array.data[slot] = *input;
    let last_idx = (reg.items[item_idx].array.count - 1) as usize;
    let item_index = reg.items[item_idx].index;
    reg.items[item_idx].array.data[last_idx].index = item_index;
    reg.items[item_idx].array.data[last_idx].ready = false;
    let key = reg.items[item_idx].array.data[last_idx].key;
    index_insert(key, item_idx, last_idx);
    RegistryOutcome::Appended
}

/// Canon 0x006132f0: under context 37, reset the registry, then read
/// grouped records (id, count, records of 32 bytes) and dispatch each.
pub fn load_grouped_records(
    set_context: &mut dyn FnMut(i32) -> i32,
    restore_context: &mut dyn FnMut(i32),
    reset_registry: &mut dyn FnMut(),
    read: &mut dyn FnMut(&mut [u8]) -> u32,
    dispatch: &mut dyn FnMut(u32, &[u32; 8]),
) -> u32 {
    let previous = set_context(37);
    let mut consumed = 0u32;
    reset_registry();
    let mut buf4 = [0u8; 4];
    consumed += read(&mut buf4);
    let groups = u32::from_le_bytes(buf4);
    for _ in 0..groups {
        consumed += read(&mut buf4);
        let id = u32::from_le_bytes(buf4);
        consumed += read(&mut buf4);
        let n = u32::from_le_bytes(buf4);
        for _ in 0..n {
            let mut raw = [0u8; 32];
            consumed += read(&mut raw);
            let mut record = [0u32; 8];
            for (i, chunk) in raw.chunks_exact(4).enumerate() {
                record[i] = u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            }
            dispatch(id, &record);
        }
    }
    restore_context(previous);
    consumed
}

