//! B011 ドラフト: 近接攻撃の戦闘手順。
//!
//! 根拠はステップ1監査台帳の要素トレース。攻撃者取得や手順実行は
//! クロージャとして受け取り、意味を発明しない。

/// 近接戦闘手順の実行 (台帳 G044:2)。
/// 攻撃者を取得し、手順を実行し、攻撃者へ2つの後処理を順に呼ぶ。
pub fn run_melee_combat_procedure(
    get_attacker: &mut dyn FnMut() -> u32,
    run_procedure: &mut dyn FnMut(),
    attacker_post_a: &mut dyn FnMut(u32),
    attacker_post_b: &mut dyn FnMut(u32, bool),
) {
    let attacker = get_attacker();
    run_procedure();
    attacker_post_a(attacker);
    attacker_post_b(attacker, false);
}

/// 攻撃種別の決定 (台帳 G044:10)。
/// アニメーションデータの種別値で分岐し、対応する攻撃番号を返す。
/// どのケースにも当たらなければ、武器のバイト値が 0xff でなければその値を、
/// そうでなければ 0x20 を返す。
pub fn determine_attack_type(anim_type: u32, weapon_byte: Option<u8>) -> u32 {
    match anim_type {
        0x33 => 0x26,
        0x34 => 0x2c,
        0x35 => 0x32,
        0x36 => 0x38,
        0x37 => 0x3e,
        0x38 => 0x44,
        0x6c => 0x1a,
        _ => match weapon_byte {
            Some(byte) if byte != 0xff => byte as u32,
            _ => 0x20,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attack_type_table_matches_trace_literals() {
        // 独立リテラル: 台帳トレースのケース表そのもの。
        assert_eq!(determine_attack_type(0x33, None), 0x26);
        assert_eq!(determine_attack_type(0x34, None), 0x2c);
        assert_eq!(determine_attack_type(0x35, None), 0x32);
        assert_eq!(determine_attack_type(0x36, None), 0x38);
        assert_eq!(determine_attack_type(0x37, None), 0x3e);
        assert_eq!(determine_attack_type(0x38, None), 0x44);
        assert_eq!(determine_attack_type(0x6c, None), 0x1a);
    }

    #[test]
    fn attack_type_default_uses_weapon_byte_or_0x20() {
        assert_eq!(determine_attack_type(0x00, Some(0x55)), 0x55);
        assert_eq!(determine_attack_type(0x00, Some(0xff)), 0x20);
        assert_eq!(determine_attack_type(0x00, None), 0x20);
    }

    #[test]
    fn melee_procedure_calls_in_trace_order() {
        let log = std::cell::RefCell::new(Vec::new());
        run_melee_combat_procedure(
            &mut || {
                log.borrow_mut().push("get");
                9
            },
            &mut || log.borrow_mut().push("run"),
            &mut |_| log.borrow_mut().push("post_a"),
            &mut |_, _| log.borrow_mut().push("post_b"),
        );
        assert_eq!(*log.borrow(), ["get", "run", "post_a", "post_b"]);
    }
}
