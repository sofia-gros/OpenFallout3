//! 汎用ステージング領域その 1 の下書き（ホルダ解決・マスタ参照・
//! ファイルサイズ変化検出・既定値リセット・種別別値取得・参照保持）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// ホルダのノードを解決シームへ渡して識別値を返す。
pub fn holder_node_value<Node, Resolve>(node: &Node, resolve: Resolve) -> u32
where
    Resolve: FnOnce(&Node) -> u32,
{
    resolve(node)
}

/// ファイルのマスタ参照モデル。
#[derive(Debug)]
pub struct MasterFile<'a> {
    /// マスタ数。
    pub master_count: u32,
    /// マスタ配列（無い場合もある）。
    pub masters: Option<&'a [&'a MasterFile<'a>]>,
}

/// 添字からマスタファイルを引く。
///
/// 添字がマスタ数以下なら、0 は自分自身、1 以上は配列の [添字-1]。
/// 配列が無い場合と範囲外は None。
pub fn master_at<'a>(file: &'a MasterFile<'a>, index: u32) -> Option<&'a MasterFile<'a>> {
    if index <= file.master_count {
        if index == 0 {
            return Some(file);
        }
        if let Some(masters) = file.masters {
            return masters.get((index - 1) as usize).copied();
        }
    }
    None
}

/// ファイルサイズ記録の 1 件。
#[derive(Debug, Clone)]
pub struct FileSizeEntry {
    /// 名前（None でリスト終端）。
    pub name: Option<String>,
    /// 記録済みサイズ（下位・上位）。None でリスト終端。
    pub size: Option<(u32, u32)>,
}

/// ファイルサイズの変化を検出する。
///
/// 名前リストとサイズリストを並行にたどり、両方が有効な間だけ
/// 比較する。各ファイルについて検索シームが成功したら記録サイズと
/// 実サイズ（下位・上位のどちらか）が違う場合に変化あり、失敗した
/// ら記録サイズが (0, 0) でない場合に変化ありとする。
pub fn file_sizes_changed<Find>(
    entries: &[(Option<String>, Option<(u32, u32)>)],
    find: Find,
) -> bool
where
    Find: Fn(&str) -> Option<(u32, u32)>,
{
    let mut changed = false;
    for (name, size) in entries {
        let (Some(name), Some(size)) = (name, size) else {
            break;
        };
        match find(name) {
            Some(actual) => {
                if actual.0 != size.0 || actual.1 != size.1 {
                    changed = true;
                }
            }
            None => {
                if size.0 != 0 || size.1 != 0 {
                    changed = true;
                }
            }
        }
    }
    changed
}

/// 既定値リセット対象の構造モデル。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct ActorDefaults {
    /// オフセット 0x04。
    pub flags04: u32,
    /// オフセット 0x08（u16 へ切り詰める）。
    pub value08: u16,
    /// オフセット 0x0a。
    pub value0a: u32,
    /// オフセット 0x0c。
    pub value0c: u32,
    /// オフセット 0x0e。
    pub value0e: u32,
    /// オフセット 0x10。
    pub value10: u32,
    /// オフセット 0x12。
    pub value12: u32,
    /// オフセット 0x14。
    pub value14: u32,
    /// オフセット 0x18。
    pub value18: u32,
    /// オフセット 0x20。
    pub value20: u32,
    /// オフセット 0x1c。
    pub value1c: u32,
    /// オフセット 0x24。
    pub value24: u32,
    /// オフセット 0x1a。
    pub value1a: u32,
    /// オフセット 0x28。
    pub value28: u32,
}

/// 既定値へリセットする。
///
/// 代入順序は原典どおり（0x14 と 0x18 は全体値シームから、0x12 は
/// 100、0x0c は 1、それ以外は 0、0x08 は全体値を u16 化）。
pub fn reset_actor_defaults(d: &mut ActorDefaults, global_a: u32, global_b: u32, global_c: u32) {
    d.flags04 = 0;
    d.value08 = global_a as u16;
    d.value0a = 0;
    d.value0c = 1;
    d.value0e = 0;
    d.value10 = 0;
    d.value12 = 100;
    d.value14 = global_b;
    d.value18 = global_c;
    d.value20 = 0;
    d.value1c = 0;
    d.value24 = 0;
    d.value1a = 0;
    d.value28 = 0;
}

