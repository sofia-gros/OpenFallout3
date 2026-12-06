//! ゲーム設定の文字列ペア登録群の下書き。
//!
//! 各関数は (設定名, 既定値) のペアをトレースの順序どおりに登録する。
//! 文字列実体が原典側でアドレス参照のみで未解決のペアは、順序と件数を
//! 保ったまま未解決印で表す（部分着地）。

/// 判明している側の区別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiteralSide {
    /// 設定名側。
    NameLiteral,
    /// 既定値側。
    ValueLiteral,
}

/// 設定ペア。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingPair {
    /// 実体が判明しているペア（設定名, 既定値）。
    Literal(&'static str, &'static str),
    /// 実体未解決のペア（関数内の連番）。
    Unresolved(u32),
    /// 片側だけ実体が判明しているペア（連番, 判明している文字列, どちら側か）。
    PartiallyResolved(u32, &'static str, LiteralSide),
}

/// 表示系ペアの登録（8件、一部は実体未解決）。
pub fn register_display_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Unresolved(0),
        SettingPair::Unresolved(1),
        SettingPair::PartiallyResolved(2, "Right", LiteralSide::ValueLiteral),
        SettingPair::Unresolved(3),
        SettingPair::Unresolved(4),
        SettingPair::Unresolved(5),
        SettingPair::PartiallyResolved(6, "Left", LiteralSide::ValueLiteral),
        SettingPair::Unresolved(7),
    ]
}

/// マウスボタンペアの登録（9件）。
pub fn register_mouse_button_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sMouseLeftButton", "Mouse1"),
        SettingPair::Literal("sMouseRightButton", "Mouse2"),
        SettingPair::Literal("sMouseMiddleButton", "Wheel"),
        SettingPair::Literal("sMouseButton3", "Button 3"),
        SettingPair::Literal("sMouseButton4", "Button 4"),
        SettingPair::Literal("sMouseButton5", "Button 5"),
        SettingPair::Literal("sMouseButton6", "Button 6"),
        SettingPair::Literal("sMouseButton7", "Button 7"),
        SettingPair::Literal("sMouseButton8", "Button 8"),
    ]
}

