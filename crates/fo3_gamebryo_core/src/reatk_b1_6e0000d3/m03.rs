//! 0x006f85a0 (build and install a dialogue package for the interact target).

#[derive(Clone, Default)]
pub struct PackageSource {
    pub flag20: bool,
    pub value_3ce0: bool,
    pub value: u32,
    pub flag1: bool,
    pub flag2: bool,
    pub unk34: i32,
    pub descriptor: u32,
    pub topic_key: u32,
    pub value_3cc0: u32,
    pub value_3d00: u32,
    pub extra_4020: Option<u32>,
}

#[derive(Clone, Default)]
pub struct InteractWorld {
    pub current: Option<u32>,
    pub reference: Option<u32>,
    pub ref_is_actor: bool,
    pub ref_type: u32,
    pub extra_owner: Option<u32>,
    pub target_has_process: bool,
    pub target_is_self: bool,
    pub target_is_player: bool,
    pub target_busy: bool,
    pub mode: i32,
    pub self_id: u32,
    pub player_id: u32,
}

pub trait InteractSeam {
    fn stop_current(&mut self);
    fn extra_lookup(&mut self, reference: u32);
    fn start_package(&mut self, actor: u32);
    fn stop_action(&mut self, target: u32);
    fn reset_state(&mut self);
    fn set_look_enabled(&mut self, on: bool);
    fn set_look_target(&mut self, target: u32);
    fn make_package(&mut self, owner: Option<u32>, self_id: u32, target: u32, flag: bool) -> u32;
    fn pkg_5a7510(&mut self, pkg: u32);
    fn pkg_5a85f0(&mut self, pkg: u32, v: i32);
    fn pkg_set_flag(&mut self, pkg: u32, bit: i32, on: bool);
    fn pkg_set_type(&mut self, pkg: u32, v: i32);
    fn pkg_5a3bc0(&mut self, pkg: u32, descriptor: u32);
    fn pkg_set_value8c(&mut self, pkg: u32, v: u32);
    fn pkg_5a7860(&mut self, pkg: u32, v: u32);
    fn make_location(&mut self, target: u32, topic_key: u32);
    fn pkg_5a40f0(&mut self, pkg: u32);
    fn pkg_5a3e10(&mut self, pkg: u32, v: u32);
    fn pkg_5a3f10(&mut self, pkg: u32, v: u32);
    fn pkg_5a3d90(&mut self, pkg: u32, v: u32);
    fn pkg_5a3e90(&mut self, pkg: u32, v: bool);
    fn refresh(&mut self);
    fn set_forced_package(&mut self, pkg: u32);
    fn clear_packages(&mut self, actor: u32);
    fn install(&mut self, pkg: u32, a: bool, b: bool);
    fn set_mode(&mut self, v: i32);
    fn set_interact_target(&mut self, target: u32);
    fn set_self_interact_target(&mut self, target: u32);
    fn target_install_default(&mut self, target: u32);
    fn target_set_interact_target(&mut self, target: u32);
    fn target_set_talk_state(&mut self, target: u32, v: i32);
    fn set_talk_state_self(&mut self, v: i32);
    fn evaluate_target(&mut self) -> u32;
    fn pkg_set_evaluation(&mut self, pkg: u32, v: u32);
}