/// 種別バイトに応じてずらした位置の f32 値を読む。
///
/// レコードが無ければ（空スライス）既定値を返す。オフセット +4 の
/// 種別バイトでずらし量を決め、ずらした先の +4 の f32 を返す。
/// 対応表に無い種別と、読み取り範囲外は既定値。
pub fn form_kind_value(record: &[u8], default_value: f32) -> f32 {
    if record.len() < 5 {
        return default_value;
    }
    let kind = record[4];
    let shift: usize = match kind {
        0x2f => 0x94,
        0x19 | 0x28 => 0x8c,
        0x1f | 0x2e | 0x32 => 0x7c,
        0x1b => 0x74,
        0x18 | 0x1a => 0x60,
        0x1d | 0x1e => 0x84,
        _ => return default_value,
    };
    let at = shift + 4;
    match record.get(at..at + 4) {
        Some(bytes) => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
        None => default_value,
    }
}

/// 参照保持対象の引数モデル。
#[derive(Debug, Clone, Copy)]
pub struct RefArg {
    /// 保持対象オブジェクトがあるか（オフセット 0x08）。
    pub has_object: bool,
    /// 参照カウンタの現在値（オフセット 0x10）。
    pub ref_count: i32,
}

/// 参照を保持してロックする（部分着地）。
///
/// トレースで確認できるのは「対象がある場合」の分岐のみ: 参照
/// カウンタを 2 回インクリメントし、ロックシームを呼んで戻る。
/// 対象が無い場合の後段はトレースに現れないため、ここでは何も
/// しない（残部は名前つきシームとして後段フェーズへ残す）。
pub fn hold_ref_and_lock<Lock>(arg: &mut RefArg, lock: Lock)
where
    Lock: FnOnce(),
{
    if arg.has_object {
        arg.ref_count += 1;
        arg.ref_count += 1;
        lock();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn master_lookup_bounds() {
        let child_a = MasterFile {
            master_count: 0,
            masters: None,
        };
        let child_b = MasterFile {
            master_count: 0,
            masters: None,
        };
        let kids: [&MasterFile; 2] = [&child_a, &child_b];
        let root = MasterFile {
            master_count: 2,
            masters: Some(&kids),
        };
        assert!(std::ptr::eq(master_at(&root, 0).unwrap(), &root));
        assert!(std::ptr::eq(master_at(&root, 1).unwrap(), &child_a));
        assert!(std::ptr::eq(master_at(&root, 2).unwrap(), &child_b));
        assert!(master_at(&root, 3).is_none());
    }

    #[test]
    fn file_size_change_detection() {
        let entries = vec![
            (Some("a.esp".to_string()), Some((10, 0))),
            (Some("b.esp".to_string()), Some((0, 0))),
            (None, None),
        ];
        // a は一致、b は見つからないが記録 0 なので変化なし。
        assert!(!file_sizes_changed(&entries, |name| {
            if name == "a.esp" {
                Some((10, 0))
            } else {
                None
            }
        }));
        // a の実サイズが違えば変化あり。
        assert!(file_sizes_changed(&entries, |_| Some((11, 0))));
    }

    #[test]
    fn defaults_reset_values() {
        let mut d = ActorDefaults::default();
        reset_actor_defaults(&mut d, 0x1_2345, 77, 88);
        assert_eq!(d.value08, 0x2345);
        assert_eq!(d.value0c, 1);
        assert_eq!(d.value12, 100);
        assert_eq!(d.value14, 77);
        assert_eq!(d.value18, 88);
        assert_eq!(d.value28, 0);
    }

    #[test]
    fn kind_value_table() {
        let mut rec = vec![0u8; 0xa0];
        rec[4] = 0x2f;
        rec[0x94 + 4..0x94 + 8].copy_from_slice(&2.5f32.to_le_bytes());
        assert_eq!(form_kind_value(&rec, -1.0), 2.5);
        rec[4] = 0x00;
        assert_eq!(form_kind_value(&rec, -1.0), -1.0);
        assert_eq!(form_kind_value(&[], -1.0), -1.0);
    }

    #[test]
    fn hold_ref_increments_twice() {
        let mut arg = RefArg {
            has_object: true,
            ref_count: 5,
        };
        let mut locked = false;
        hold_ref_and_lock(&mut arg, || locked = true);
        assert_eq!(arg.ref_count, 7);
        assert!(locked);
        let mut arg2 = RefArg {
            has_object: false,
            ref_count: 0,
        };
        hold_ref_and_lock(&mut arg2, || panic!("lock must not run"));
        assert_eq!(arg2.ref_count, 0);
    }
}
