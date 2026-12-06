//! B100: 反射オブジェクト間の変換・コピー群（バージョン変換系）。
//! フィールドモデルは `b100_refl::ReflObj`。未モデル化 callee（型引き・変換表・
//! アロケータ等）は名前つきシームとして分離した。下書きであり PASS は自己認証しない。

use crate::b100_atoms;
use crate::b100_refl::ReflObj;

/// VA 00936410: autoComputeSecondGeneratorWeight を f32≠0 の bool へ変換して書く。
pub fn convert_auto_weight(src: &ReflObj, dst: &mut ReflObj) {
    let v = src.get_f32("autoComputeSecondGeneratorWeight") != 0.0;
    dst.set_i8("autoComputeSecondGeneratorWeight", v as i8);
}

/// VA 00934330: sync / autoComputeSecondGeneratorWeight の bool を flags ワードの
/// ビット0 / ビット1 へ立てる（クリアはしない）。
pub fn sync_flags(sync_owner: &ReflObj, flags_owner: &mut ReflObj) {
    if sync_owner.get_i8("sync") != 0 {
        let w = flags_owner.get_i32("flags");
        flags_owner.set_i32("flags", w | 1);
    }
    if sync_owner.get_i8("autoComputeSecondGeneratorWeight") != 0 {
        let w = flags_owner.get_i32("flags");
        flags_owner.set_i32("flags", w | 2);
    }
}

/// VA 00936480: flags 先頭要素のビット4 を取り出して 0/1 の u16 として書く。
/// 元実装は (signed char)(value & 0x10) >> 4 という演算順序。
pub fn extract_flag_bit4(src: &ReflObj, dst: &mut ReflObj) {
    let value = src.get_i32("flags") as u16;
    let shifted = ((value & 0x10) as i8) >> 4;
    dst.set_i32("flags", shifted as u16 as i32);
}

/// VA 009334b0: flags をコピーし、hidden なら 0x800 を立てる。
pub fn copy_flags_hidden(src: &ReflObj, dst: &mut ReflObj, hidden: bool) {
    let mut v = src.get_i32("flags");
    if hidden {
        v |= 0x800;
    }
    dst.set_i32("flags", v);
}

/// VA 009346f0: enterNotifyEvent / exitNotifyEvent を両方 -1 にする（元オブジェクトは不使用）。
pub fn reset_notify_events(new_object: &mut ReflObj) {
    new_object.set_i32("enterNotifyEvent", -1);
    new_object.set_i32("exitNotifyEvent", -1);
}

/// VA 00933ca0: enabledChildren の u32×8 を全て !0 にする。
pub fn reset_enabled_children(object: &mut ReflObj) {
    object.set_i32s("enabledChildren", vec![-1; 8]);
}

/// VA 009343b0: filename を animationName へコピーし、continueMotionAtEnd が
/// 非0なら flags へ 1 を書く。
pub fn copy_filename_and_flag(obj: &ReflObj, other: &mut ReflObj) {
    let filename = obj.get_ptr("filename");
    other.set_ptr("animationName", filename);
    if obj.get_i8("continueMotionAtEnd") != 0 {
        other.set_i8("flags", 1);
    }
}

/// VA 00934680: reachReferenceBoneIdx を mirrorIndex と boneIndex の両方へ書き、
/// isHandEnabled 要素の mirrored / enabled を 1 にする。
pub fn copy_reach_bone(src_owner: &ReflObj, dst_owner: &mut ReflObj) {
    let bone = src_owner.get_i32("reachReferenceBoneIdx");
    dst_owner
        .sub_mut("reachReferenceBoneIdx")
        .set_i32("mirrorIndex", bone);
    // 注: 元実装は同一要素へ mirrorIndex と boneIndex の順に書く
    let elem = dst_owner.sub_mut("reachReferenceBoneIdx");
    elem.set_i32("boneIndex", bone);
    let hand = dst_owner.sub_mut("isHandEnabled");
    hand.set_i32("mirrored", 1);
    hand.set_i32("enabled", 1);
}

