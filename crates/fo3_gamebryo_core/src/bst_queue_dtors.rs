//! Task queue and task manager teardown.
//!
//! Two message queues share one drain shape. A lock word sits at
//! offset 0x04 of the queue. Each drain step first runs the
//! three-argument interlocked exchange entry on that word with the
//! argument pair (1, 0): when the value it returns is non-zero the
//! lock was not taken and the drain ends at once. Otherwise the
//! queue's try-pop entry (the seventh word of the queue's table)
//! runs with the queue and a local task slot, the exchange entry
//! runs again with the pair (0, 1) to release the lock, the popped
//! local is destroyed, and the drain repeats only while the try-pop
//! reported success. The per-item destruction of the local is part
//! of the try-pop step in this model: the original runs it from the
//! local's own scope cleanup, once per try-pop call, after the lock
//! release.
//!
//! The scrap-heap queue restores its own table word first and the
//! shared queue base table word after the drain, with no base call.
//! The lock-free-list queue additionally constructs a lock-guard
//! local before draining — the try-pop writes into that same local,
//! whose second word can still hold an item afterwards: a non-null
//! leftover item is released with the checked reference release
//! (the count word at offset 0x04 of the item is decremented
//! through the interlocked decrement entry, and only a decrement to
//! zero runs the item's deleting entry, the second word of its
//! table).
//!
//! The task manager body is a different shape: it restores its own
//! table word, walks the element array (count at offset 0x28,
//! array pointer at offset 0x2c) and scalar-deletes every non-null
//! element through the first word of the element's table with the
//! deleting flag fixed at one, then hands both the element array
//! and the second pointer at offset 0x30 back to the memory
//! manager — unconditionally, null or not — and tail-calls its base
//! teardown. (The audit ledger's trace names the count and array
//! members with offsets 0x4c/0x50; the original body reads them at
//! 0x28/0x2c, and this port follows the body.)

use std::ptr;

/// Function signature of the three-argument interlocked exchange
/// entry used on the queue lock word. It receives the lock word
/// and the two argument values in push order, and returns the
/// word's previous value.
pub type InterlockedExchangeFn = fn(&mut u32, u32, u32) -> u32;

/// Function signature of the interlocked decrement entry. It
/// receives the counter word and returns its value after the
/// decrement.
pub type InterlockedDecrementFn = fn(&mut u32) -> u32;

/// Function signature of a queue's try-pop entry (the seventh word
/// of the queue's table). It receives the queue and the local task
/// slot to fill, and reports whether an item was popped.
pub type QueueTryPopFn = fn(*mut u8, *mut u8) -> bool;

/// Function signature of the per-item destruction run on the
/// popped local task slot after each try-pop call.
pub type PoppedTaskDestroyFn = fn(*mut u8);

/// Function signature of the lock-guard local construction the
/// lock-free-list queue runs before draining. It receives the
/// guard local.
pub type QueueGuardConstructFn = fn(*mut u8);

/// Function signature of the deleting entry run on a
/// reference-counted item whose count has reached zero (the second
/// word of the item's table). The entry receives the item pointer.
pub type ItemDeletingCallFn = fn(*mut u8);

/// Function signature of the memory manager's block release entry.
/// The block is handed to the manager, which owns the underlying
/// allocation.
pub type MemoryManagerFreeFn = fn(*mut u8);

/// Function signature of the scalar-delete entry run on a task
/// manager element (the first word of the element's table). It
/// receives the element and the deleting flag, fixed at one.
pub type ElementScalarDeleteFn = fn(*mut u8, u32);

/// Function signature of the task manager's base teardown, which
/// the body tail-calls. It receives the manager object.
pub type TaskManagerBaseDestroyFn = fn(*mut u8);

/// State of a message queue: the table word and the lock word at
/// offset 0x04 that the drain exchanges on. The proven extent is
/// at least 0x08 bytes.
#[repr(C)]
pub struct MessageQueueState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Lock word (offset 0x04).
    pub lock_0x04: u32,
}

