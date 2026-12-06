//! 期待値は TEST-EXPECTATIONS.md (トレースのみから作成) に基づく。

use std::cell::RefCell;

use fo3_ui::console_print::{console_print, ConsoleArg, ConsoleHost, SubsystemHandle};

#[derive(Clone, Debug, PartialEq)]
enum Event {
    Manager,
    Get(i32),
    State,
    Flag,
    Print,
}

#[derive(Clone, Debug, PartialEq)]
struct PrintCall {
    handle: u32,
    format: String,
    args: Vec<String>,
}

struct MockHost {
    manager: Option<bool>,
    state: i8,
    flag: bool,
    next_handle: u32,
    events: RefCell<Vec<Event>>,
    prints: Vec<PrintCall>,
}

impl MockHost {
    fn new(manager: Option<bool>, state: i8, flag: bool) -> Self {
        MockHost {
            manager,
            state,
            flag,
            next_handle: 0,
            events: RefCell::new(Vec::new()),
            prints: Vec::new(),
        }
    }

    fn events(&self) -> Vec<Event> {
        self.events.borrow().clone()
    }
}

impl ConsoleHost for MockHost {
    fn manager_enabled(&self) -> Option<bool> {
        self.events.borrow_mut().push(Event::Manager);
        self.manager
    }

    fn get_subsystem(&mut self, index: i32) -> SubsystemHandle {
        self.events.borrow_mut().push(Event::Get(index));
        self.next_handle += 1;
        SubsystemHandle(self.next_handle)
    }

    fn subsystem_state(&self, _handle: SubsystemHandle) -> i8 {
        self.events.borrow_mut().push(Event::State);
        self.state
    }

    fn force_output_flag(&self) -> bool {
        self.events.borrow_mut().push(Event::Flag);
        self.flag
    }

    fn subsystem_print(&mut self, handle: SubsystemHandle, format: &str, args: &[ConsoleArg<'_>]) {
        self.events.borrow_mut().push(Event::Print);
        self.prints.push(PrintCall {
            handle: handle.0,
            format: format.to_string(),
            args: args.iter().map(|a| format!("{:?}", a)).collect(),
        });
    }
}

#[test]
fn manager_absent_does_nothing() {
    let mut host = MockHost::new(None, 1, true);
    console_print(&mut host, "anything", &[ConsoleArg::Int(1)]);
    assert_eq!(host.events(), vec![Event::Manager]);
    assert!(host.prints.is_empty());
}

#[test]
fn manager_disabled_does_nothing() {
    let mut host = MockHost::new(Some(false), 1, true);
    console_print(&mut host, "anything", &[]);
    assert_eq!(host.events(), vec![Event::Manager]);
    assert!(host.prints.is_empty());
}

#[test]
fn positive_state_prints_without_reading_flag() {
    let mut host = MockHost::new(Some(true), 1, false);
    let args = [
        ConsoleArg::Int(-3),
        ConsoleArg::Text("enabled."),
        ConsoleArg::Float(1.5),
        ConsoleArg::Pointer(0x1234),
        ConsoleArg::UInt(7),
    ];
    console_print(&mut host, "Script processing %s", &args);
    assert_eq!(
        host.events(),
        vec![
            Event::Manager,
            Event::Get(1),
            Event::State,
            Event::Get(1),
            Event::Print
        ]
    );
    // 転送先は2回目の取得が返した対象 (ハンドル 2)。
    assert_eq!(host.prints.len(), 1);
    assert_eq!(host.prints[0].handle, 2);
    assert_eq!(host.prints[0].format, "Script processing %s");
    // 可変引数ブロックは順序・値とも不変で転送される。
    let expected: Vec<String> = args.iter().map(|a| format!("{:?}", a)).collect();
    assert_eq!(host.prints[0].args, expected);
}

#[test]
fn zero_state_and_flag_off_does_not_print() {
    let mut host = MockHost::new(Some(true), 0, false);
    console_print(&mut host, "anything", &[]);
    assert_eq!(
        host.events(),
        vec![Event::Manager, Event::Get(1), Event::State, Event::Flag]
    );
    assert!(host.prints.is_empty());
}

#[test]
fn zero_state_and_flag_on_prints() {
    let mut host = MockHost::new(Some(true), 0, true);
    console_print(&mut host, "anything", &[]);
    assert_eq!(
        host.events(),
        vec![
            Event::Manager,
            Event::Get(1),
            Event::State,
            Event::Flag,
            Event::Get(1),
            Event::Print
        ]
    );
    assert_eq!(host.prints.len(), 1);
    assert_eq!(host.prints[0].handle, 2);
}

#[test]
fn negative_state_is_not_positive() {
    // 状態バイトは符号付き比較 (0xFF は 255 ではなく -1)。
    let mut host = MockHost::new(Some(true), -1, false);
    console_print(&mut host, "anything", &[]);
    assert!(host.prints.is_empty());
}

#[test]
fn negative_state_with_flag_on_prints() {
    let mut host = MockHost::new(Some(true), -1, true);
    console_print(&mut host, "anything", &[]);
    assert_eq!(host.prints.len(), 1);
}

#[test]
fn max_positive_state_prints() {
    let mut host = MockHost::new(Some(true), 127, false);
    console_print(&mut host, "anything", &[]);
    assert_eq!(host.prints.len(), 1);
    // 状態が正なら大域フラグは読まれない。
    assert!(!host.events().contains(&Event::Flag));
}
