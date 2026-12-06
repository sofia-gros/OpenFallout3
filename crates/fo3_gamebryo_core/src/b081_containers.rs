//! ストリーム・コンテナ・制約まわりの下書き。
//!
//! 外部型への呼び出しはシーム（トレイト／クロージャ）に分離し、
//! 判定・反復・代入の中核計算を着地させる。

/// ストリーム読み込みのシーム。
pub trait UnsignedStream {
    /// 符号なし整数を 1 つ読む（結果は呼び出し側で捨てられる場合もある）。
    fn read_unsigned_integer(&mut self) -> u32;
}

/// ストリームから 1 つ読み、続いて末尾処理シームを呼ぶ（部分着地）。
/// 読み結果は原典どおり捨てられる。
pub fn load_from_stream(stream: &mut dyn UnsignedStream, tail: &dyn Fn(&mut dyn UnsignedStream)) {
    let _ = stream.read_unsigned_integer();
    tail(stream);
}

/// メソッド表を持つ対象オブジェクトのシーム。
pub trait MethodTarget {
    /// テーブル内オフセット 0x54 のメソッドを値付きで呼ぶ。
    fn call_method_at_54(&mut self, value: i32);
}

/// エントリ列を持つホルダ（オフセット 8 の先）。
pub struct EntryList<'a> {
    /// エントリ数（オフセット 0x30 相当）。
    pub count: i32,
    /// エントリ群（各エントリは対象への参照、対象はメソッド対象を持つ）。
    pub entries: Vec<Option<&'a mut dyn MethodTarget>>,
}

/// 全エントリへ値を適用する（部分着地）。
///
/// リストが存在し要素数が正のときだけ: 各エントリの対象へ値を適用し、
/// 最後に内部スロットへのディスパッチシームを呼ぶ。対象が無いエントリは
/// 原典ではヌル参照（未定義動作）となるため対象外として飛ばす。
/// リスト取得・内部ディスパッチはシーム、反復と適用は中核計算。
pub fn apply_to_all_entries(
    list: Option<&mut EntryList>,
    value: i32,
    dispatch_inner: &dyn Fn(i32),
) {
    if let Some(list) = list {
        if list.count > 0 {
            let mut i = 0i32;
            loop {
                if let Some(Some(target)) = list.entries.get_mut(i as usize) {
                    target.call_method_at_54(value);
                }
                i += 1;
                if i >= list.count {
                    break;
                }
            }
            dispatch_inner(value);
        }
    }
}

/// 比較用データブロック。
#[derive(Clone, PartialEq, Debug, Default)]
pub struct CompareBlock {
    /// 値列（オフセット 0x2c 相当）。
    pub values: Vec<i32>,
    /// 要素数（オフセット 0x30 相当）。
    pub count: i32,
}

/// データ保持オブジェクト同士の比較。
///
/// まず値込み等価シームを評価し、真なら左右のデータブロックの要素数を
/// 比較し、続いて要素を先頭から順に比較する（不一致が出た時点で打ち切り、
/// 結果は論理積で蓄積）。左右のブロック取得は null 安全（無い場合は
/// 比較対象なしとして等価扱いの元結果を返す経路は原典に無いため、
/// 両方 Some の場合のみ本計算を行う）。
pub fn compare_data(
    left: Option<&CompareBlock>,
    right: Option<&CompareBlock>,
    equal_with_values: bool,
) -> bool {
    let mut result = equal_with_values;
    if result {
        if let (Some(l), Some(r)) = (left, right) {
            let count = l.count;
            result &= count == r.count;
            let mut i = 0i32;
            while i < count {
                if !result {
                    break;
                }
                result &= l.values[i as usize] == r.values[i as usize];
                i += 1;
            }
        }
    }
    result
}

/// 制約エントリ（フィルタ情報と制約への参照を持つ）。
pub struct ConstraintEntry<'a> {
    /// フィルタ情報。
    pub filter_info: u32,
    /// 制約（無い場合もある）。
    pub constraint: Option<&'a mut dyn ConstraintLike>,
    /// このエントリの実体識別子。
    pub entity: usize,
}

/// 制約のシーム。
pub trait ConstraintLike {
    /// 保持者識別子（無い場合もある）。
    fn holder(&self) -> Option<usize>;
    /// 保持者がワールドを持つか。
    fn holder_has_world(&self, holder: usize) -> bool;
    /// 準備処理。
    fn prepare(&mut self, param_count: i32);
    /// ワールド内かどうか。
    fn is_in_world(&self) -> bool;
    /// フラグ。
    fn flags(&self) -> u32;
    /// 制約を追加する。
    fn add(&mut self, param_count: i32);
}

/// 制約パラメータ。
#[derive(Clone, Copy)]
pub struct ConstraintParam {
    /// 要素数。
    pub count: i32,
    /// 実体識別子。
    pub entity: usize,
    /// 情報フィルタ（上位 16 ビットが使われる）。
    pub info_filter: u32,
}

/// 制約エントリ群の更新（部分着地）。
///
/// 追加時: エントリが無い／制約が無いエントリでは結果を真にし、実体を
/// 設定して次へ。保持者が無い／ワールドを持たない場合はフィルタ情報を
/// 「シェル情報の上位 16 ビット | エントリ側の下位 16 ビット」に合成。
/// パラメータ要素数が 0 以下なら準備→（ワールド外かつフラグ 0x30 が
/// 無ければ警告報告シーム）→追加。
/// 削除時: 実体が一致するエントリで実体を 0 に設定。
/// 実体設定・報告はシーム、判定と合成は中核計算。
#[allow(clippy::too_many_arguments)]
pub fn update_constraint_entries(
    entries: &mut [Option<ConstraintEntry>],
    param: &ConstraintParam,
    add: bool,
    set_entity: &dyn Fn(usize),
    report_warning: &dyn Fn(),
) -> bool {
    let mut result = false;
    for entry_opt in entries.iter_mut() {
        if add {
            let Some(entry) = entry_opt.as_mut() else {
                result = true;
                set_entity(param.entity);
                continue;
            };
            if entry.constraint.is_none() {
                result = true;
                set_entity(param.entity);
                continue;
            }
            let constraint = entry.constraint.as_mut().unwrap();
            match constraint.holder() {
                None => {
                    let layer = (entry.filter_info & 0xffff) as u32;
                    entry.filter_info = (param.info_filter & 0xffff_0000) | layer;
                }
                Some(holder) => {
                    if !constraint.holder_has_world(holder) {
                        let layer = (entry.filter_info & 0xffff) as u32;
                        entry.filter_info = (param.info_filter & 0xffff_0000) | layer;
                    }
                }
            }
            if param.count <= 0 {
                constraint.prepare(param.count);
                if !constraint.is_in_world() && (constraint.flags() & 0x30) == 0 {
                    report_warning();
                }
                constraint.add(param.count);
            }
        } else if let Some(entry) = entry_opt.as_ref() {
            if entry.entity == param.entity {
                set_entity(0);
            }
        }
    }
    result
}

