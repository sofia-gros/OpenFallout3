//! VV-103 下書き: FaceGen モデルキャッシュとサービス要求群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。ロック取得/解放と参照カウントは基盤層とし、
//! 本体側の走査順序・分岐・呼出順序をイベント列として再現する
//! (近傍行の既存下書きで「lock/counterは基盤層」とされた流儀に倣う)。

/// キャッシュ操作のイベント (呼出順序の記録)。
#[derive(Debug, Clone, PartialEq)]
pub enum CacheEvent {
    /// ロック取得
    Lock,
    /// ロック解放
    Unlock,
    /// エントリ削除 (キー)
    Remove(String),
    /// エントリ登録 (キー)
    Insert(String),
    /// 触れた (tick 更新対象)
    Touch(u32),
    /// モデルへの委譲呼出 (識別子)
    Delegate(u32),
    /// dirty フラグ設定
    MarkDirty,
}

/// 原典 0x0058a8b0: 入力から結果オブジェクトを取り、その仮想
/// スロット 37 の戻りを返す。input が無い、結果が無い場合は何も返さない。
/// スロット呼出の結果自体を返す (定数で代替しない)。
pub fn lookup_slot37_result(
    has_input: bool,
    resolve: &mut dyn FnMut() -> Option<u32>,
    slot37: &mut dyn FnMut(u32) -> Option<u32>,
) -> Option<u32> {
    if has_input {
        if let Some(result) = resolve() {
            return slot37(result);
        }
    }
    None
}

/// 原典 0x0058ae00: 行為者からモデルを取り出す一連の段取り。
/// actor 無し → なし。取得関数 (グローバル引数) の結果が無い → なし。
/// スロット 37 は 2 回呼ぶ: 1 回目は null チェックのみで結果を捨て、
/// 2 回目の戻りを次段の取得関数へ渡す (無ければなし)。
/// 最後に型確認関数 (RTTI シーム) の結果を返す。
/// 各段の戻りをそのまま次段へ渡す (捏造しない)。
pub fn extract_actor_model(
    has_actor: bool,
    fetch: &mut dyn FnMut() -> Option<u32>,
    slot37: &mut dyn FnMut(u32) -> Option<u32>,
    refine: &mut dyn FnMut(u32) -> Option<u32>,
    type_check: &mut dyn FnMut(u32) -> Option<u32>,
) -> Option<u32> {
    if !has_actor {
        return None;
    }
    let result = fetch()?;
    // 1 回目: 存在チェックのみ (戻りは使わない)
    slot37(result)?;
    // 2 回目: この戻りを次段へ渡す
    let object = slot37(result)?;
    let refined = refine(object)?;
    type_check(refined)
}

/// 原典 0x0058bb80: キャッシュ一掃。
/// ロック取得 → 走査し、各エントリについてモデルの参照数が 1 なら
/// そのキーで削除する (削除しても走査は継続する。走査位置の前進は
/// 削除前に取得済みの次位置を使う原典イテレータの流儀) → ロック解放。
pub fn purge_unreferenced_models(
    entries: &[(String, i64)],
    events: &mut Vec<CacheEvent>,
) -> Vec<String> {
    events.push(CacheEvent::Lock);
    let mut removed = Vec::new();
    for (key, refs) in entries {
        if *refs == 1 {
            events.push(CacheEvent::Remove(key.clone()));
            removed.push(key.clone());
        }
    }
    events.push(CacheEvent::Unlock);
    removed
}

/// 原典 0x0058c020: 種別ごとの量が最大の (最も古い) エントリへ操作する。
/// now はロック取得より前に取得する。exclude と同一のエントリは除く。
/// 種別 0/1 以外の量は読まない (switch の default は continue)。
/// 量が 0 でないエントリのうち `now - tick` が最大のものを oldest とし
/// (最初の候補は無条件で採用)、走査後に種別 0 なら第1操作、
/// 種別 1 なら第2操作を oldest のモデルへ呼ぶ。戻り値の有無は
/// 操作関数の戻り (種別 0 のみ bool) で、ここでは対象 id を返す。
pub struct CacheEntryInfo {
    /// エントリ識別子
    pub id: u32,
    /// 最終利用 tick
    pub tick: u32,
    /// 種別 0 の量
    pub amount0: u32,
    /// 種別 1 の量
    pub amount1: u32,
}

/// 原典 0x0058c020 本体 (上記コメント参照)。
pub fn evict_oldest_entry(
    entries: &[CacheEntryInfo],
    kind: u32,
    exclude: Option<u32>,
    now: u32,
) -> Option<u32> {
    let mut oldest: Option<&CacheEntryInfo> = None;
    for entry in entries {
        if Some(entry.id) == exclude {
            continue;
        }
        let amount = match kind {
            0 => entry.amount0,
            1 => entry.amount1,
            _ => continue,
        };
        if amount != 0 {
            match oldest {
                None => oldest = Some(entry),
                Some(current) => {
                    if now.wrapping_sub(entry.tick) > now.wrapping_sub(current.tick) {
                        oldest = Some(entry);
                    }
                }
            }
        }
    }
    oldest.map(|e| e.id)
}

