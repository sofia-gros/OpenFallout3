// WV-D3 continuation: one routine (0x0072fc10).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

pub const RACE_INFO: u32 = 0x005a_50b0;
pub const PKG_A: u32 = 0x006f_ef60;
pub const PKG_B: u32 = 0x0071_33e0;
pub const PKG_C: u32 = 0x006f_8e10;
pub const PKG_D: u32 = 0x0076_5440;
pub const PKG_E: u32 = 0x0070_34e0;
pub const ACTOR_PKG: u32 = 0x0075_6290;
pub const PKG_CHECK: u32 = 0x006f_8d70;

/// 0x0072fc10 - prepare a package for the actor: take the race
/// (virtual at byte offset 0x278) and its info (0x005a50b0).
/// When the info's byte at +0x11 is clear, the actor's level
/// (short at +0x2bc) reaches the info's threshold (u16 at
/// +0x12) and a process exists (virtual at byte offset 0x148):
/// take the process's weapon (word at +0x08); when it exists
/// and its type byte (+0x04) is 0x28: with the weapon type byte
/// (+0xf4) - ranged ((type - 3) <= 9 as unsigned) and not a gun
/// (type in 3..=9) - run the package calls 0x006fef60 (with 0)
/// and 0x007133e0 (with (weapon, 1, 0, 0, 0, 1)). Then always:
/// the package calls 0x006f8e10, 0x00765440 (with 0.0) and
/// 0x007034e0 (with (0, 0, 0)); clear the package's byte at
/// +0x119; this virtual at byte offset 0x390 with the package;
/// the actor call 0x00756290 with the package; this virtual at
/// byte offset 0x64c with true; and when the package check
/// (0x006f8d70) fails, this virtual at byte offset 0x290 with
/// the package. The package is passed as its premise id in the
/// virtual argument lists.
pub fn und_72fc10(
    seam: Seam,
    this: &mut Obj,
    races: &mut [Obj],
    infos: &[Obj],
    processes: &[Obj],
    forms: &[Obj],
    package: &mut Obj,
    package_id: i64,
) {
    let race = vdispatch(seam, this, 0x278, &[]);
    let info = if race != 0 {
        seam_call(seam, RACE_INFO, &mut races[(race - 1) as usize], &[])
    } else {
        0
    };
    let process = vdispatch(seam, this, 0x148, &[]);
    if info != 0 {
        let inf = &infos[(info - 1) as usize];
        let level = this.u16_at(0x2bc) as i64;
        if inf.byte(0x11) == 0 && level >= inf.u16_at(0x12) as i64 && process != 0 {
            let weapon = processes[(process - 1) as usize].word(0x08) as i64;
            if weapon != 0 && forms[(weapon - 1) as usize].byte(0x04) == 0x28 {
                let wt = forms[(weapon - 1) as usize].byte(0xf4);
                let ranged = wt.wrapping_sub(3) <= 9;
                let gun = (3..=9).contains(&wt);
                if ranged && !gun {
                    seam_call(seam, PKG_A, package, &[0]);
                    seam_call(seam, PKG_B, package, &[weapon, 1, 0, 0, 0, 1]);
                }
            }
        }
    }
    seam_call(seam, PKG_C, package, &[]);
    seam_call(seam, PKG_D, package, &[0]);
    seam_call(seam, PKG_E, package, &[0, 0, 0]);
    package.set_byte(0x119, 0);
    vdispatch(seam, this, 0x390, &[package_id]);
    seam_call(seam, ACTOR_PKG, this, &[package_id]);
    vdispatch(seam, this, 0x64c, &[1]);
    if seam_call(seam, PKG_CHECK, package, &[]) == 0 {
        vdispatch(seam, this, 0x290, &[package_id]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fc10_no_race() {
        let mut seam = |_c: u32, _o: &mut Obj, _a: &[i64]| -> i64 { 0 };
        let mut this = Obj::new(None);
        let mut races: Vec<Obj> = Vec::new();
        let infos: Vec<Obj> = Vec::new();
        let processes: Vec<Obj> = Vec::new();
        let forms: Vec<Obj> = Vec::new();
        let mut package = Obj::new(None);
        und_72fc10(&mut seam, &mut this, &mut races, &infos, &processes, &forms, &mut package, 1);
        assert_eq!(package.byte(0x119), 0);
    }
}
