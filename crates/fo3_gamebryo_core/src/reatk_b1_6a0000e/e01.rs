//! 0x006b4080 / 0x006a6fd0: プロセス切替とコントローラ更新。

/// 0x006b4080: process を取得し、flag なら slot_cc(0)→対象ノード detach(1)→slot_310、
/// そうでなければ process のクリアと補助呼び出しを行う。process が無ければ何もしない。
/// node は process 内ホルダから index 0 で得たノード（ホルダが無ければ null）。
pub fn toggle_process(flag: bool, has_process: bool, node: Option<i32>, mut ev: impl FnMut(String)) {
    if !has_process {
        return;
    }
    if flag {
        ev("proc:slot_cc:0".to_string());
        ev(format!("detach:{}", node.map(|n| n.to_string()).unwrap_or_else(|| "null".to_string())));
        ev("owner:slot_310".to_string());
    } else {
        ev("proc:clear".to_string());
        ev("owner:helper".to_string());
    }
}

/// 0x006a6fd0 の対象オブジェクトの要約。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Subject {
    pub flag_f8: bool,
    pub link: Option<i32>,
    pub check0: bool,
}

/// 0x006a6fd0: 有効フラグが無ければ即 return。対象があれば、拡張フラグ時は
/// slot428(相手)→相手とリンク先があれば slot338(対象,相手,1,0,0,0,0,0,0,0,0,1,0)、
/// そうでなければ check(0) が真のとき apply(相手)。
pub fn controller_update(enabled: bool, subject: Option<Subject>, other: Option<i32>, mut ev: impl FnMut(String)) {
    if !enabled {
        return;
    }
    if let Some(x) = subject {
        if x.flag_f8 {
            ev(format!("slot428:{}", other.map(|n| n.to_string()).unwrap_or_else(|| "null".to_string())));
            if other.is_some() && x.link.is_some() {
                ev("slot338:1,0,0,0,0,0,0,0,0,1,0".to_string());
            }
        } else if x.check0 {
            ev(format!("apply:{}", other.map(|n| n.to_string()).unwrap_or_else(|| "null".to_string())));
        }
    }
}