impl MessageQueueState {
    /// An empty queue: no table word and a zero lock word.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            lock_0x04: 0,
        }
    }
}

/// The hooks the shared queue drain calls out through.
pub struct QueueDrainHooks {
    /// The interlocked exchange entry used on the lock word.
    pub exchange: InterlockedExchangeFn,
    /// The queue's try-pop entry.
    pub try_pop: QueueTryPopFn,
    /// The per-item destruction of the popped local.
    pub destroy_popped: PoppedTaskDestroyFn,
}

/// Runs the shared queue drain on `queue`. Each step exchanges
/// (1, 0) on the lock word and stops when the returned previous
/// value is non-zero; otherwise it try-pops into `local_task`,
/// exchanges (0, 1) to release the lock, destroys the local, and
/// repeats only while the try-pop succeeded.
fn drain_message_queue(
    queue: *mut u8,
    lock: &mut u32,
    local_task: *mut u8,
    hooks: &QueueDrainHooks,
) {
    loop {
        if (hooks.exchange)(lock, 1, 0) != 0 {
            break;
        }
        let popped = (hooks.try_pop)(queue, local_task);
        let _ = (hooks.exchange)(lock, 0, 1);
        (hooks.destroy_popped)(local_task);
        if !popped {
            break;
        }
    }
}

/// Own table word of the scrap-heap message queue, restored
/// before the drain.
pub const SCRAP_HEAP_MESSAGE_QUEUE_TABLE_WORD: usize = 0xe11294;

/// Base table word of the scrap-heap message queue, restored
/// after the drain.
pub const SCRAP_HEAP_MESSAGE_QUEUE_BASE_TABLE_WORD: usize = 0xe1115c;

/// Teardown of the scrap-heap message queue. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The shared drain runs over the lock word at offset 0x04,
///    with a fresh local task slot.
/// 3. The base table word is restored at offset 0. There is no
///    base call.
pub fn destroy_bst_scrap_heap_message_queue(
    state: &mut MessageQueueState,
    hooks: &QueueDrainHooks,
) {
    state.vtable = SCRAP_HEAP_MESSAGE_QUEUE_TABLE_WORD;
    let mut local_task = [0u8; 0x10];
    let queue = state as *mut MessageQueueState as *mut u8;
    drain_message_queue(queue, &mut state.lock_0x04, local_task.as_mut_ptr(), hooks);
    state.vtable = SCRAP_HEAP_MESSAGE_QUEUE_BASE_TABLE_WORD;
}

/// The lock-guard local of the lock-free-list queue. The guard
/// construction fills it, the try-pop writes into it, and its
/// second word can still hold an item once the drain ends.
#[repr(C)]
pub struct LlQueueGuardState {
    /// First word of the guard local (offset 0 of the local); the
    /// destructor never reads it directly.
    pub head_0x00: u32,
    /// Item the guard still holds (offset 0x04 of the local),
    /// released with the checked reference release after the
    /// drain. The slot is never written by the destructor.
    pub held_item_0x04: *mut u8,
}

impl LlQueueGuardState {
    /// An empty guard local: zero head word and no held item.
    pub const fn new() -> Self {
        Self {
            head_0x00: 0,
            held_item_0x04: ptr::null_mut(),
        }
    }
}

/// The hooks the lock-free-list queue teardown calls out through.
pub struct LlQueueTeardownHooks {
    /// The lock-guard local construction.
    pub construct_guard: QueueGuardConstructFn,
    /// The shared drain hooks.
    pub drain: QueueDrainHooks,
    /// The interlocked decrement entry used by the checked
    /// reference release of the leftover item.
    pub decrement: InterlockedDecrementFn,
    /// The deleting entry run when the leftover item's count
    /// reaches zero.
    pub deleting_call: ItemDeletingCallFn,
}

/// Own table word of the lock-free-list message queue, restored
/// before the guard construction.
pub const LL_MESSAGE_QUEUE_TABLE_WORD: usize = 0xe15204;

