//! List, lock and task-drain bodies (addresses in MAPPING.md).

pub struct RefNode {
    pub link: Option<usize>,
    pub refcount: i64,
}

pub struct HeadState {
    pub head: Option<usize>,
    pub count: i64,
    pub capacity: i64,
}

/// Pushes a node onto the list head: if the node still links to a
/// previous node, that node's refcount is decremented (an atomic
/// decrement in the body) and, on reaching zero, it is deleted
/// through the seam; the link is then cleared. The node then takes
/// the current head as its link, the count is incremented, the
/// node becomes the head, and when the count now equals the
/// owner's capacity word the flush seam fires.
pub fn push_node<FD, FF>(pool: &mut Vec<RefNode>, list: &mut HeadState, node: usize,
    mut on_delete: FD, mut on_flush: FF)
where FD: FnMut(usize), FF: FnMut() {
    if let Some(prev) = pool[node].link {
        pool[prev].refcount -= 1;
        if pool[prev].refcount == 0 {
            on_delete(prev);
        }
        pool[node].link = None;
    }
    pool[node].link = list.head;
    list.count += 1;
    list.head = Some(node);
    if list.count == list.capacity {
        on_flush();
    }
}

pub struct ChainNode {
    pub item: usize,
    pub next: Option<usize>,
}

/// Walks the global chain from the head: a node whose item equals
/// the parameter is destroyed through the seam (the body wraps the
/// item in a smart pointer and calls the destroy routine, which
/// deletes the object) and the SAME node is then re-read — the
/// walk does not advance on a match. Other nodes advance through
/// their next link. The destroy seam is expected to invalidate
/// the entry (the test seam zeroes it); if it did not, the
/// original would re-destroy a freed object, which is undefined
/// behaviour and out of scope (see MAPPING.md).
pub fn remove_matching<FD>(nodes: &mut Vec<ChainNode>, head: Option<usize>, param: usize,
    mut destroy: FD)
where FD: FnMut(&mut usize) {
    let mut current = head;
    while let Some(index) = current {
        if nodes[index].item == param {
            destroy(&mut nodes[index].item);
        } else {
            current = nodes[index].next;
        }
    }
}

pub struct IterState {
    pub flags: u8,
}

pub struct TaskInfo {
    pub id: usize,
    pub refcount: i64,
}

/// Drains the task queue in a do-while: each iteration fetches the
/// next task through the seam (with wait=true). A fetched task is
/// waited on — its state is re-polled through the seam and, while
/// it reads 3 or 5, the sleep seam fires with 0 — and the task
/// pointer is then dropped at the end of the iteration: the
/// refcount is decremented through the seam and, on reaching
/// zero, the delete seam fires. The loop repeats until the
/// iterator's flag bit 1 (value 2) is set; the condition is
/// tested after the body, as in the original.
pub fn drain_tasks<FF, FP, FS, FD, FX>(mut fetch: FF, mut poll_state: FP, mut sleep: FS,
    mut decref: FD, mut delete: FX)
where FF: FnMut(&mut IterState) -> Option<TaskInfo>,
      FP: FnMut(usize) -> i32,
      FS: FnMut(),
      FD: FnMut(&TaskInfo) -> i64,
      FX: FnMut() {
    let mut iter = IterState { flags: 0 };
    loop {
        let task = fetch(&mut iter);
        if let Some(task) = task {
            loop {
                let state = poll_state(task.id);
                if state == 3 || state == 5 {
                    sleep();
                } else {
                    break;
                }
            }
            let remaining = decref(&task);
            if remaining == 0 {
                delete();
            }
        }
        if iter.flags & 2 != 0 {
            break;
        }
    }
}

pub struct RefLock {
    pub owning: i64,
    pub count: i64,
}

/// Notifies every reference in the cell's list under the ref lock:
/// the lock seam fires with the body's literal lock name, the list
/// is walked in order (null entries skipped) calling the on seam
/// when `flag` is set and the off seam otherwise, each with
/// argument 0, and the lock is then released: the count is
/// decremented and, on reaching zero, the owner word is cleared
/// by the compare-exchange (modelled as a plain store, since the
/// comparand is the current owner value itself).
pub fn cell_ref_notify<FL, FA, FB>(lock: &mut RefLock, flag: bool, refs: &[Option<usize>],
    mut lock_seam: FL, mut on: FA, mut off: FB)
where FL: FnMut(&str), FA: FnMut(usize, i32), FB: FnMut(usize, i32) {
    lock_seam("TESObjectCELL::CellRefLockEnter()");
    for entry in refs {
        if let Some(id) = entry {
            if flag {
                on(*id, 0);
            } else {
                off(*id, 0);
            }
        }
    }
    lock.count -= 1;
    if lock.count == 0 {
        lock.owning = 0;
    }
}

pub struct LockedData {
    pub flags: u32,
    pub key: i32,
}

/// Locked list search: a zero key returns immediately without
/// locking. Otherwise the lock seam fires (its name string is an
/// unidentified constant, passed through the seam), the chain is
/// walked from the head sentinel: the walk stops at a tail node
/// that has neither a successor nor an item; each other node's
/// key is read, the walk advances, and a node matches when its
/// key is non-zero, is not skipped (skip set and the data's flag
/// bit 5 set), and equals the search key — on a match the lock is
/// released through the unlock seam and the node's index is
/// returned. After the walk the lock is released and the result
/// is None. A mid-chain node with no item is dereferenced by the
/// original (undefined behaviour); this model indexes it
/// directly, as documented in MAPPING.md.
pub fn locked_find<FL, FU>(nodes: &[Option<LockedData>], key: i32, skip: bool,
    mut lock_seam: FL, mut unlock: FU) -> Option<usize>
where FL: FnMut(&str), FU: FnMut() {
    if key == 0 {
        return None;
    }
    lock_seam("");
    let mut index = 0usize;
    while index < nodes.len() {
        let is_tail = index + 1 == nodes.len();
        if is_tail && nodes[index].is_none() {
            break;
        }
        let data = nodes[index].as_ref().unwrap();
        let found_key = data.key;
        let flag5 = (data.flags >> 5) & 1 != 0;
        index += 1;
        if found_key != 0 && !(skip && flag5) && found_key == key {
            unlock();
            return Some(index - 1);
        }
    }
    unlock();
    None
}