/// 原典 0x0058c860: 全エントリの報告行を生成する。
/// 走査順に、エントリがあるものだけ
/// `FACEGEN:\t%3d\t%s\t%iKB\t%iKB\r\n` (参照数-1、キー、
/// 量0>>10、量1>>10) の行を作り、param があれば処理関数へ渡す。
/// 書式は正典本文のリテラルそのもの。
pub fn report_cache_entries(
    entries: &[(String, i32, u32, u32)],
    has_param: bool,
    process: &mut dyn FnMut(&str, i32),
) -> Vec<String> {
    let mut lines = Vec::new();
    for (key, references, amount0, amount1) in entries {
        let line = format!(
            "FACEGEN:\t{:>3}\t{}\t{}KB\t{}KB\r\n",
            references - 1,
            key,
            amount0 >> 10,
            amount1 >> 10
        );
        if has_param {
            process(&line, 1);
        }
        lines.push(line);
    }
    lines
}

/// 原典 0x0058d0d0: モデルの登録/削除。
/// ロック取得 → model が無ければキーで削除して解放し戻る。
/// あれば新規エントリを作り model と現在 tick を入れ、登録し、
/// 後処理 (エントリ識別子) を呼んでから解放する。
pub fn register_model(
    name: &str,
    has_model: bool,
    entry_id: u32,
    now: u32,
    events: &mut Vec<CacheEvent>,
    post_process: &mut dyn FnMut(u32),
) {
    events.push(CacheEvent::Lock);
    if !has_model {
        events.push(CacheEvent::Remove(name.to_string()));
        events.push(CacheEvent::Unlock);
        return;
    }
    events.push(CacheEvent::Insert(name.to_string()));
    events.push(CacheEvent::Touch(now));
    post_process(entry_id);
    events.push(CacheEvent::Unlock);
}

/// サービス要求 (名前と代替名)。
pub struct ServiceRequest {
    /// 主名 (文字列そのもの。空文字は不可)
    pub name: Option<String>,
    /// 代替名
    pub alt: Option<String>,
}

/// 原典 0x0058d340 / 0x0058d480: 名前引きによるモデル準備要求。
/// 要求が無い・名前が無い・名前が空なら false (ロックもしない)。
/// ロック取得 → 主名で引き、引けなければ代替名 (0x0058d340 は
/// 代替名ポインタと中身の両方を確認、0x0058d480 は中身のみ確認)
/// で引く。引ければ tick を現在値へ更新し、後処理 (エントリ) →
/// モデル準備呼出 → dirty 設定 → true。解放は常に行う。
/// 2 関数の差はモデル準備呼出の向かう先だけなので引数で受ける。
pub fn service_touch_model(
    request: Option<&ServiceRequest>,
    lookup: &mut dyn FnMut(&str) -> Option<u32>,
    now: u32,
    events: &mut Vec<CacheEvent>,
    post_process: &mut dyn FnMut(u32),
    prepare_model: &mut dyn FnMut(u32),
) -> bool {
    let request = match request {
        None => return false,
        Some(r) => r,
    };
    let name = match &request.name {
        None => return false,
        Some(n) if n.is_empty() => return false,
        Some(n) => n.clone(),
    };
    let mut result = false;
    events.push(CacheEvent::Lock);
    let found = lookup(&name).or_else(|| match &request.alt {
        Some(alt) => lookup(alt),
        None => None,
    });
    if let Some(entry) = found {
        events.push(CacheEvent::Touch(now));
        post_process(entry);
        prepare_model(entry);
        events.push(CacheEvent::MarkDirty);
        result = true;
    }
    events.push(CacheEvent::Unlock);
    result
}

/// 原典 0x0059b620: キー別スロット列の取得。
/// TLS ガード (値 0x1e) は基盤層。key が 0 なら何も返さない。
/// 本体が無ければタグ 0x25 で生成する。引き当てればそのスロット列を、
/// 無ければ新規ノード列を作って登録し、それを返す。
/// スロット列の実体はシーム (store) が保持する。
pub trait SlotStore {
    /// 本体が生成済みか
    fn has_body(&self) -> bool;
    /// 本体を生成する (タグ)
    fn create_body(&mut self, tag: i32);
    /// キーで引く
    fn lookup(&mut self, key: i32) -> Option<u32>;
    /// 新規ノード列を作って登録し、その識別子を返す
    fn create_and_insert(&mut self, key: i32) -> u32;
}