/// Base table word of the lock-free-list message queue, restored
/// after the leftover item release.
pub const LL_MESSAGE_QUEUE_BASE_TABLE_WORD: usize = 0xe150f0;

/// Teardown of the lock-free-list message queue. The steps run in
/// exactly this order:
///
/// 1. The own table word is restored at offset 0.
/// 2. The lock-guard local is constructed.
/// 3. The shared drain runs over the lock word at offset 0x04,
///    with the guard local as the try-pop slot.
/// 4. The leftover item in the guard's second word, when
///    non-null, is released with the checked reference release:
///    the count word at offset 0x04 of the item is decremented,
///    and only a decrement to zero runs the item's deleting
///    entry. The guard slot is never written.
/// 5. The base table word is restored at offset 0. There is no
///    base call.
pub fn destroy_bst_ll_message_queue(
    state: &mut MessageQueueState,
    hooks: &LlQueueTeardownHooks,
) {
    state.vtable = LL_MESSAGE_QUEUE_TABLE_WORD;
    let mut guard = LlQueueGuardState::new();
    (hooks.construct_guard)(&mut guard as *mut LlQueueGuardState as *mut u8);
    let queue = state as *mut MessageQueueState as *mut u8;
    drain_message_queue(
        queue,
        &mut state.lock_0x04,
        &mut guard as *mut LlQueueGuardState as *mut u8,
        &hooks.drain,
    );
    let item = guard.held_item_0x04;
    if !item.is_null() {
        // The caller guarantees the item carries its count word
        // at byte offset 4, as every reference-counted item in
        // this family does.
        let count_word = unsafe { &mut *(item.add(4) as *mut u32) };
        if (hooks.decrement)(count_word) == 0 {
            (hooks.deleting_call)(item);
        }
    }
    state.vtable = LL_MESSAGE_QUEUE_BASE_TABLE_WORD;
}

/// State of the task manager. The destructor reads the element
/// count at offset 0x28, the element array pointer at offset
/// 0x2c and the second pointer at offset 0x30, and writes only
/// the vtable word; the proven extent is at least 0x34 bytes.
#[repr(C)]
pub struct BsTaskManagerState {
    /// Vtable word (offset 0).
    pub vtable: usize,
    /// Bytes before the element count (offsets 0x04..0x28); the
    /// destructor never touches them.
    pub reserved_0x04: [u8; 0x24],
    /// Element count (offset 0x28).
    pub element_count_0x28: u32,
    /// Element array pointer (offset 0x2c). The slot is never
    /// written.
    pub elements_0x2c: *mut *mut u8,
    /// Second pointer (offset 0x30), released together with the
    /// element array. The slot is never written.
    pub tail_0x30: *mut u8,
}

impl BsTaskManagerState {
    /// An empty task manager: no table word, no elements and no
    /// second pointer.
    pub const fn new() -> Self {
        Self {
            vtable: 0,
            reserved_0x04: [0; 0x24],
            element_count_0x28: 0,
            elements_0x2c: ptr::null_mut(),
            tail_0x30: ptr::null_mut(),
        }
    }
}

/// The hooks the task manager teardown calls out through.
pub struct TaskManagerTeardownHooks {
    /// The scalar-delete entry run on each non-null element.
    pub scalar_delete: ElementScalarDeleteFn,
    /// The memory manager's release entry, used for both the
    /// element array and the second pointer.
    pub free: MemoryManagerFreeFn,
    /// The base teardown, tail-called last.
    pub base_destroy: TaskManagerBaseDestroyFn,
}

/// Own table word of the task manager, restored before the
/// element walk.
pub const BS_TASK_MANAGER_TABLE_WORD: usize = 0xe8968c;