/// VA 009349f0: keyframedBones の i32 配列の各値をビット集合へ立てる。
/// ビット集合の容量拡張はシーム（grow）が担う（元実装の FUN_009b2130 相当）。
pub fn keyframed_bones_to_bits(
    from: &ReflObj,
    to: &mut ReflObj,
    bits: &mut Vec<u32>,
    capacity_flags: &mut i32,
    grow: &mut dyn FnMut(&mut Vec<u32>, &mut i32, i32),
) {
    let src = from.get_i32s("keyframedBones");
    let n = src.len() as i32;
    let mut i = 0;
    while i < n {
        let bit = src[i as usize];
        // BitArray::Set 要素: 容量不足なら bit+1 まで拡張
        if bit >= (*capacity_flags & 0x7fff_ffff) {
            grow(bits, capacity_flags, bit + 1);
        }
        let w = (bit >> 5) as usize;
        if w >= bits.len() {
            bits.resize(w + 1, 0);
        }
        bits[w] |= 1u32 << (bit & 0x1f);
        i += 1;
    }
    to.set_i32s("keyframedBones", bits.iter().map(|w| *w as i32).collect());
}

/// VA 00934950: lowerBodyBones の各インデックスを keyframedBones ビット集合へ立てる。
/// 容量チェックは 0x7fffffff マスク、拡張はシーム。
pub fn lower_bones_to_bits(
    first: &ReflObj,
    second: &ReflObj,
    bits: &mut Vec<u32>,
    capacity_flags: i32,
    grow: &mut dyn FnMut(&mut Vec<u32>, i32),
) {
    let _ = second;
    let indices = first.get_i32s("lowerBodyBones");
    for index in indices {
        if index >= (capacity_flags & 0x7fff_ffff) {
            grow(bits, index + 1);
        }
        let slot = (index >> 5) as usize;
        if slot >= bits.len() {
            bits.resize(slot + 1, 0);
        }
        bits[slot] |= 1u32 << (index & 31);
    }
}

/// VA 00934a90: 値配列とインデックス配列から (index, value) ペア配列を組み立てる。
/// 出力配列は新規構築（元実装の placement new 相当）として空から作る。
pub fn build_index_value_pairs(old_obj: &ReflObj, new_obj: &mut ReflObj) {
    let values = old_obj.get_f32s("values");
    let indices = old_obj.get_i32s("indices");
    let mut out_idx: Vec<i32> = Vec::new();
    let mut out_val: Vec<f32> = Vec::new();
    let n = values.len();
    for i in 0..n {
        out_idx.push(indices[i]);
        out_val.push(values[i]);
    }
    let pairs = new_obj.sub_mut("pairs");
    pairs.set_i32s("indices", out_idx);
    pairs.set_f32s("values", out_val);
}

/// VA 009348e0: Vec4 を2つの Vec4（first / second）へ複製する。
pub fn duplicate_vec4(a: &ReflObj, b: &mut ReflObj) {
    let v = a.get_v4("value");
    b.sub_mut("pair").set_v4("first", v);
    b.sub_mut("pair").set_v4("second", v);
}

/// VA 00934d80 / 00934e00 共通形: 両側が有効な場合に両方の生スロットを 0 にする。
/// 00934d80 は (second, first)、00934e00 は (destination, source) の順で構築するが
/// 計算トレースは同一である。
pub fn clear_pair_if_valid(a: &mut ReflObj, a_name: &str, b: &mut ReflObj, b_name: &str) {
    if a.valid(a_name) && b.valid(b_name) {
        b.set_i32(b_name, 0);
        a.set_i32(a_name, 0);
    }
}

/// VA 0093c920: 3フィールドが有効な場合、第三の値を符号反転して第一へ、
/// そのまま第二へ書く。
pub fn transfer_negated(
    source: &ReflObj,
    src_name: &str,
    destination: &mut ReflObj,
    first_name: &str,
    second_name: &str,
) {
    if destination.valid(first_name) && destination.valid(second_name) && source.valid(src_name) {
        let v = source.get_f32(src_name);
        destination.set_f32(first_name, -v);
        destination.set_f32(second_name, v);
    }
}

