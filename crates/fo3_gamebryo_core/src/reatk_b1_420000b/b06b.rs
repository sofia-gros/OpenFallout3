//! b06b: レコード処理・設定破棄・項目排出・値処理系の下書き群（4行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b06b.rs

#[cfg(test)]
#[path = "b06b_tests.rs"]
mod tests;

// ================= 0x0042e700 =================

/// グループ（要素列）。
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    /// 要素 id の列。
    pub elements: Vec<u32>,
}

/// グループ列。
#[derive(Clone, Debug, PartialEq)]
pub struct GroupList {
    /// グループの列。
    pub groups: Vec<Group>,
}

/// 処理レコード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProcessRecord {
    /// キー（種別はビット 16 バイト）。
    pub key: i64,
    /// 所有者値（TLS へ設定する）。
    pub owner: i32,
    /// コンテナ id。
    pub container: u32,
}

/// レコード処理のシーム群。
pub trait RecordSeams {
    /// 準備シーム。
    fn prepare(&mut self, container: u32);
    /// グループ取得シーム。
    fn get_groups(&mut self, container: u32) -> Option<GroupList>;
    /// 要素処理シーム。
    fn process(&mut self, element: u32, kind: u32, record: u32, container: u32);
    /// 仕上げシーム。
    fn finish(&mut self, record: u32);
}

/// レコードの全要素を処理する（0x0042e700）。
///
/// トレース: TLS 所有者をレコードの所有者へ設定するスコープ下
/// （終了時に復元）。コンテナの準備シーム、グループ取得シーム
/// を呼び、リストがあれば種別（キーのビット 16 バイト）つきで
/// 全グループの全要素を順に処理シームへ渡す。最後に仕上げ
/// シーム。
pub fn process_record(
    record: &ProcessRecord,
    self_id: u32,
    tls_owner: &mut i32,
    seams: &mut impl RecordSeams,
) {
    let saved = *tls_owner;
    *tls_owner = record.owner;
    seams.prepare(record.container);
    if let Some(list) = seams.get_groups(record.container) {
        let kind = ((record.key >> 16) as u8) as u32;
        for group in &list.groups {
            for &element in &group.elements {
                seams.process(element, kind, self_id, record.container);
            }
        }
    }
    seams.finish(self_id);
    *tls_owner = saved;
}

// ================= 0x0043ba00 =================

/// 設定コレクションのシーム群。
pub trait SettingSeams {
    /// コレクション生成シーム（確保つき）。
    fn create_collection(&mut self) -> u32;
    /// 登録シーム。
    fn register(&mut self, coll: u32, setting: u32);
}

/// 設定を明示的に破棄する（0x0043ba00）。
///
/// トレース: これはデストラクタ本体そのもので、シングルトンが
/// 無ければ生成シームで作って保持し、コレクションへ自分を
/// 登録シームで登録する。
pub fn destroy_setting(setting: u32, singleton: &mut u32, seams: &mut impl SettingSeams) {
    if *singleton == 0 {
        *singleton = seams.create_collection();
    }
    seams.register(*singleton, setting);
}

// ================= 0x00430cd0 =================

/// スレッド項目を全て排出する（0x00430cd0）。
///
/// トレース: 項目取得シーム（内部でスレッドデータを都度引く）
/// で項目を得て、項目がある間は項目の仮想スロット 0x14 シーム
/// を呼び、次を取得する。常に戻り値は true。取得シームが
/// ローカルスマートポインタへ書き込む際の参照解放はシーム側の
/// 責務として named seam に含める。
pub fn drain_thread_items(
    fetch: &mut impl FnMut() -> u32,
    call_v14: &mut impl FnMut(u32),
) -> bool {
    let mut item = fetch();
    while item != 0 {
        call_v14(item);
        item = fetch();
    }
    true
}

// ================= 0x0042b6a0 =================

/// 全ノード値を処理する（0x0042b6a0）。
///
/// トレース: 結果はフィールドが非 0 かどうかで初期化される
/// 1 バイト値。真なら先頭ノードから全ノードを辿り、各ノードの
/// 値で呼び出しシームの結果を結果へ &= する（バイトのビット積
/// 代入なので、偽になっても残りは全て呼ばれる）。ノード列は
/// 埋め込み先頭があるため 1 件以上を前提とする。
pub fn process_all_values(
    field: i32,
    node_values: &[i32],
    call: &mut impl FnMut(i32) -> u8,
) -> u8 {
    let mut result: u8 = if field != 0 { 1 } else { 0 };
    if result != 0 {
        for &value in node_values {
            let v = call(value);
            result &= v;
        }
    }
    result
}
