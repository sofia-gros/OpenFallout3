//! Menu and tile class identifiers: every menu class and
//! the image tile class carries a virtual member that returns
//! its own identifier in the shared tile/menu identifier space.
//! The identifiers are the values the originals return, one per
//! class, in the 1001..=1060 menu range (and 902 for the image
//! tile).

/// Image tile state (RTTI class TileImage). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TileImageState;

impl TileImageState {
    /// Constant integer member: returns 902.
    pub fn constant_int_902(&self) -> i32 {
        902
    }
}

/// Tutorial menu state (RTTI class TutorialMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TutorialMenuState;

impl TutorialMenuState {
    /// Constant integer member: returns 1059.
    pub fn constant_int_1059(&self) -> i32 {
        1059
    }
}

/// Quantity menu state (RTTI class QuantityMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct QuantityMenuState;

impl QuantityMenuState {
    /// Constant integer member: returns 1016.
    pub fn constant_int_1016(&self) -> i32 {
        1016
    }
}

/// Text edit menu state (RTTI class TextEditMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct TextEditMenuState;

impl TextEditMenuState {
    /// Constant integer member: returns 1051.
    pub fn constant_int_1051(&self) -> i32 {
        1051
    }
}

/// Surgery menu state (RTTI class SurgeryMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct SurgeryMenuState;

impl SurgeryMenuState {
    /// Constant integer member: returns 1054.
    pub fn constant_int_1054(&self) -> i32 {
        1054
    }
}

/// SPECIAL book menu state (RTTI class SPECIALBookMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct SpecialBookMenuState;

impl SpecialBookMenuState {
    /// Constant integer member: returns 1060.
    pub fn constant_int_1060(&self) -> i32 {
        1060
    }
}

/// Stats menu state (RTTI class StatsMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct StatsMenuState;

impl StatsMenuState {
    /// Constant integer member: returns 1003.
    pub fn constant_int_1003(&self) -> i32 {
        1003
    }
}

/// VATS menu state (RTTI class VATSMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct VatsMenuState;

impl VatsMenuState {
    /// Constant integer member: returns 1056.
    pub fn constant_int_1056(&self) -> i32 {
        1056
    }
}

/// Barter menu state (RTTI class BarterMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct BarterMenuState;

impl BarterMenuState {
    /// Constant integer member: returns 1053.
    pub fn constant_int_1053(&self) -> i32 {
        1053
    }
}

/// Book menu state (RTTI class BookMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct BookMenuState;

impl BookMenuState {
    /// Constant integer member: returns 1026.
    pub fn constant_int_1026(&self) -> i32 {
        1026
    }
}

/// Character generation menu state (RTTI class CharGenMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct CharGenMenuState;

impl CharGenMenuState {
    /// Constant integer member: returns 1048.
    pub fn constant_int_1048(&self) -> u32 {
        1048
    }
}

/// Computers menu state (RTTI class ComputersMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct ComputersMenuState;

impl ComputersMenuState {
    /// Constant integer member: returns 1057.
    pub fn constant_int_1057(&self) -> i32 {
        1057
    }
}

/// Container menu state (RTTI class ContainerMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct ContainerMenuState;

impl ContainerMenuState {
    /// Constant integer member: returns 1008.
    pub fn constant_int_1008(&self) -> i32 {
        1008
    }
}

/// Credits menu state (RTTI class CreditsMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct CreditsMenuState;

impl CreditsMenuState {
    /// Constant integer member: returns 1047.
    pub fn constant_int_1047(&self) -> i32 {
        1047
    }
}

/// Dialog menu state (RTTI class DialogMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct DialogMenuState;

impl DialogMenuState {
    /// Constant integer member: returns 1009.
    pub fn constant_int_1009(&self) -> i32 {
        1009
    }
}

/// Hacking menu state (RTTI class HackingMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct HackingMenuState;

impl HackingMenuState {
    /// Constant integer member: returns 1055.
    pub fn constant_int_1055(&self) -> i32 {
        1055
    }
}

/// HUD main menu state (RTTI class HUDMainMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct HudMainMenuState;

impl HudMainMenuState {
    /// Constant integer member: returns 1004.
    pub fn constant_int_1004(&self) -> i32 {
        1004
    }
}

/// Inventory menu state (RTTI class InventoryMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct InventoryMenuState;

impl InventoryMenuState {
    /// Constant integer member: returns 1002.
    pub fn constant_int_1002(&self) -> i32 {
        1002
    }
}

/// Level up menu state (RTTI class LevelUpMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct LevelUpMenuState;

impl LevelUpMenuState {
    /// Constant integer member: returns 1027.
    pub fn constant_int_1027(&self) -> i32 {
        1027
    }
}

/// Loading menu state (RTTI class LoadingMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct LoadingMenuState;

impl LoadingMenuState {
    /// Constant integer member: returns 1007.
    pub fn constant_int_1007(&self) -> i32 {
        1007
    }
}

