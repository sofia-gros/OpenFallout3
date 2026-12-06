use crate::band_b2::*;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;
fn push(log: &Log, s: String) {
    log.borrow_mut().push(s);
}

struct RegSeams {
    log: Log,
}

#[test]
fn registry_create_then_append() {
    let log = Log::new(vec![]);
    let mut reg = Registry::default();
    let input = RecordData { words: [1, 2, 3, 4, 5, 6], key: 77, index: 0, ready: true };
    let mut set_ctx = |v: i32| {
        push(&log, format!("ctx{v}"));
        0i32
    };
    let mut restore = |v: i32| push(&log, format!("restore{v}"));
    let mut get = |_: u32| None;
    let mut ins = |id: u32, item: usize| push(&log, format!("map:{id}->{item}"));
    let mut iins = |key: u32, item: usize, rec: usize| push(&log, format!("idx:{key}->{item}/{rec}"));
    let mut count = || 5u32;
    let mut create = || RegistryItem { template_index: 0, array: RecordArray::new(), index: 0, flag: true };
    let mut lslot = |list: &mut Vec<usize>, item: usize| {
        list.push(item);
        list.len() - 1
    };
    let mut aresize = |_: &mut RecordArray, n: u32, k: u32| push(&log, format!("aresize:{n},{k}"));
    let mut aslot = |arr: &mut RecordArray| {
        arr.data.push(RecordData::default());
        arr.count = arr.data.len() as u32;
        arr.data.len() - 1
    };
    let out = registry_add(
        &mut reg, 3, &input, 10, &mut set_ctx, &mut restore, &mut get, &mut ins, &mut iins, &mut count,
        &mut create, &mut lslot, &mut aresize, &mut aslot,
    );
    assert_eq!(out, RegistryOutcome::Appended);
    assert_eq!(reg.items.len(), 1);
    assert_eq!(reg.items[0].template_index, 3);
    assert!(!reg.items[0].flag);
    assert_eq!(reg.items[0].array.capacity, 5);
    let rec = &reg.items[0].array.data[0];
    assert_eq!(rec.key, 77);
    assert_eq!(rec.index, 0); // item index = list.count-1 = 0
    assert!(!rec.ready);
    let l = log.borrow();
    assert_eq!(l[0], "ctx37");
    assert_eq!(l.last().unwrap(), "restore0");
    assert!(l.contains(&"aresize:5,0".to_string()));
    assert!(l.contains(&"idx:77->0/0".to_string()));
}

#[test]
fn registry_early_return() {
    let log = Log::new(vec![]);
    let mut reg = Registry::default();
    let input = RecordData::default();
    let mut set_ctx = |_: i32| 0i32;
    let mut restore = |_: i32| push(&log, "restore".into());
    let mut get = |_: u32| None;
    let mut ins = |_: u32, _: usize| push(&log, "map".into());
    let mut iins = |_: u32, _: usize, _: usize| push(&log, "idx".into());
    let mut count = || 0u32;
    let mut create = || RegistryItem { template_index: 0, array: RecordArray::new(), index: 0, flag: false };
    let mut lslot = |list: &mut Vec<usize>, item: usize| {
        list.push(item);
        0
    };
    let mut aresize = |_: &mut RecordArray, _: u32, _: u32| {};
    let mut aslot = |_: &mut RecordArray| 0usize;
    let out = registry_add(
        &mut reg, 99, &input, 10, &mut set_ctx, &mut restore, &mut get, &mut ins, &mut iins, &mut count,
        &mut create, &mut lslot, &mut aresize, &mut aslot,
    );
    assert_eq!(out, RegistryOutcome::ReturnedEarly);
    assert_eq!(*log.borrow(), vec!["restore".to_string()]);
    assert!(reg.items.is_empty());
}

#[test]
fn grouped_records_reads() {
    let log = Log::new(vec![]);
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(&7u32.to_le_bytes());
    bytes.extend_from_slice(&2u32.to_le_bytes());
    for base in [1u32, 9] {
        for k in 0..8u32 {
            bytes.extend_from_slice(&(base + k).to_le_bytes());
        }
    }
    let cursor = RefCell::new(0usize);
    let data = RefCell::new(bytes);
    let mut read = |buf: &mut [u8]| -> u32 {
        let mut c = cursor.borrow_mut();
        let d = data.borrow();
        buf.copy_from_slice(&d[*c..*c + buf.len()]);
        *c += buf.len();
        buf.len() as u32
    };
    let mut set_ctx = |v: i32| {
        push(&log, format!("ctx{v}"));
        3i32
    };
    let mut restore = |v: i32| push(&log, format!("restore{v}"));
    let mut reset = || push(&log, "reset".into());
    let mut dispatch = |id: u32, rec: &[u32; 8]| push(&log, format!("dispatch:{id}:{}", rec[0]));
    let consumed = load_grouped_records(&mut set_ctx, &mut restore, &mut reset, &mut read, &mut dispatch);
    assert_eq!(consumed, 76);
    assert_eq!(
        *log.borrow(),
        vec![
            "ctx37".to_string(),
            "reset".to_string(),
            "dispatch:7:1".to_string(),
            "dispatch:7:9".to_string(),
            "restore3".to_string()
        ]
    );
}