/// 0x006f85a0. Returns the trace's bool result.
pub fn install_dialogue_package(
    self_id: u32,
    w: &InteractWorld,
    source: &PackageSource,
    fx: &mut dyn InteractSeam,
) -> bool {
    fx.stop_current();
    if w.current.is_none() {
        fx.start_package(self_id);
    }
    let reference = match w.reference {
        None => return false,
        Some(r) => r,
    };
    let mut owner: Option<u32> = None;
    let target;
    if w.ref_is_actor {
        target = reference;
    } else if w.ref_type == 0x16 {
        // Extra-list lookup resolves the owning actor.
        fx.extra_lookup(reference);
        target = match w.extra_owner {
            Some(o) => o,
            None => return false,
        };
        owner = Some(target);
    } else {
        return false;
    }
    if !w.target_has_process {
        return false;
    }
    if !w.target_is_self {
        fx.stop_action(target);
    }
    let value = source.value;
    fx.reset_state();
    if !source.flag20 && !source.value_3ce0 {
        fx.set_look_enabled(true);
        fx.set_look_target(target);
    }
    let package = fx.make_package(owner, self_id, target, source.unk34 == 0);
    fx.pkg_5a7510(package);
    fx.pkg_5a85f0(package, 0x1c);
    fx.pkg_set_flag(package, 2, source.flag1);
    fx.pkg_set_flag(package, 4, source.flag2);
    fx.pkg_set_type(package, 10);
    fx.pkg_5a3bc0(package, source.descriptor);
    fx.pkg_set_value8c(package, value);
    if let Some(extra) = source.extra_4020 {
        fx.pkg_5a7860(package, extra);
    }
    fx.make_location(target, source.topic_key);
    fx.pkg_5a40f0(package);
    fx.pkg_5a3e10(package, source.value_3cc0);
    fx.pkg_5a3f10(package, source.value_3d00);
    fx.pkg_5a3d90(package, source.value);
    fx.pkg_5a3e90(package, source.value_3ce0);
    fx.refresh();
    fx.set_forced_package(package);
    fx.clear_packages(self_id);
    fx.install(package, false, true);
    if w.mode != 1 {
        fx.set_mode(1);
    }
    fx.set_interact_target(target);
    fx.set_self_interact_target(target);
    if source.value_3cc0 == 0 && source.extra_4020.is_none() {
        if !w.target_is_player && !w.target_is_self {
            fx.clear_packages(target);
            fx.target_install_default(target);
            fx.target_set_interact_target(target);
            fx.target_set_talk_state(target, 1);
            // The target's own interact target becomes this actor (recorded by the seam).
            fx.set_interact_target(self_id);
        } else if !w.target_busy && !w.target_is_player && !w.target_is_self {
            fx.set_talk_state_self(3);
            return true;
        }
    }
    let evaluation = fx.evaluate_target();
    fx.pkg_set_evaluation(package, evaluation);
    true
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct InteractFx {
    pub evaluation: u32,
    pub log: Vec<String>,
}

impl InteractSeam for InteractFx {
    fn stop_current(&mut self) { self.log.push("stopcurrent".into()); }
    fn extra_lookup(&mut self, reference: u32) { self.log.push(format!("extralookup:{reference}")); }
    fn start_package(&mut self, actor: u32) { self.log.push(format!("startpackage:{actor}")); }
    fn stop_action(&mut self, target: u32) { self.log.push(format!("stopaction:{target}")); }
    fn reset_state(&mut self) { self.log.push("resetstate".into()); }
    fn set_look_enabled(&mut self, on: bool) { self.log.push(format!("lookon:{on}")); }
    fn set_look_target(&mut self, target: u32) { self.log.push(format!("looktarget:{target}")); }
    fn make_package(&mut self, _owner: Option<u32>, _self_id: u32, _target: u32, _flag: bool) -> u32 { self.log.push("makepackage".into()); 50 }
    fn pkg_5a7510(&mut self, pkg: u32) { self.log.push(format!("pkg5a7510:{pkg}")); }
    fn pkg_5a85f0(&mut self, pkg: u32, v: i32) { self.log.push(format!("pkg5a85f0:{pkg}:{v}")); }
    fn pkg_set_flag(&mut self, pkg: u32, bit: i32, on: bool) { self.log.push(format!("pkgflag:{pkg}:{bit}:{on}")); }
    fn pkg_set_type(&mut self, pkg: u32, v: i32) { self.log.push(format!("pkgtype:{pkg}:{v}")); }
    fn pkg_5a3bc0(&mut self, pkg: u32, d: u32) { self.log.push(format!("pkg5a3bc0:{pkg}:{d}")); }
    fn pkg_set_value8c(&mut self, pkg: u32, v: u32) { self.log.push(format!("pkgvalue8c:{pkg}:{v}")); }
    fn pkg_5a7860(&mut self, pkg: u32, v: u32) { self.log.push(format!("pkg5a7860:{pkg}:{v}")); }
    fn make_location(&mut self, target: u32, topic_key: u32) { self.log.push(format!("makelocation:{target}:{topic_key}")); }
    fn pkg_5a40f0(&mut self, pkg: u32) { self.log.push(format!("pkg5a40f0:{pkg}")); }
    fn pkg_5a3e10(&mut self, pkg: u32, v: u32) { self.log.push(format!("pkg5a3e10:{pkg}:{v}")); }
    fn pkg_5a3f10(&mut self, pkg: u32, v: u32) { self.log.push(format!("pkg5a3f10:{pkg}:{v}")); }
    fn pkg_5a3d90(&mut self, pkg: u32, v: u32) { self.log.push(format!("pkg5a3d90:{pkg}:{v}")); }
    fn pkg_5a3e90(&mut self, pkg: u32, v: bool) { self.log.push(format!("pkg5a3e90:{pkg}:{v}")); }
    fn refresh(&mut self) { self.log.push("refresh".into()); }
    fn set_forced_package(&mut self, pkg: u32) { self.log.push(format!("forcedpkg:{pkg}")); }
    fn clear_packages(&mut self, actor: u32) { self.log.push(format!("clearpackages:{actor}")); }
    fn install(&mut self, pkg: u32, a: bool, b: bool) { self.log.push(format!("install:{pkg}:{a}:{b}")); }
    fn set_mode(&mut self, v: i32) { self.log.push(format!("setmode:{v}")); }
    fn set_interact_target(&mut self, target: u32) { self.log.push(format!("interacttarget:{target}")); }
    fn set_self_interact_target(&mut self, target: u32) { self.log.push(format!("selfinteracttarget:{target}")); }
    fn target_install_default(&mut self, target: u32) { self.log.push(format!("targetinstalldefault:{target}")); }
    fn target_set_interact_target(&mut self, target: u32) { self.log.push(format!("targetinteracttarget:{target}")); }
    fn target_set_talk_state(&mut self, target: u32, v: i32) { self.log.push(format!("targettalkstate:{v}")); let _ = target; }
    fn set_talk_state_self(&mut self, v: i32) { self.log.push(format!("selftalkstate:{v}")); }
    fn evaluate_target(&mut self) -> u32 { self.evaluation }
    fn pkg_set_evaluation(&mut self, _pkg: u32, v: u32) { self.log.push(format!("pkgeval:{v}")); }
}