/// VA 0093cdd0: 2回のメンバー転送シーム呼び出しの後、有効な場合に
/// src の i32 を dst の生スロットへコピーする。
pub fn transfer_with_reader(
    a: &ReflObj,
    b: &mut ReflObj,
    copy_member: &mut dyn FnMut(&ReflObj, &mut ReflObj),
) {
    copy_member(a, b);
    copy_member(a, b);
    if a.valid("value") && b.valid("value") {
        let v = a.get_i32("value");
        b.set_i32("value", v);
    }
}

/// VA 0093d190: initialTransform の 12 要素を順序指定で 0 にし、
/// lockTranslation を a から b へコピーする（各段で有効性を確認）。
pub fn clear_transform_and_copy_lock(a: &mut ReflObj, b: &mut ReflObj) {
    if a.valid("initialTransform") {
        let mut m = a.get_f32s("initialTransform");
        m.resize(12, 0.0);
        // 元実装の代入順: 3,2,1,0, 7,6,5,4, 11,10,9,8
        for idx in [3, 2, 1, 0, 7, 6, 5, 4, 11, 10, 9, 8] {
            m[idx] = 0.0;
        }
        a.set_f32s("initialTransform", m);
    }
    if a.valid("lockTranslation") && b.valid("lockTranslation") {
        let value = a.get_i8("lockTranslation");
        b.set_i8("lockTranslation", value);
    }
}

/// VA 00933c30: i32 に変換定数（シーム: 元はアドレス束縛の倍率）を掛けて f32 にし、
/// UFloat8 変換シームでバイト化して書く。
pub fn convert_int_scaled(
    source: &ReflObj,
    dest: &mut ReflObj,
    scale: f64,
    to_ufloat8: &dyn Fn(f32) -> u8,
) {
    let n = source.get_i32("value");
    let f = (n as f64 * scale) as f32;
    dest.set_i32("value", to_ufloat8(f) as i32);
}

/// VA 009331e0: deactivationClass のバイトコピーと、2つの速度上限の
/// UFloat8 変換コピー（変換はシーム）。
pub fn copy_deactivation(
    src: &ReflObj,
    dst: &mut ReflObj,
    to_ufloat8: &dyn Fn(f32) -> u8,
) {
    let p = src.get_i8("deactivationClass");
    dst.set_i8("deactivationClass", p);
    let f = src.get_f32("maxLinearVelocity");
    dst.set_i8("maxLinearVelocity", to_ufloat8(f) as i8);
    let f2 = src.get_f32("maxAngularVelocity");
    dst.set_i8("maxAngularVelocity", to_ufloat8(f2) as i8);
}

/// VA 00933650: 要素ストライド付きコピー。旧ストライドで読み、新ストライドで書く。
/// ストライドはクラス情報シーム（引数）から受ける。
pub fn copy_palette_strided(
    old_array: &[u8],
    count: usize,
    old_stride: usize,
    new_stride: usize,
) -> Vec<u8> {
    let mut destination = vec![0u8; count * new_stride];
    let mut source_off = 0usize;
    let mut dest_off = 0usize;
    for _ in 0..count {
        destination[dest_off..dest_off + new_stride]
            .copy_from_slice(&old_array[source_off..source_off + new_stride]);
        source_off += old_stride;
        dest_off += new_stride;
    }
    destination
}

/// VA 00934b70: i16 配列の先頭2要素を新規配列へ PushBack する。
pub fn copy_two_shorts(source: &ReflObj, member: &str, destination: &mut ReflObj) {
    let values = source.get_i16s(member);
    let mut out: Vec<i16> = Vec::new();
    out.push(values[0]);
    out.push(values[1]);
    destination.set_i16s(member, out);
}

/// VA 0093d460: mapping の逆順序付け。span[i] の値が小さい順ではなく、
/// 「値 i が現れる位置 j」を i の昇順に集めて order とし、span を order で置換する。
/// 両フィールドが有効でない場合は何もしない。
pub fn reorder_mapping(obj: &mut ReflObj, other: &ReflObj) {
    if !obj.valid("mapping") || !other.valid("animationTrackToBoneIndices") {
        return;
    }
    let span = obj.get_i16s("mapping");
    let mut order: Vec<i16> = Vec::new();
    for i in 0..span.len() {
        for j in 0..span.len() {
            if span[j] == i as i16 {
                order.push(j as i16);
                break;
            }
        }
    }
    // FUN_009234e0(span->data, order.data, order.size * 2) 相当のコピーの後、
    // span->size = order.size となる
    obj.set_i16s("mapping", order);
}