/// 原典 0x0059b620 本体 (上記コメント参照)。
pub fn get_slot_list(store: &mut dyn SlotStore, key: i32) -> Option<u32> {
    if key == 0 {
        return None;
    }
    if !store.has_body() {
        store.create_body(0x25);
    }
    if let Some(found) = store.lookup(key) {
        return Some(found);
    }
    Some(store.create_and_insert(key))
}

/// 原典 0x0059b750: スロット列内での対象の取得。
/// ロック取得 → key が 0 でなければスロット列を取り、要素 0 のみを
/// 調べる (原典のループ上限は 1)。対象のキーが key2 と一致すれば
/// それを結果とする。一致せず空きも無ければ要素 0 を結果とする。
/// 空きがあれば新規生成してそのスロットへ入れ、結果とする。
/// ロック解放後、結果を out へ代入する (代入は参照数の増減を伴う
/// シーム側の責務)。スロット列が 1 要素であることは正典の
/// ループ範囲 (i<1) からの確定事項。
pub fn get_or_create_slot(
    slots: Option<&mut [Option<(u32, i32)>]>,
    key: i32,
    key2: i32,
    create: &mut dyn FnMut() -> u32,
    events: &mut Vec<CacheEvent>,
) -> Option<u32> {
    events.push(CacheEvent::Lock);
    let mut result = None;
    if key != 0 {
        if let Some(slots) = slots {
            let mut free_slot: i32 = -1;
            let mut i = 0usize;
            while i < 1 {
                match slots[i] {
                    Some((object, object_key)) => {
                        if object_key == key2 {
                            result = Some(object);
                            break;
                        }
                    }
                    None => {
                        if free_slot == -1 {
                            free_slot = i as i32;
                        }
                    }
                }
                i += 1;
            }
            if result.is_none() {
                if free_slot < 0 {
                    result = slots[0].map(|(object, _)| object);
                } else {
                    let object = create();
                    slots[free_slot as usize] = Some((object, key2));
                    result = Some(object);
                }
            }
        }
    }
    events.push(CacheEvent::Unlock);
    result
}

/// 原典 0x0059c260: 現在テクスチャの破棄。
/// 所有者 (遅延取得はシーム) の生ポインタ相当があれば、
/// スマートポインタを空にし、全体グローバルも空にし、
/// 管理者へ (文字列グローバル, 0) で通知する。文字列実体はシーム。
pub fn clear_current_texture(
    has_raw_object: bool,
    events: &mut Vec<CacheEvent>,
    notify: &mut dyn FnMut(i32),
) {
    if has_raw_object {
        events.push(CacheEvent::Remove(String::new()));
        notify(0);
    }
}

/// 原典 0x0059ace0: マップ全体の破棄。
/// マップが無ければ何もしない (ロックもしない)。
/// ロック取得 → selective なら、走査しながら値がある要素について
/// 先頭オブジェクトの参照数が 1 以下 (または無し) のものだけ
/// 値を解放し要素を削除して先頭から走査し直す。走査後にマップの
/// 全エントリ数が 0 ならマップを片付けて破棄する (値が無い
/// エントリは削除対象外で残数に含まれる)。selective でなければ
/// 全要素の値を解放した後に片付けて破棄する。最後にロック解放。
/// 値の解放・マップ操作の実体はシーム (events への記録で表す)。
pub fn dispose_map(
    has_map: bool,
    selective: bool,
    entries: &[(u32, bool, Option<i64>)],
    events: &mut Vec<CacheEvent>,
) {
    if !has_map {
        return;
    }
    events.push(CacheEvent::Lock);
    if selective != false {
        // entries は (キー, 値があるか, 先頭オブジェクトの参照数)。
        // 値が無ければ対象外。値があり、先頭が無いか参照数が 1 以下
        // のものだけを解放・削除する (削除のたびに先頭から走査
        // し直す原典の形は、最終的な削除集合としては同じになる)。
        // 残数はマップの全エントリ数から削除数を引いた値で、
        // 値が無いエントリも残数に含まれる (正典の count 判定)。
        let mut remaining = entries.len();
        for (key, has_values, refs) in entries {
            if !has_values {
                continue;
            }
            let removable = match refs {
                None => true,
                Some(r) => *r <= 1,
            };
            if removable {
                events.push(CacheEvent::Remove(format!("{key}")));
                remaining -= 1;
            }
        }
        if remaining == 0 {
            events.push(CacheEvent::Remove(String::from("<map>")));
        }
    } else {
        for _ in entries {
            events.push(CacheEvent::Delegate(0));
        }
        events.push(CacheEvent::Remove(String::from("<map>")));
    }
    events.push(CacheEvent::Unlock);
}
