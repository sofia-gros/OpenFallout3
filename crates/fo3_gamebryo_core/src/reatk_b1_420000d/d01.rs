//! d01: アニメーション KF 読み込みと未使用モデル破棄の下書き。
//! 根拠: 原典本体 0x0042d160 / 0x00430090 の計算トレース。

/// 0x0042d160 の未同定 callee 群のシーム。
pub struct KfSeams {
    /// アーカイブ内パスのスロット引き（第2引数はスロット番号）。
    pub lookup: Box<dyn FnMut(&str, i32) -> u32>,
    /// 1 件読み込み（対象, 前の結果）。戻り値が捨てられる呼び出しもある。
    pub load_one: Box<dyn FnMut(u32, u32) -> u32>,
    /// ディレクトリ走査（走査パス, 基準名, 真, 追加先リスト）。リスト id を返す。
    pub scan: Box<dyn FnMut(&str, &str, bool, u32) -> u32>,
    /// リスト登録（名前, リスト, フラグ）。
    pub register: Box<dyn FnMut(&str, u32, bool)>,
    /// リストの残り要素を先頭から取り出した順序で返すシーム。
    pub list_items: Box<dyn FnMut(u32) -> Vec<u32>>,
    /// 取り出した要素の登録先シーム。
    pub sink_item: Box<dyn FnMut(u32)>,
    /// リスト破棄シーム。
    pub delete_list: Box<dyn FnMut(u32)>,
}

/// 0x0042d160: KF ファイル群の読み込み。
/// メモリ文脈タグ 0x33 のガードを張ったうえで、アーカイブ経路か走査経路の
/// いずれかを実行する。イベント列には文脈入場だけを記録する（復元は RAII）。
pub fn load_kf_files(
    archive_present: bool,
    path: &str,
    load_locomotion: bool,
    arg2: bool,
    index: i32,
    seams: &mut KfSeams,
    events: &mut Vec<String>,
) -> u32 {
    events.push("ctx_enter:0x33".to_string());
    if archive_present && (seams.lookup)(path, 0) != 0 {
        let mut ret: u32 = 0;
        if index == 12 {
            for i in 0..12 {
                if ret != 0 {
                    let src = (seams.lookup)(path, i);
                    let _ = (seams.load_one)(src, ret);
                } else {
                    let src = (seams.lookup)(path, i);
                    ret = (seams.load_one)(src, 0);
                }
            }
        } else if index != 0 && arg2 {
            let src = (seams.lookup)(path, 0);
            ret = (seams.load_one)(src, 0);
            let src = (seams.lookup)(path, index);
            let _ = (seams.load_one)(src, ret);
        } else {
            let src = (seams.lookup)(path, index);
            ret = (seams.load_one)(src, 0);
        }
        return ret;
    }
    let mut buf = String::from("Data\\Meshes\\");
    buf.push_str(path);
    let cut = match buf.rfind('\\') {
        Some(p) => p,
        None => return 0,
    };
    buf.truncate(cut);
    buf.push_str("\\*.KF");
    let mut res = (seams.scan)(&buf, path, true, 0);
    if load_locomotion && !path.is_empty() {
        let mut buf3 = String::from(path);
        if let Some(pa) = buf3.rfind('\\') {
            buf3.truncate(pa);
            buf3.push_str("\\Locomotion\\");
            buf.truncate(cut);
            buf.push_str("\\Locomotion\\*.KF");
            if res == 0 {
                res = (seams.scan)(&buf, &buf3, true, 0);
            } else {
                let _ = (seams.scan)(&buf, &buf3, true, res);
            }
            buf3.push_str("Hurt\\");
            buf3.push_str("IdleAnims");
            buf.truncate(cut);
            buf.push_str("\\Locomotion\\Hurt\\*.KF");
            let hurt = (seams.scan)(&buf, &buf3, true, 0);
            if hurt != 0 {
                (seams.register)(&buf3, hurt, true);
                for item in (seams.list_items)(hurt) {
                    (seams.sink_item)(item);
                }
                (seams.delete_list)(hurt);
            }
        }
    }
    (seams.register)(path, res, false);
    res
}

/// 0x00430090 のマップ要素モデル（キーは文字列、2 つのカウンタの和で判定）。
pub struct PurgeEntry {
    pub key: String,
    pub sum_a: i32,
    pub sum_b: i32,
    /// アニメーション側のローダ id（0 は無し）。
    pub loader: u32,
}

/// 0x00430090 の所有者状態モデル。
pub struct PurgeState {
    /// 遅延フラグ（本体フィールド +0x2c）。
    pub deferred: u8,
    pub models: Vec<PurgeEntry>,
    pub anims: Vec<PurgeEntry>,
    pub events: Vec<String>,
}

/// 0x00430090: 参照ゼロのモデル／アニメーションを破棄する。
/// `settings_bit1` は設定大域の有無とビット 1 を表す（None は大域なし）。
/// `loader_size` はローダの型サイズ引きシーム。
pub fn purge_unused_models(
    state: &mut PurgeState,
    flag: bool,
    settings_bit1: Option<bool>,
    loader_size: &mut dyn FnMut(u32) -> u32,
) {
    if !flag {
        if let Some(true) = settings_bit1 {
            state.deferred = 1;
            return;
        }
    }
    let mut i = 0;
    while i < state.models.len() {
        let e = &state.models[i];
        if e.sum_a + e.sum_b == 0 {
            let e = state.models.remove(i);
            state.events.push(format!("remove:{}", e.key));
            state.events.push(format!("destroy:{}", e.key));
            state.events.push(format!("free:{}", e.key));
        } else {
            i += 1;
        }
    }
    let mut i = 0;
    while i < state.anims.len() {
        let e = &state.anims[i];
        let mut drop_it = false;
        if e.sum_a + e.sum_b == 0 {
            if e.loader == 0 {
                drop_it = true;
            } else {
                let loader = e.loader;
                // 原典は同じ引きを 2 回評価する（短絡の右辺でもう一度呼ぶ）。
                if loader_size(loader) < 0x5c || loader_size(loader) >= 0x61 {
                    drop_it = true;
                }
            }
        }
        if drop_it {
            let e = state.anims.remove(i);
            state.events.push(format!("remove:{}", e.key));
            state.events.push(format!("destroy:{}", e.key));
            state.events.push(format!("free:{}", e.key));
        } else {
            i += 1;
        }
    }
    state.deferred = 0;
}

#[cfg(test)]
#[path = "d01_tests.rs"]
mod tests;