/// VA 009347c0: コマンド列の圧縮。0 で終了、特定コードは1要素追加スキップ、
/// 19 は2要素スキップ、25 は後続を2要素前に詰めて count を2減らす。
pub fn compact_commands(cmds: &mut Vec<i32>) {
    let mut p: i32 = 0;
    let mut end: i32 = cmds.len() as i32;
    while p < end {
        match cmds[p as usize] {
            0 => return,
            3 | 4 | 5 | 6 | 12 | 14 | 15 | 16 | 17 | 18 | 20 | 21 | 24 => {
                p += 1;
            }
            19 => {
                p += 2;
            }
            25 => {
                let mut src = p + 2;
                while src < end {
                    cmds[(src - 2) as usize] = cmds[src as usize];
                    src += 1;
                }
                end -= 2;
                cmds.truncate(end as usize);
                p -= 1;
            }
            _ => {}
        }
        p += 1;
    }
}

/// VA 00936250: 3つの検証スロットが全て有効な場合のみ、threadId=-15 /
/// lockCount=0 / lockBitStack=0 を書く。各検証が失敗したら即時復帰。
pub fn reset_lock_state(context: &mut ReflObj) {
    if !context.valid("threadId") {
        return;
    }
    if !context.valid("lockBitStack") {
        return;
    }
    if !context.valid("lockCount") {
        return;
    }
    context.set_i32("threadId", -15);
    context.set_i32("lockCount", 0);
    context.set_i32("lockBitStack", 0);
}

/// VA 00938560: クラス名判定シームで motor 種別名を決め、型ID解決シームの結果を
/// バイトとして type スロットへ書く。
pub fn motor_type_name(
    class_is: &dyn Fn(&str) -> bool,
) -> &'static str {
    if class_is("hkSpringDamperConstraintMotor") {
        "TYPE_SPRING_DAMPER"
    } else if class_is("hkVelocityConstraintMotor") {
        "TYPE_VELOCITY"
    } else if class_is("hkPositionConstraintMotor") {
        "TYPE_POSITION"
    } else {
        "TYPE_INVALID"
    }
}

/// VA 00938460: 旧オブジェクトの pivotInA/pivotInB を atoms の pivots へ
/// setLocalTranslations で、springLength を spring へ stiffSpring で初期化する。
/// atoms サイズの遅延キャッシュは呼び出し側が保持する（ここでは解決のみ行う）。
pub fn init_spring_atoms(
    old: &ReflObj,
    atoms: &mut ReflObj,
    cache_trans: &mut i32,
    cache_spring: &mut i32,
    res: &mut dyn FnMut(&str) -> i32,
) {
    let b = old.get_v4("pivotInB");
    let a = old.get_v4("pivotInA");
    let pivots = atoms.sub_mut("pivots");
    b100_atoms::init_set_local_translations(pivots, cache_trans, res, a, b);
    let length = old.get_f32("springLength");
    let spring = atoms.sub_mut("spring");
    b100_atoms::init_stiff_spring(spring, cache_spring, res, length);
}

/// VA 00937c90: pulley 版。translations へ setLocalTranslations、pulley へ initPulley。
pub fn init_pulley_atoms(
    old: &ReflObj,
    atoms: &mut ReflObj,
    cache_trans: &mut i32,
    cache_pulley: &mut i32,
    res: &mut dyn FnMut(&str) -> i32,
) {
    let b = old.get_v4("pivotInB");
    let a = old.get_v4("pivotInA");
    let tr = atoms.sub_mut("translations");
    b100_atoms::init_set_local_translations(tr, cache_trans, res, a, b);
    let leverage = old.get_f32("leverageOnBodyB");
    let rope = old.get_f32("ropeLength");
    let piv_b = old.get_v4("pulleyPivotBinWorld");
    let piv_a = old.get_v4("pulleyPivotAinWorld");
    let pulley = atoms.sub_mut("pulley");
    b100_atoms::init_pulley(pulley, cache_pulley, res, piv_a, piv_b, rope, leverage);
}