/// UI文字列ペアの登録（138件、全て実体未解決）。
pub fn register_ui_string_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Unresolved(0),
        SettingPair::Unresolved(1),
        SettingPair::Unresolved(2),
        SettingPair::Unresolved(3),
        SettingPair::Unresolved(4),
        SettingPair::Unresolved(5),
        SettingPair::Unresolved(6),
        SettingPair::Unresolved(7),
        SettingPair::Unresolved(8),
        SettingPair::Unresolved(9),
        SettingPair::Unresolved(10),
        SettingPair::Unresolved(11),
        SettingPair::Unresolved(12),
        SettingPair::Unresolved(13),
        SettingPair::Unresolved(14),
        SettingPair::Unresolved(15),
        SettingPair::Unresolved(16),
        SettingPair::Unresolved(17),
        SettingPair::Unresolved(18),
        SettingPair::Unresolved(19),
        SettingPair::Unresolved(20),
        SettingPair::Unresolved(21),
        SettingPair::Unresolved(22),
        SettingPair::Unresolved(23),
        SettingPair::Unresolved(24),
        SettingPair::Unresolved(25),
        SettingPair::Unresolved(26),
        SettingPair::Unresolved(27),
        SettingPair::Unresolved(28),
        SettingPair::Unresolved(29),
        SettingPair::Unresolved(30),
        SettingPair::Unresolved(31),
        SettingPair::Unresolved(32),
        SettingPair::Unresolved(33),
        SettingPair::Unresolved(34),
        SettingPair::Unresolved(35),
        SettingPair::Unresolved(36),
        SettingPair::Unresolved(37),
        SettingPair::Unresolved(38),
        SettingPair::Unresolved(39),
        SettingPair::Unresolved(40),
        SettingPair::Unresolved(41),
        SettingPair::Unresolved(42),
        SettingPair::Unresolved(43),
        SettingPair::Unresolved(44),
        SettingPair::Unresolved(45),
        SettingPair::Unresolved(46),
        SettingPair::Unresolved(47),
        SettingPair::Unresolved(48),
        SettingPair::Unresolved(49),
        SettingPair::Unresolved(50),
        SettingPair::Unresolved(51),
        SettingPair::Unresolved(52),
        SettingPair::Unresolved(53),
        SettingPair::Unresolved(54),
        SettingPair::Unresolved(55),
        SettingPair::Unresolved(56),
        SettingPair::Unresolved(57),
        SettingPair::Unresolved(58),
        SettingPair::Unresolved(59),
        SettingPair::Unresolved(60),
        SettingPair::Unresolved(61),
        SettingPair::Unresolved(62),
        SettingPair::Unresolved(63),
        SettingPair::Unresolved(64),
        SettingPair::Unresolved(65),
        SettingPair::Unresolved(66),
        SettingPair::Unresolved(67),
        SettingPair::Unresolved(68),
        SettingPair::Unresolved(69),
        SettingPair::Unresolved(70),
        SettingPair::Unresolved(71),
        SettingPair::Unresolved(72),
        SettingPair::Unresolved(73),
        SettingPair::Unresolved(74),
        SettingPair::Unresolved(75),
        SettingPair::Unresolved(76),
        SettingPair::Unresolved(77),
        SettingPair::Unresolved(78),
        SettingPair::Unresolved(79),
        SettingPair::Unresolved(80),
        SettingPair::Unresolved(81),
        SettingPair::Unresolved(82),
        SettingPair::Unresolved(83),
        SettingPair::Unresolved(84),
        SettingPair::Unresolved(85),
        SettingPair::Unresolved(86),
        SettingPair::Unresolved(87),
        SettingPair::Unresolved(88),
        SettingPair::Unresolved(89),
        SettingPair::Unresolved(90),
        SettingPair::Unresolved(91),
        SettingPair::Unresolved(92),
        SettingPair::Unresolved(93),
        SettingPair::Unresolved(94),
        SettingPair::Unresolved(95),
        SettingPair::Unresolved(96),
        SettingPair::Unresolved(97),
        SettingPair::Unresolved(98),
        SettingPair::Unresolved(99),
        SettingPair::Unresolved(100),
        SettingPair::Unresolved(101),
        SettingPair::Unresolved(102),
        SettingPair::Unresolved(103),
        SettingPair::Unresolved(104),
        SettingPair::Unresolved(105),
        SettingPair::Unresolved(106),
        SettingPair::Unresolved(107),
        SettingPair::Unresolved(108),
        SettingPair::Unresolved(109),
        SettingPair::Unresolved(110),
        SettingPair::Unresolved(111),
        SettingPair::Unresolved(112),
        SettingPair::Unresolved(113),
        SettingPair::Unresolved(114),
        SettingPair::Unresolved(115),
        SettingPair::Unresolved(116),
        SettingPair::Unresolved(117),
        SettingPair::Unresolved(118),
        SettingPair::Unresolved(119),
        SettingPair::Unresolved(120),
        SettingPair::Unresolved(121),
        SettingPair::Unresolved(122),
        SettingPair::Unresolved(123),
        SettingPair::Unresolved(124),
        SettingPair::Unresolved(125),
        SettingPair::Unresolved(126),
        SettingPair::Unresolved(127),
        SettingPair::Unresolved(128),
        SettingPair::Unresolved(129),
        SettingPair::Unresolved(130),
        SettingPair::Unresolved(131),
        SettingPair::Unresolved(132),
        SettingPair::Unresolved(133),
        SettingPair::Unresolved(134),
        SettingPair::Unresolved(135),
        SettingPair::Unresolved(136),
        SettingPair::Unresolved(137),
    ]
}

/// メニューペアの登録（12件、全て実体未解決）。末尾に空スロットへの代入が1件ある。
pub fn register_menu_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Unresolved(0),
        SettingPair::Unresolved(1),
        SettingPair::Unresolved(2),
        SettingPair::Unresolved(3),
        SettingPair::Unresolved(4),
        SettingPair::Unresolved(5),
        SettingPair::Unresolved(6),
        SettingPair::Unresolved(7),
        SettingPair::Unresolved(8),
        SettingPair::Unresolved(9),
        SettingPair::Unresolved(10),
        SettingPair::Unresolved(11),
    ]
}

/// デバイス名ペアの登録（4件）。
pub fn register_device_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sDeviceKeyboard", "Keyboard"),
        SettingPair::Literal("sDeviceMouse", "Mouse"),
        SettingPair::Literal("sDeviceJoystick", "Joystick"),
        SettingPair::Literal("sDeviceGamepad", "Xbox 360 Controller"),
    ]
}

/// 対象種別ペアの登録（19件）。
pub fn register_target_type_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sTargetTypeTake", "Take"),
        SettingPair::Literal("sTargetTypeOpen", "Open"),
        SettingPair::Literal("sTargetTypeSit", "Sit"),
        SettingPair::Literal("sTargetTypeActivate", "Activate"),
        SettingPair::Literal("sTargetTypeSleep", "Sleep"),
        SettingPair::Literal("sTargetTypeRead", "Read"),
        SettingPair::Literal("sTargetTypeTalk", "Talk"),
        SettingPair::Literal("sTargetTypeOpenDoor", "Open"),
        SettingPair::Literal("sTargetTypeHorse", "Ride"),
        SettingPair::Literal("sTargetTypeCrown", "Talk"),
        SettingPair::Literal("sTargetTypeVampire", "Feed/Talk"),
        SettingPair::Literal("sTargetTypeEquip", "Equip"),
        SettingPair::Literal("sTargetTypeUnequip", "Unequip"),
        SettingPair::Literal("sTargetTypeDrink", "Drink"),
        SettingPair::Literal("sTargetTypeEat", "Eat"),
        SettingPair::Literal("sTargetTypeRecharge", "Recharge"),
        SettingPair::Literal("sTargetTypeBrew", "Brew"),
        SettingPair::Literal("sTargetTypeApply", "Apply"),
        SettingPair::Literal("sTargetTypeRepair", "Repair"),
    ]
}