/// Teardown of the task manager. The steps run in exactly this
/// order:
///
/// 1. The own table word is restored at offset 0.
/// 2. For each index below the count at offset 0x28, the element
///    loaded from the array at offset 0x2c is scalar-deleted
///    through its table's first word with the deleting flag one,
///    when the element is non-null.
/// 3. The element array pointer is handed to the memory manager,
///    then the second pointer at offset 0x30 is handed over as
///    well. Both calls are unconditional.
/// 4. The base teardown is tail-called with this object.
pub fn destroy_bs_task_manager(
    state: &mut BsTaskManagerState,
    hooks: &TaskManagerTeardownHooks,
) {
    state.vtable = BS_TASK_MANAGER_TABLE_WORD;
    let count = state.element_count_0x28 as usize;
    let elements = state.elements_0x2c;
    for index in 0..count {
        // The caller guarantees the array holds `count` element
        // slots.
        let element = unsafe { *elements.add(index) };
        if !element.is_null() {
            (hooks.scalar_delete)(element, 1);
        }
    }
    (hooks.free)(elements as *mut u8);
    (hooks.free)(state.tail_0x30);
    (hooks.base_destroy)(state as *mut BsTaskManagerState as *mut u8);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// One recorded hook event, in call order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Event {
        Exchange(u32, u32, u32),
        TryPop(usize),
        DestroyPopped,
        ConstructGuard,
        Decrement(u32),
        DeletingCall(usize),
        ScalarDelete(usize, u32),
        Free(usize),
        BaseDestroy(usize),
    }

    static EVENTS: Mutex<Vec<Event>> = Mutex::new(Vec::new());
    /// Scripted try-pop results, consumed in call order; once the
    /// script is empty the try-pop reports failure.
    static POP_SCRIPT: Mutex<Vec<bool>> = Mutex::new(Vec::new());
    /// Scripted exchange results; once empty, the exchange behaves
    /// as a compare-and-swap on the lock word.
    static EXCHANGE_SCRIPT: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    /// Item pointer the guard construction leaves in the guard
    /// local's second word.
    static GUARD_ITEM: Mutex<usize> = Mutex::new(0);
    /// Lock-word addresses the exchange entry was called on.
    static EXCHANGE_LOCK_ADDRS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Local-slot addresses the try-pop entry was called with.
    static POP_LOCAL_ADDRS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    /// Address of the guard local, captured at construction.
    static GUARD_ADDR: Mutex<usize> = Mutex::new(0);
    /// Address of the task manager under destruction, so the
    /// scalar-delete entry can observe its vtable word.
    static OBSERVED_TASK_MANAGER: Mutex<usize> = Mutex::new(0);
    static VTABLE_AT_SCALAR_DELETE: Mutex<usize> = Mutex::new(0);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn recording_exchange(lock: &mut u32, value: u32, comparand: u32) -> u32 {
        EXCHANGE_LOCK_ADDRS
            .lock()
            .unwrap()
            .push(lock as *const u32 as usize);
        EVENTS
            .lock()
            .unwrap()
            .push(Event::Exchange(*lock, value, comparand));
        let mut script = EXCHANGE_SCRIPT.lock().unwrap();
        if !script.is_empty() {
            return script.remove(0);
        }
        drop(script);
        // Compare-and-swap behaviour: store `value` only when the
        // word still holds `comparand`; return the previous value.
        let previous = *lock;
        if previous == comparand {
            *lock = value;
        }
        previous
    }

    fn recording_try_pop(queue: *mut u8, _local: *mut u8) -> bool {
        POP_LOCAL_ADDRS.lock().unwrap().push(_local as usize);
        EVENTS.lock().unwrap().push(Event::TryPop(queue as usize));
        let mut script = POP_SCRIPT.lock().unwrap();
        if script.is_empty() {
            false
        } else {
            script.remove(0)
        }
    }

    fn recording_destroy_popped(_local: *mut u8) {
        EVENTS.lock().unwrap().push(Event::DestroyPopped);
    }

    fn recording_construct_guard(guard: *mut u8) {
        *GUARD_ADDR.lock().unwrap() = guard as usize;
        EVENTS.lock().unwrap().push(Event::ConstructGuard);
        let item = *GUARD_ITEM.lock().unwrap();
        let guard = unsafe { &mut *(guard as *mut LlQueueGuardState) };
        guard.held_item_0x04 = item as *mut u8;
    }

    fn recording_decrement(count: &mut u32) -> u32 {
        *count -= 1;
        EVENTS.lock().unwrap().push(Event::Decrement(*count));
        *count
    }

    fn recording_deleting_call(item: *mut u8) {
        EVENTS.lock().unwrap().push(Event::DeletingCall(item as usize));
    }

    fn recording_scalar_delete(element: *mut u8, flags: u32) {
        let observed = *OBSERVED_TASK_MANAGER.lock().unwrap();
        if observed != 0 {
            let state = unsafe { &*(observed as *const BsTaskManagerState) };
            *VTABLE_AT_SCALAR_DELETE.lock().unwrap() = state.vtable;
        }
        EVENTS
            .lock()
            .unwrap()
            .push(Event::ScalarDelete(element as usize, flags));
    }

    fn recording_free(block: *mut u8) {
        EVENTS.lock().unwrap().push(Event::Free(block as usize));
    }

    fn recording_base_destroy(object: *mut u8) {
        EVENTS.lock().unwrap().push(Event::BaseDestroy(object as usize));
    }

    fn drain_hooks() -> QueueDrainHooks {
        QueueDrainHooks {
            exchange: recording_exchange,
            try_pop: recording_try_pop,
            destroy_popped: recording_destroy_popped,
        }
    }

    fn ll_hooks() -> LlQueueTeardownHooks {
        LlQueueTeardownHooks {
            construct_guard: recording_construct_guard,
            drain: drain_hooks(),
            decrement: recording_decrement,
            deleting_call: recording_deleting_call,
        }
    }

    fn task_hooks() -> TaskManagerTeardownHooks {
        TaskManagerTeardownHooks {
            scalar_delete: recording_scalar_delete,
            free: recording_free,
            base_destroy: recording_base_destroy,
        }
    }

    fn reset(pop_script: &[bool]) {
        EVENTS.lock().unwrap().clear();
        *POP_SCRIPT.lock().unwrap() = pop_script.to_vec();
        EXCHANGE_SCRIPT.lock().unwrap().clear();
        *GUARD_ITEM.lock().unwrap() = 0;
        EXCHANGE_LOCK_ADDRS.lock().unwrap().clear();
        POP_LOCAL_ADDRS.lock().unwrap().clear();
        *GUARD_ADDR.lock().unwrap() = 0;
        *OBSERVED_TASK_MANAGER.lock().unwrap() = 0;
        *VTABLE_AT_SCALAR_DELETE.lock().unwrap() = 0;
    }

    fn events() -> Vec<Event> {
        EVENTS.lock().unwrap().clone()
    }

    #[test]
    fn scrap_queue_acquire_failure_exits_without_popping() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, true]);
        EXCHANGE_SCRIPT.lock().unwrap().push(7);
        let mut state = MessageQueueState::new();
        destroy_bst_scrap_heap_message_queue(&mut state, &drain_hooks());
        // One failed acquire, no try-pop, and the base table word
        // is still restored.
        assert_eq!(events(), vec![Event::Exchange(0, 1, 0)]);
        assert_eq!(state.vtable, SCRAP_HEAP_MESSAGE_QUEUE_BASE_TABLE_WORD);
        assert_eq!(state.lock_0x04, 0);
    }

    #[test]
    fn scrap_queue_empty_queue_pops_once_and_releases() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[false]);
        let mut state = MessageQueueState::new();
        let queue = &state as *const MessageQueueState as usize;
        destroy_bst_scrap_heap_message_queue(&mut state, &drain_hooks());
        assert_eq!(
            events(),
            vec![
                Event::Exchange(0, 1, 0),
                Event::TryPop(queue),
                Event::Exchange(1, 0, 1),
                Event::DestroyPopped,
            ]
        );
        assert_eq!(state.lock_0x04, 0);
        assert_eq!(state.vtable, SCRAP_HEAP_MESSAGE_QUEUE_BASE_TABLE_WORD);
    }

    #[test]
    fn scrap_queue_drains_in_order_until_empty() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, true, false]);
        let mut state = MessageQueueState::new();
        let queue = &state as *const MessageQueueState as usize;
        destroy_bst_scrap_heap_message_queue(&mut state, &drain_hooks());
        let one_round = [
            Event::Exchange(0, 1, 0),
            Event::TryPop(queue),
            Event::Exchange(1, 0, 1),
            Event::DestroyPopped,
        ];
        let mut expected = Vec::new();
        for _ in 0..3 {
            expected.extend_from_slice(&one_round);
        }
        assert_eq!(events(), expected);
        assert_eq!(state.lock_0x04, 0);
    }

    #[test]
    fn scrap_queue_lock_contention_mid_drain_stops_popping() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, true, true]);
        // First acquire succeeds through the compare-and-swap
        // behaviour, the second acquire reports a held lock.
        EXCHANGE_SCRIPT.lock().unwrap().extend([0, 0, 9]);
        let mut state = MessageQueueState::new();
        destroy_bst_scrap_heap_message_queue(&mut state, &drain_hooks());
        let pops = events()
            .iter()
            .filter(|event| matches!(event, Event::TryPop(_)))
            .count();
        assert_eq!(pops, 1);
        assert_eq!(state.vtable, SCRAP_HEAP_MESSAGE_QUEUE_BASE_TABLE_WORD);
    }

    #[test]
    fn ll_queue_constructs_guard_before_draining() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, false]);
        let mut state = MessageQueueState::new();
        destroy_bst_ll_message_queue(&mut state, &ll_hooks());
        let recorded = events();
        assert_eq!(recorded[0], Event::ConstructGuard);
        assert_eq!(
            recorded
                .iter()
                .filter(|event| matches!(event, Event::TryPop(_)))
                .count(),
            2
        );
        // No leftover item: no decrement and no deleting call.
        assert!(!recorded
            .iter()
            .any(|event| matches!(event, Event::Decrement(_) | Event::DeletingCall(_))));
        assert_eq!(state.vtable, LL_MESSAGE_QUEUE_BASE_TABLE_WORD);
    }

    #[test]
    fn ll_queue_leftover_item_with_live_count_is_not_deleted() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[false]);
        // A fake item block: table word plus a count word of two.
        let mut item_block = vec![0u8; 16];
        let item = item_block.as_mut_ptr();
        unsafe {
            *(item.add(4) as *mut u32) = 2;
        }
        *GUARD_ITEM.lock().unwrap() = item as usize;
        let mut state = MessageQueueState::new();
        destroy_bst_ll_message_queue(&mut state, &ll_hooks());
        let recorded = events();
        assert!(recorded.contains(&Event::Decrement(1)));
        assert!(!recorded
            .iter()
            .any(|event| matches!(event, Event::DeletingCall(_))));
        assert_eq!(unsafe { *(item.add(4) as *const u32) }, 1);
        assert_eq!(state.vtable, LL_MESSAGE_QUEUE_BASE_TABLE_WORD);
    }

    #[test]
    fn ll_queue_leftover_item_reaching_zero_is_deleted() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[false]);
        let mut item_block = vec![0u8; 16];
        let item = item_block.as_mut_ptr();
        unsafe {
            *(item.add(4) as *mut u32) = 1;
        }
        *GUARD_ITEM.lock().unwrap() = item as usize;
        let mut state = MessageQueueState::new();
        destroy_bst_ll_message_queue(&mut state, &ll_hooks());
        let recorded = events();
        // The release runs after the drain, before the base table
        // word is restored (asserted through the final state).
        assert_eq!(
            recorded[recorded.len() - 2..],
            [Event::Decrement(0), Event::DeletingCall(item as usize)]
        );
        assert_eq!(state.vtable, LL_MESSAGE_QUEUE_BASE_TABLE_WORD);
    }

    #[test]
    fn scrap_queue_exchange_targets_the_lock_word_at_offset_4() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, false]);
        let mut state = MessageQueueState::new();
        destroy_bst_scrap_heap_message_queue(&mut state, &drain_hooks());
        let lock_addr = &state.lock_0x04 as *const u32 as usize;
        let addrs = EXCHANGE_LOCK_ADDRS.lock().unwrap().clone();
        assert_eq!(addrs.len(), 4);
        assert!(addrs.iter().all(|addr| *addr == lock_addr));
    }

    #[test]
    fn ll_queue_try_pop_writes_into_the_guard_local() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[true, false]);
        let mut state = MessageQueueState::new();
        destroy_bst_ll_message_queue(&mut state, &ll_hooks());
        let guard_addr = *GUARD_ADDR.lock().unwrap();
        assert_ne!(guard_addr, 0);
        let locals = POP_LOCAL_ADDRS.lock().unwrap().clone();
        assert_eq!(locals.len(), 2);
        assert!(locals.iter().all(|addr| *addr == guard_addr));
    }

    #[test]
    fn task_manager_deletes_each_non_null_element_in_order() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[]);
        let first = 0x1000_1000usize as *mut u8;
        let third = 0x1000_3000usize as *mut u8;
        let mut elements = vec![first, ptr::null_mut(), third];
        let tail = 0x1000_9000usize as *mut u8;
        let mut state = BsTaskManagerState::new();
        state.element_count_0x28 = 3;
        state.elements_0x2c = elements.as_mut_ptr();
        state.tail_0x30 = tail;
        let object = &state as *const BsTaskManagerState as usize;
        *OBSERVED_TASK_MANAGER.lock().unwrap() = object;
        destroy_bs_task_manager(&mut state, &task_hooks());
        // The element walk ran while the own table word was stored.
        assert_eq!(
            *VTABLE_AT_SCALAR_DELETE.lock().unwrap(),
            BS_TASK_MANAGER_TABLE_WORD
        );
        assert_eq!(
            events(),
            vec![
                Event::ScalarDelete(first as usize, 1),
                Event::ScalarDelete(third as usize, 1),
                Event::Free(elements.as_mut_ptr() as usize),
                Event::Free(tail as usize),
                Event::BaseDestroy(object),
            ]
        );
        assert_eq!(state.vtable, BS_TASK_MANAGER_TABLE_WORD);
        // The member slots are never written.
        assert_eq!(state.elements_0x2c, elements.as_mut_ptr());
        assert_eq!(state.tail_0x30, tail);
    }

    #[test]
    fn task_manager_empty_still_frees_both_pointers_and_calls_base() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[]);
        let mut state = BsTaskManagerState::new();
        let object = &state as *const BsTaskManagerState as usize;
        destroy_bs_task_manager(&mut state, &task_hooks());
        // Both release calls are unconditional, even for null
        // pointers, and the base teardown still runs.
        assert_eq!(
            events(),
            vec![
                Event::Free(0),
                Event::Free(0),
                Event::BaseDestroy(object),
            ]
        );
        assert_eq!(state.vtable, BS_TASK_MANAGER_TABLE_WORD);
    }

    #[test]
    fn task_manager_count_bounds_the_walk() {
        let _guard = TEST_LOCK.lock().unwrap();
        reset(&[]);
        let first = 0x1000_1000usize as *mut u8;
        let beyond = 0x1000_2000usize as *mut u8;
        let mut elements = vec![first, beyond];
        let mut state = BsTaskManagerState::new();
        state.element_count_0x28 = 1;
        state.elements_0x2c = elements.as_mut_ptr();
        destroy_bs_task_manager(&mut state, &task_hooks());
        let deletes: Vec<Event> = events()
            .into_iter()
            .filter(|event| matches!(event, Event::ScalarDelete(_, _)))
            .collect();
        assert_eq!(deletes, vec![Event::ScalarDelete(first as usize, 1)]);
    }
}