/// VA 009376a0: ballSocket 版 atoms 初期化（pivots へ setLocalTranslations ＋ ballSocket）。
pub fn init_ball_socket_atoms(
    old: &ReflObj,
    atoms: &mut ReflObj,
    cache_trans: &mut i32,
    cache_ball: &mut i32,
    res: &mut dyn FnMut(&str) -> i32,
) {
    let b = old.get_v4("pivotInB");
    let a = old.get_v4("pivotInA");
    let pivots = atoms.sub_mut("pivots");
    b100_atoms::init_set_local_translations(pivots, cache_trans, res, a, b);
    let ball = atoms.sub_mut("ballSocket");
    b100_atoms::init_ball_socket(ball, cache_ball, res);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_weight_and_sync_flags() {
        let mut src = ReflObj::new();
        src.set_f32("autoComputeSecondGeneratorWeight", 0.5);
        let mut dst = ReflObj::new();
        convert_auto_weight(&src, &mut dst);
        assert_eq!(dst.get_i8("autoComputeSecondGeneratorWeight"), 1);
        src.set_f32("autoComputeSecondGeneratorWeight", 0.0);
        convert_auto_weight(&src, &mut dst);
        assert_eq!(dst.get_i8("autoComputeSecondGeneratorWeight"), 0);

        let mut sync = ReflObj::new();
        sync.set_i8("sync", 1);
        sync.set_i8("autoComputeSecondGeneratorWeight", 0);
        let mut flags = ReflObj::new();
        flags.set_i32("flags", 0b100);
        sync_flags(&sync, &mut flags);
        assert_eq!(flags.get_i32("flags"), 0b101);
    }

    #[test]
    fn flag_bit4_extract() {
        let mut src = ReflObj::new();
        src.set_i32("flags", 0x10);
        let mut dst = ReflObj::new();
        extract_flag_bit4(&src, &mut dst);
        assert_eq!(dst.get_i32("flags"), 1);
        src.set_i32("flags", 0xef);
        extract_flag_bit4(&src, &mut dst);
        assert_eq!(dst.get_i32("flags"), 0);
    }

    #[test]
    fn compact_commands_cases() {
        // 25 は後続を詰める: [25, a, b, c] → [b, c] 相当の詰め＋走査継続
        let mut v = vec![25, 10, 20, 30];
        compact_commands(&mut v);
        assert_eq!(v, vec![20, 30]);
        // 0 で即時終了し残りは不変
        let mut w = vec![3, 99, 0, 25, 1, 2];
        compact_commands(&mut w);
        assert_eq!(w, vec![3, 99, 0, 25, 1, 2]);
        // 19 は次の要素ごとスキップ
        let mut x = vec![19, 25, 7];
        compact_commands(&mut x);
        assert_eq!(x, vec![19, 25, 7]);
    }

    #[test]
    fn strided_copy() {
        let old = vec![1u8, 2, 9, 9, 3, 4, 9, 9];
        let out = copy_palette_strided(&old, 2, 4, 2);
        assert_eq!(out, vec![1, 2, 3, 4]);
    }

    #[test]
    fn lock_state_requires_all_valid() {
        let mut ctx = ReflObj::new();
        ctx.set_i32("threadId", 5);
        reset_lock_state(&mut ctx);
        assert_eq!(ctx.get_i32("threadId"), 5);
        ctx.set_i32("lockBitStack", 9);
        ctx.set_i32("lockCount", 9);
        reset_lock_state(&mut ctx);
        assert_eq!(ctx.get_i32("threadId"), -15);
        assert_eq!(ctx.get_i32("lockCount"), 0);
        assert_eq!(ctx.get_i32("lockBitStack"), 0);
    }

    #[test]
    fn motor_names() {
        assert_eq!(motor_type_name(&|n| n == "hkVelocityConstraintMotor"), "TYPE_VELOCITY");
        assert_eq!(motor_type_name(&|_| false), "TYPE_INVALID");
    }
}