/// ユーザー操作ペアの登録（28件）。
pub fn register_user_action_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sUActnForward", "Forward"),
        SettingPair::Literal("sUActnBack", "Back"),
        SettingPair::Literal("sUActnSldleft", "Strafe Left"),
        SettingPair::Literal("sUActnSldright", "Strafe Right"),
        SettingPair::Literal("sUActnUse", "Attack"),
        SettingPair::Literal("sUActnActivate", "Activate"),
        SettingPair::Literal("sUActnBlock", "Block"),
        SettingPair::Literal("sUActnRdyitem", "Ready/Reload"),
        SettingPair::Literal("sUActnCrouch", "Sneak"),
        SettingPair::Literal("sUActnRun", "Run"),
        SettingPair::Literal("sUActnTogglerun", "Always Run"),
        SettingPair::Literal("sUActnAutomove", "Auto Move"),
        SettingPair::Literal("sUActnJump", "Jump"),
        SettingPair::Literal("sUActnTogglepov", "Change View"),
        SettingPair::Literal("sUActnMenumode", "Pip-Boy"),
        SettingPair::Literal("sUActnRestmenu", "Wait"),
        SettingPair::Literal("sUActnVats", "VATS"),
        SettingPair::Literal("sUActnHotKey1", "Hotkey 1"),
        SettingPair::Literal("sUActnHotKey2", "Hotkey 2"),
        SettingPair::Literal("sUActnHotKey3", "Hotkey 3"),
        SettingPair::Literal("sUActnHotKey4", "Hotkey 4"),
        SettingPair::Literal("sUActnHotKey5", "Hotkey 5"),
        SettingPair::Literal("sUActnHotKey6", "Hotkey 6"),
        SettingPair::Literal("sUActnHotKey7", "Hotkey 7"),
        SettingPair::Literal("sUActnHotKey8", "Hotkey 8"),
        SettingPair::Literal("sUActnQuicksave", "Quicksave"),
        SettingPair::Literal("sUActnQuickload", "Quickload"),
        SettingPair::Literal("sUActnGrab", "Grab"),
    ]
}

/// Xboxボタン表記ペアの登録。
pub fn register_xbox_button_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sXBDPadY", "D-Pad Up / Down"),
        SettingPair::Literal("sXBDPadUp", "D-Pad Up"),
        SettingPair::Literal("sXBDPadDown", "D-Pad Down"),
        SettingPair::Literal("sXBDPadX", "D-Pad Left / Right"),
        SettingPair::Literal("sXBDPadRight", "D-Pad Right"),
        SettingPair::Literal("sXBDPadLeft", "D-Pad Left"),
        SettingPair::Literal("sXBStartBtn", "START"),
        SettingPair::Literal("sXBBackBtn", "Back"),
        SettingPair::Literal("sXBLThumb", "\\\\general_button_ls.dds\\\\"),
        SettingPair::Literal("sXBRThumb", "\\\\general_button_rs.dds\\\\"),
        SettingPair::Literal("sXBABtn", "\\\\general_button_a.dds\\\\"),
        SettingPair::Literal("sXBBBtn", "\\\\general_button_b.dds\\\\"),
        SettingPair::Literal("sXBXBtn", "\\\\general_button_x.dds\\\\"),
        SettingPair::Literal("sXBYBtn", "\\\\general_button_y.dds\\\\"),
        SettingPair::Literal("sXBRBumper", "\\\\general_button_rb.dds\\\\"),
        SettingPair::Literal("sXBLBumper", "\\\\general_button_lb.dds\\\\"),
        SettingPair::Literal("sXBLTrigger", "\\\\general_button_lt.dds\\\\"),
        SettingPair::Literal("sXBRTrigger", "\\\\general_button_rt.dds\\\\"),
        SettingPair::Literal("sXBLThumbY", "the Left Stick Up / Down"),
        SettingPair::Literal("sXBLThumbUp", "the Left Stick Up"),
        SettingPair::Literal("sXBLThumbDown", "the Left Stick Down"),
        SettingPair::Literal("sXBLThumbX", "the Left Stick Left / Right"),
        SettingPair::Literal("sXBLThumbRight", "the Left Stick Right"),
        SettingPair::Literal("sXBLThumbLeft", "the Left Stick Left"),
        SettingPair::Literal("sXBRThumbY", "the Right Stick Up / Down"),
        SettingPair::Literal("sXBRThumbUp", "the Right Stick Up"),
        SettingPair::Literal("sXBRThumbDown", "the Right Stick Down"),
        SettingPair::Literal("sXBRThumbX", "the Right Stick Left / Right"),
        SettingPair::Literal("sXBRThumbRight", "the Right Stick Right"),
        SettingPair::Literal("sXBRThumbLeft", "the Right Stick Left"),
        SettingPair::Literal("sXBUnboundBtn", "<NOT BOUND>"),
    ]
}