/// Lock pick menu state (RTTI class LockPickMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct LockPickMenuState;

impl LockPickMenuState {
    /// Constant integer member: returns 1014.
    pub fn constant_int_1014(&self) -> i32 {
        1014
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_identifiers() {
        assert_eq!(TileImageState.constant_int_902(), 902);
        assert_eq!(TutorialMenuState.constant_int_1059(), 1059);
        assert_eq!(QuantityMenuState.constant_int_1016(), 1016);
        assert_eq!(TextEditMenuState.constant_int_1051(), 1051);
        assert_eq!(SurgeryMenuState.constant_int_1054(), 1054);
        assert_eq!(SpecialBookMenuState.constant_int_1060(), 1060);
        assert_eq!(StatsMenuState.constant_int_1003(), 1003);
        assert_eq!(VatsMenuState.constant_int_1056(), 1056);
        assert_eq!(BarterMenuState.constant_int_1053(), 1053);
        assert_eq!(BookMenuState.constant_int_1026(), 1026);
        assert_eq!(CharGenMenuState.constant_int_1048(), 1048);
        assert_eq!(ComputersMenuState.constant_int_1057(), 1057);
        assert_eq!(ContainerMenuState.constant_int_1008(), 1008);
        assert_eq!(CreditsMenuState.constant_int_1047(), 1047);
        assert_eq!(DialogMenuState.constant_int_1009(), 1009);
        assert_eq!(HackingMenuState.constant_int_1055(), 1055);
        assert_eq!(HudMainMenuState.constant_int_1004(), 1004);
        assert_eq!(InventoryMenuState.constant_int_1002(), 1002);
        assert_eq!(LevelUpMenuState.constant_int_1027(), 1027);
        assert_eq!(LoadingMenuState.constant_int_1007(), 1007);
        assert_eq!(LockPickMenuState.constant_int_1014(), 1014);
    }
}

/// Map menu state (RTTI class MapMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct MapMenuState;

impl MapMenuState {
    /// Constant integer member: returns 1023.
    pub fn constant_int_1023(&self) -> i32 {
        1023
    }
}
/// Message menu state (RTTI class MessageMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct MessageMenuState;

impl MessageMenuState {
    /// Constant integer member: returns 1001.
    pub fn constant_int_1001(&self) -> i32 {
        1001
    }
}
/// Race/sex menu state (RTTI class RaceSexMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct RaceSexMenuState;

impl RaceSexMenuState {
    /// Constant integer member: returns 1036.
    pub fn constant_int_1036(&self) -> i32 {
        1036
    }
}
/// Repair menu state (RTTI class RepairMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct RepairMenuState;

impl RepairMenuState {
    /// Constant integer member: returns 1035.
    pub fn constant_int_1035(&self) -> u32 {
        1035
    }
}
/// Repair services menu state (RTTI class RepairServicesMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct RepairServicesMenuState;

impl RepairServicesMenuState {
    /// Constant integer member: returns 1058.
    pub fn constant_int_1058(&self) -> i32 {
        1058
    }
}
/// Sleep/wait menu state (RTTI class SleepWaitMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct SleepWaitMenuState;

impl SleepWaitMenuState {
    /// Constant integer member: returns 1012.
    pub fn constant_int_1012(&self) -> i32 {
        1012
    }
}
/// Start menu state (RTTI class StartMenu). Its proven
/// member is a constant return, so no field is proven yet.
#[derive(Debug, Clone, Copy, Default)]
pub struct StartMenuState;

impl StartMenuState {
    /// Constant integer member: returns 1013.
    pub fn constant_int_1013(&self) -> i32 {
        1013
    }
}
#[cfg(test)]
mod acc5_tests {
    use super::*;

    #[test]
    fn acc5_menu_identifiers() {
        assert_eq!(MapMenuState.constant_int_1023(), 1023);
        assert_eq!(MessageMenuState.constant_int_1001(), 1001);
        assert_eq!(RaceSexMenuState.constant_int_1036(), 1036);
        assert_eq!(RepairMenuState.constant_int_1035(), 1035u32);
        assert_eq!(RepairServicesMenuState.constant_int_1058(), 1058);
        assert_eq!(SleepWaitMenuState.constant_int_1012(), 1012);
        assert_eq!(StartMenuState.constant_int_1013(), 1013);
    }
}

/// 原典 `Interface::MenuID` 定数表 (`fallout/interface/interface.cpp:53-83`)。
pub mod menu_id {
    pub const CONSOLE_MENU: i32 = 3;
    pub const AUDIO_MENU: i32 = 1017;
    pub const VIDEO_MENU: i32 = 1018;
    pub const GAMEPLAY_MENU: i32 = 1020;
    pub const BIRTH_SIGN_MENU: i32 = 1029;
    pub const ITEM_MOD_MENU: i32 = 1061;
    pub const LAST_MENU: i32 = 1084;
}

