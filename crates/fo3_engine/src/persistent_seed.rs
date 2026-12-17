//! # 常駐配置の初期有効状態の種付け
//!
//! 原典ではレコードヘッダーフラグ 0x400 (Persistent) の配置は
//! セルロード状態に依らず常時メモリへ常駐し、スクリプトは他セル
//! からでもその有効状態を読める。代表例が RadioEnclaveREF
//! (Fallout3.esm REFR 0x0002248E、Persistent + Initially Disabled)
//! で、5 つの DLC 開始クエストのクエストスクリプトは全て
//! `RadioEnclaveRef.GetDisabled == 0` を「プレイヤーが Vault 101
//! を出た」合図としてポーリングする (各スクリプトのコメントが
//! 典拠)。有効化は Vault 脱出クエスト CG04 の
//! `CG04sunBlindSCRIPT` (SCPT 0x0002147D) の `RadioEnclaveREF.enable`
//! が行う。
//!
//! 従来の種付けはセル単位 (`setup_scripts_for_cell` 0.1 節と
//! ストリーミング登録) のみで、未ロードセルの配置は VM に存在
//! せず `GetDisabled` が既定値 0 (= 有効) を返していた。そのため
//! DLC 開始クエスト群のゲートがゲーム開始直後から開き、30〜60 秒
//! の開始タイマー経過後に DLC 開始メッセージが CG00 出生シーンで
//! 発火していた (2026-12-17 実機報告)。本モジュールは初回セル
//! セットアップ時に常駐配置索引
//! ([`fo3_esm::EsmMasterContext::persistent_refr_map`]) から
//! 全マスター横断で初期状態を種付けし、原典の常駐意味論に揃える。
//!
//! 評価規則はセル側の `refr_enabled_static` と同一 (自身の初期
//! 無効ビット 0x800、XESP がある場合は親チェーンが優先し、
//! XESP フラグ bit0 で反転)。ただし連鎖が常駐索引の外へ出る
//! 配置は判定を確定できないため種付けを保留し、所属セルが
//! ロードされた際のセル側種付け (実レコードによる評価) に委ねる
//! (その間 `GetDisabled` は従来どおり有効を返す = 退行なし)。

use std::collections::HashMap;

use fo3_esm::FormId;

use crate::GameState;

/// 常駐索引内だけで XESP チェーンを辿り、初期有効状態を静的に
/// 評価する。チェーンが索引外の参照へ出る場合と循環が深すぎる
/// 場合は `None` (判定保留)。規則は `refr_enabled_static`
/// (script_setup) と同一で、索引外の扱いだけが異なる。
fn persistent_refr_enabled(
    form_id: FormId,
    index: &HashMap<FormId, &fo3_esm::RefrRecord>,
    cache: &mut HashMap<FormId, Option<bool>>,
    depth: u32,
) -> Option<bool> {
    if let Some(&verdict) = cache.get(&form_id) {
        return verdict;
    }
    let refr = index.get(&form_id)?;
    let verdict = if let Some(xesp) = refr.enable_parent {
        if depth >= 16 {
            None
        } else {
            persistent_refr_enabled(xesp.parent, index, cache, depth + 1).map(|parent_enabled| {
                if xesp.flags & 0x01 != 0 {
                    !parent_enabled
                } else {
                    parent_enabled
                }
            })
        }
    } else {
        Some(!refr.initially_disabled())
    };
    cache.insert(form_id, verdict);
    verdict
}

impl GameState {
    /// 常駐配置の初期有効状態を VM へ種付けする (初回のみ)。
    ///
    /// `setup_scripts_for_cell` の冒頭から呼ばれ、以降のセル遷移
    /// では `persistent_refs_seeded` ガードで再実行しない
    /// (実行時に Enable された状態を静的評価で巻き戻さないため、
    /// セル側種付けの初回登録規則と同じ)。
    ///
    /// 登録内容はセル側種付けと揃える: EDID 解決表、ベース解決表、
    /// XESP 親対応、初期無効の `disabled_objects` 種付け。
    /// スクリプトのアタッチは行わない (原典でも常駐配置の
    /// スクリプト実行は所属セルのロードが前提であり、本移植の
    /// ディスパッチャもセル単位でアタッチする)。
    pub fn seed_persistent_ref_states(&mut self) {
        if self.vm.persistent_refs_seeded {
            return;
        }
        self.vm.persistent_refs_seeded = true;

        let index: HashMap<FormId, &fo3_esm::RefrRecord> = self
            .master_context
            .persistent_refr_map
            .iter()
            .map(|(id, refr)| (*id, refr))
            .collect();
        let mut cache: HashMap<FormId, Option<bool>> = HashMap::new();
        let mut seeded_disabled = 0usize;
        let mut deferred = 0usize;
        for (form_id, refr) in &index {
            let form_id = *form_id;
            if !refr.edid.is_empty() {
                self.vm
                    .edid_map
                    .insert(refr.edid.to_ascii_uppercase(), form_id);
                self.vm.edid_map.insert(refr.edid.clone(), form_id);
            }
            if let Some(xesp) = refr.enable_parent {
                self.vm
                    .xesp_parents
                    .insert(form_id, (xesp.parent, xesp.flags & 0x01 != 0));
            }
            match persistent_refr_enabled(form_id, &index, &mut cache, 0) {
                Some(true) => {
                    self.vm.refr_base_map.insert(form_id, refr.base_object);
                }
                Some(false) => {
                    self.vm.refr_base_map.insert(form_id, refr.base_object);
                    self.vm.disabled_objects.insert(form_id);
                    seeded_disabled += 1;
                }
                // 判定保留: ベース解決表へも入れない。所属セルが
                // ロードされた時にセル側種付けが初回登録として
                // 実レコードで評価し直すため。
                None => {
                    deferred += 1;
                }
            }
        }
        println!(
            "[常駐配置] 初期状態を種付け: 対象 {} 件 / 初期無効 {} 件 / 判定保留 {} 件",
            index.len(),
            seeded_disabled,
            deferred
        );
    }
}
