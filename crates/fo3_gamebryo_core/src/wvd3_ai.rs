// WV-D3 bundle A continued: the package/target/reference update
// (0x00723ba0).

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// Id remap of a pointer value, form lookup, registry check.
pub const PTR_REMAP: u32 = 0x006c_f0b0;
pub const FORM_LOOKUP: u32 = 0x0045_5190;
pub const REGISTRY_CHECK: u32 = 0x0043_be40;
/// Package apply and the procedure count.
pub const PACKAGE_APPLY: u32 = 0x005a_9540;
pub const PROCEDURE_COUNT: u32 = 0x0078_b910;
/// Reference apply.
pub const REF_APPLY: u32 = 0x004e_6a90;
/// Package and reference projections (named seams).
pub const PKG_OF: u32 = 0xFFFF_00f9;
pub const REFR_OF: u32 = 0xFFFF_00fa;

/// 0x00723ba0 - update the owner's package, target and reference:
/// when the flags byte (+0x14) has bit 0, remap the package
/// pointer value itself (0x006cf0b0 with the package id as the
/// argument) and replace the package with the projection of the
/// looked-up form (0x00455190, named seam), or zero for a zero id.
/// Otherwise, when a package exists and the registry accepts its
/// ref-id word (modelled at package +0x0c; 0x0043be40), call the
/// package's virtual at byte offset 0x64 with the argument. When a
/// package then exists: when its procedure word (+0x18) is -1,
/// apply it (0x005a9540 with 0); increment its refcount word
/// (modelled at +0x80); count the procedure's steps (0x0078b910)
/// and clamp the owner's index word (+0x0c) to count - 1 when it
/// reaches the count. When a target exists (word +0x04), call its
/// virtual at byte offset 0x14 with the argument. Replace the
/// reference (word +0x08) with the projection of the form looked
/// up by its own pointer value (named seam), or zero; when a
/// reference then exists, apply it (0x004e6a90 with 1).
pub fn und_723ba0(
    seam: Seam,
    owner: &mut Obj,
    packages: &mut [Obj],
    targets: &mut [Obj],
    refs: &mut [Obj],
    remap: &mut Obj,
    registry: &mut Obj,
    arg_id: i64,
) {
    let flags = owner.byte(0x14);
    let mut package_id = owner.word(0x00) as i64;
    if flags & 1 != 0 {
        let id = seam_call(seam, PTR_REMAP, remap, &[package_id]);
        package_id = if id != 0 {
            let form = seam_call(seam, FORM_LOOKUP, owner, &[id]);
            seam_call(seam, PKG_OF, owner, &[form])
        } else {
            0
        };
        owner.set_word(0x00, package_id as u32);
    } else if package_id != 0 {
        let ref_id = packages[(package_id - 1) as usize].word(0x0c) as i64;
        if seam_call(seam, REGISTRY_CHECK, registry, &[ref_id]) != 0 {
            vdispatch(seam, &mut packages[(package_id - 1) as usize], 0x64, &[arg_id]);
        }
    }
    if package_id != 0 {
        let package = &mut packages[(package_id - 1) as usize];
        if package.word(0x18) as i32 == -1 {
            seam_call(seam, PACKAGE_APPLY, package, &[0]);
        }
        let refs_count = package.word(0x80);
        package.set_word(0x80, refs_count + 1);
        let procedure = package.word(0x18) as i64;
        let count = seam_call(seam, PROCEDURE_COUNT, package, &[procedure]);
        let index = owner.word(0x0c) as i64;
        if index >= count {
            owner.set_word(0x0c, (count - 1) as u32);
        }
    }
    let target_id = owner.word(0x04) as i64;
    if target_id != 0 {
        vdispatch(seam, &mut targets[(target_id - 1) as usize], 0x14, &[arg_id]);
    }
    let mut ref_id = owner.word(0x08) as i64;
    if ref_id != 0 {
        let form = seam_call(seam, FORM_LOOKUP, owner, &[ref_id]);
        ref_id = seam_call(seam, REFR_OF, owner, &[form]);
        owner.set_word(0x08, ref_id as u32);
    }
    if ref_id != 0 {
        seam_call(seam, REF_APPLY, &mut refs[(ref_id - 1) as usize], &[1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_index() {
        let mut seam = |c: u32, _o: &mut Obj, _a: &[i64]| -> i64 {
            if c == PROCEDURE_COUNT { 3 } else { 0 }
        };
        let mut owner = Obj::new(None);
        owner.set_word(0x00, 1);
        owner.set_word(0x0c, 9);
        let mut packages = vec![Obj::new(None)];
        let (mut targets, mut refs) = (Vec::new(), Vec::new());
        let (mut remap, mut registry) = (Obj::new(None), Obj::new(None));
        und_723ba0(&mut seam, &mut owner, &mut packages, &mut targets, &mut refs, &mut remap, &mut registry, 0);
        assert_eq!(owner.word(0x0c), 2);
    }
}