/// PS3ボタン表記ペアの登録。
pub fn register_ps3_button_pairs() -> Vec<SettingPair> {
    vec![
        SettingPair::Literal("sPS3DPadY", "D-Pad Up/Down"),
        SettingPair::Literal("sPS3DPadUp", "D-Pad Up"),
        SettingPair::Literal("sPS3DPadDown", "D-Pad Down"),
        SettingPair::Literal("sPS3DPadX", "D-Pad Left/Right"),
        SettingPair::Literal("sPS3DPadRight", "D-Pad Right"),
        SettingPair::Literal("sPS3DPadLeft", "D-Pad Left"),
        SettingPair::Literal("sPS3StartBtn", "Start"),
        SettingPair::Literal("sPS3SelectBtn", "Select"),
        SettingPair::Literal("sPS3L3", "\\\\general_button_ls.dds\\\\"),
        SettingPair::Literal("sPS3R3", "\\\\general_button_rs.dds\\\\"),
        SettingPair::Literal("sPS3Ecks", "\\\\general_button_a.dds\\\\"),
        SettingPair::Literal("sPS3Circle", "\\\\general_button_b.dds\\\\"),
        SettingPair::Literal("sPS3Square", "\\\\general_button_x.dds\\\\"),
        SettingPair::Literal("sPS3Triangle", "\\\\general_button_y.dds\\\\"),
        SettingPair::Literal("sPS3R1", "\\\\general_button_rb.dds\\\\"),
        SettingPair::Literal("sPS3L1", "\\\\general_button_lb.dds\\\\"),
        SettingPair::Literal("sPS3R2", "\\\\general_button_rt.dds\\\\"),
        SettingPair::Literal("sPS3L2", "\\\\general_button_lt.dds\\\\"),
        SettingPair::Literal("sPS3LThumbY", "the Left Stick Up / Down"),
        SettingPair::Literal("sPS3LThumbUp", "the Left Stick Up"),
        SettingPair::Literal("sPS3LThumbDown", "the Left Stick Down"),
        SettingPair::Literal("sPS3LThumbX", "the Left Stick Left / Right"),
        SettingPair::Literal("sPS3LThumbRight", "the Left Stick Right"),
        SettingPair::Literal("sPS3LThumbLeft", "the Left Stick Left"),
        SettingPair::Literal("sPS3RThumbY", "the Right Stick Up / Down"),
        SettingPair::Literal("sPS3RThumbUp", "the Right Stick Up"),
        SettingPair::Literal("sPS3RThumbDown", "the Right Stick Down"),
        SettingPair::Literal("sPS3RThumbX", "the Right Stick Left / Right"),
        SettingPair::Literal("sPS3RThumbRight", "the Right Stick Right"),
        SettingPair::Literal("sPS3RThumbLeft", "the Right Stick Left"),
        SettingPair::Literal("sPS3UnboundBtn", "<NOT BOUND>"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pair_counts() {
        assert_eq!(register_display_pairs().len(), 8);
        assert_eq!(register_mouse_button_pairs().len(), 9);
        assert_eq!(register_ui_string_pairs().len(), 138);
        assert_eq!(register_menu_pairs().len(), 12);
        assert_eq!(register_device_pairs().len(), 4);
        assert_eq!(register_target_type_pairs().len(), 19);
        assert_eq!(register_user_action_pairs().len(), 28);
        assert_eq!(register_xbox_button_pairs().len(), 31);
        assert_eq!(register_ps3_button_pairs().len(), 31);
    }

    #[test]
    fn literal_spot_checks() {
        assert_eq!(
            register_mouse_button_pairs()[0],
            SettingPair::Literal("sMouseLeftButton", "Mouse1")
        );
        assert_eq!(
            register_device_pairs()[3],
            SettingPair::Literal("sDeviceGamepad", "Xbox 360 Controller")
        );
        assert_eq!(
            register_target_type_pairs()[0],
            SettingPair::Literal("sTargetTypeTake", "Take")
        );
    }
}
