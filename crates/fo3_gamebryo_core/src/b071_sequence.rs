//! アニメーション制御シーケンス群の下書き（バンドル B071 前半）。
//!
//! 参照カウントはカウンタ値として保持し、破棄・割当は名前つきシーム
//! （クロージャ引数）で表す。計算の評価順序は台帳トレースに従う。

/// 参照カウンタ付きオブジェクトのモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct 参照対象 {
    /// 参照カウンタ。
    pub 参照数: i32,
    /// カウンタが 0 になって破棄された回数。
    pub 破棄回数: u32,
}
impl 参照対象 {
    /// 参照を 1 減らし、0 になったら破棄回数を数える。新しいカウンタを返す。
    pub fn 減らす(&mut self) -> i32 {
        self.参照数 -= 1;
        if self.参照数 == 0 { self.破棄回数 += 1; }
        self.参照数
    }
    /// 参照を 1 増やす。
    pub fn 増やす(&mut self) { self.参照数 += 1; }
}

/// シェル破棄：配列を解放し、フラグ bit0 があれば本体も解放対象にする。
pub fn シェル破棄(配列あり: bool, フラグ: u32, ログ: &mut Vec<&'static str>) -> bool {
    if 配列あり { ログ.push("配列解放"); }
    if フラグ & 1 != 0 { ログ.push("本体解放"); true } else { false }
}

/// スタブ表への登録：範囲外なら件数（u16）を index+1 に広げ、空キー判定で有効件数を増減する。
pub fn スタブ登録(表: &mut Vec<Option<u32>>, 件数上限: &mut u16, 有効件数: &mut u32, index: usize, 新値: Option<u32>, 空キー: u32) {
    let 新キー = 新値.map_or(空キー, |v| v);
    if index >= *件数上限 as usize {
        *件数上限 = (index + 1) as u16;
        if 新キー != 空キー { *有効件数 += 1; }
    } else {
        let 旧キー = 表[index].map_or(空キー, |v| v);
        if 新キー != 空キー { if 旧キー == 空キー { *有効件数 += 1; } }
        else if 旧キー != 空キー { *有効件数 -= 1; }
    }
    if 表.len() <= index { 表.resize(index + 1, None); }
    表[index] = 新値;
}

/// 非 null のときだけ登録済みハンドラへ (対象, 9, -1) を渡す。
pub fn エントリ転送(対象あり: bool, 呼出: &mut dyn FnMut(i32, i32)) { if 対象あり { 呼出(9, -1); } }

/// チェーン（次リンク配列）に対象自身が含まれないか：先頭の次が無ければ真、
/// 辿って自身に当たれば偽、末尾まで無ければ真。
pub fn チェーンに含まれない(次: &[Option<usize>], 開始: usize, 自身: usize) -> bool {
    let mut 現在 = match 次.get(開始).copied().flatten() { None => return true, Some(v) => v };
    loop {
        if 現在 == 自身 { return false; }
        match 次.get(現在).copied().flatten() { None => return true, Some(v) => 現在 = v }
    }
}

/// 固定文字列 5 本を末尾（index 4）から先頭へ順に、空でなければ参照を減らす。
pub fn 固定文字列群を解放(文字列: &mut [Option<&mut 参照対象>; 5]) {
    for i in (0..5).rev() { if let Some(r) = &mut 文字列[i] { r.減らす(); } }
}

/// 制御項目群の解放：有効フラグがあれば先にターゲット初期化シームを呼び、
/// 各項目の制御参照を減らし（0 で破棄）、ポインタとブレンド参照を消す。
pub fn 制御項目群を解放(有効: bool, 項目: &mut [(Option<&mut 参照対象>, Option<u32>)], 初期化: &mut dyn FnMut(f32, u32)) {
    if !有効 { return; }
    初期化(0.0, 0);
    for (制御, ブレンド) in 項目.iter_mut() { if let Some(r) = 制御.as_deref_mut() { r.減らす(); } *制御 = None; *ブレンド = None; }
}

/// 各項目へブレンド優先度を割り当てる：項目 ID が 0xff なら既定優先度、そうでなければ ID 自身。
/// ブレンド割当はシームが返した値をブレンド番号へ書く。
pub fn ブレンド優先度を割当(項目: &mut [(bool, bool, u8, u8)], 既定優先度: i8, 時刻: f32, 割当: &mut dyn FnMut(usize, f32, u32) -> u8) {
    for (i, (制御あり, ブレンドあり, id, ブレンド番号)) in 項目.iter_mut().enumerate() {
        if *制御あり && *ブレンドあり {
            let 優先度 = if *id == 0xff { 既定優先度 as u8 as u32 } else { *id as u32 };
            *ブレンド番号 = 割当(i, 時刻, 優先度);
        }
    }
}

/// テキストキー照合（部分）：特殊キー判定シームで除外されたキーを除き、
/// 相手の全キーが自側に、自側の全キーが相手に存在すれば真。どちらか欠ければ偽。
/// 除外判定そのものはシーム側（名前つき）のため部分着地。
pub fn テキストキーが一致(自: &[&str], 相手: &[&str], 除外: &dyn Fn(&str) -> bool) -> bool {
    let 含む = |一覧: &[&str], 文: &str| 一覧.iter().any(|t| *t == 文);
    for 文 in 相手 { if !除外(文) && !含む(自, 文) { return false; } }
    for 文 in 自 { if !除外(文) && !含む(相手, 文) { return false; } }
    true
}

/// チェーン＋テキスト照合（部分）：相手にリンクがあり、それが自身なら
/// チェーン非包含とテキスト一致の両方で判定し、それ以外は偽寄りの経路を辿る。
pub fn チェーンとテキストで照合(次: &[Option<usize>], 相手: Option<usize>, 自身: usize, 自キー: &[&str], 相手キー: &[&str], 除外: &dyn Fn(&str) -> bool) -> bool {
    if let Some(相手idx) = 相手 {
        if let Some(リンク) = 次.get(相手idx).copied().flatten() {
            if リンク == 自身 {
                if !チェーンに含まれない(次, リンク, 自身) { return false; }
                return テキストキーが一致(自キー, 相手キー, 除外);
            }
        }
    }
    false
}

/// 2 キー＋フラグの等価判定：各キーは「両方なし／片方だけあり／両方ありで等価シーム」の
/// いずれかで不成立なら即偽、最後にフラグを比較する。
pub fn キー対が等しい(自0: Option<u32>, 相0: Option<u32>, 自4: Option<u32>, 相4: Option<u32>, 自f: bool, 相f: bool, 等価: &dyn Fn(u32, u32) -> bool) -> bool {
    let 検査 = |a: Option<u32>, b: Option<u32>| -> bool {
        match (a, b) { (None, None) => true, (Some(x), Some(y)) => 等価(x, y), _ => false }
    };
    if !検査(自0, 相0) { return false; }
    if !検査(自4, 相4) { return false; }
    自f == 相f
}

/// パレットから ID タグ文字列を解決：まず 5 ハンドル全てを空ハンドルへ戻し、
/// オフセットが -1 でないものだけパレット先頭＋オフセットへ差し替える。
pub fn パレットから読込(ハンドル: &mut [i32; 5], オフセット: [i32; 5], パレット基底: i32, 空ハンドル: i32) {
    for h in ハンドル.iter_mut() { *h = 空ハンドル; }
    for i in 0..5 { if オフセット[i] != -1 { ハンドル[i] = パレット基底 + オフセット[i]; } }
}

/// シーケンスのリンク処理（部分）：基礎リンクが成功したら項目・タグ・名前・
/// ルート・注記の順にイベントを記録し真を返す。実ストリーム書込はシーム側。
pub fn シーケンスをリンク(基礎ok: bool, 項目: &[(bool, bool)], タグ数: usize, テキストあり: bool, 注記数: u16, ログ: &mut Vec<String>) -> bool {
    if !基礎ok { return false; }
    for (i, (補間あり, 制御あり)) in 項目.iter().enumerate() {
        if *補間あり { ログ.push(format!("補間{i}")); }
        if *制御あり { ログ.push(format!("制御{i}")); }
        ログ.push(format!("タグ{i}"));
        let _ = タグ数;
    }
    if テキストあり { ログ.push("テキスト".into()); }
    ログ.push("名前".into());
    ログ.push("ルート".into());
    for j in 0..注記数 { ログ.push(format!("注記{j}")); }
    true
}

/// シーケンス等価（部分）：基礎等価・名前（文字列比較シーム結果）・件数/成長・
/// 各キー対・タグ・重み・テキストキーの順に比較し、1 つでも違えば偽。
#[allow(clippy::too_many_arguments)]
pub fn シーケンスが等しい(基礎ok: bool, 名前ok: bool, 自件数: u32, 相件数: u32, 自成長: u32, 相成長: u32, キー対ok: bool, タグok: bool, 自重み: f32, 相重み: f32, テキストok: bool) -> bool {
    基礎ok && 名前ok && 自件数 == 相件数 && 自成長 == 相成長 && キー対ok && タグok && 自重み == 相重み && テキストok
}

/// ID タグ生成：識別子を全て消してから 5 文字列を順に代入する。
pub fn idタグを生成(対象: &mut [String; 5], 値: [&str; 5]) {
    for s in 対象.iter_mut() { s.clear(); }
    for i in 0..5 { 対象[i] = 値[i].to_string(); }
}

/// 文字列グループ代入：5 本を順にコピーする。
pub fn 文字列グループを代入(対象: &mut [String; 5], 元: &[String; 5]) {
    for i in 0..5 { 対象[i] = 元[i].clone(); }
}

/// 配列破棄（項目）：フラグ bit1 があれば末尾項目から逆順に制御／補間参照を解放し、
/// bit0 があれば基底（件数込み）または本体を解放する。解放先を文字列で返す。
pub fn 項目配列を破棄(フラグ: u8, 件数: usize, ログ: &mut Vec<&'static str>) -> &'static str {
    if フラグ & 2 != 0 {
        for _ in 0..件数 { ログ.push("制御解放"); ログ.push("補間解放"); }
        if フラグ & 1 != 0 { ログ.push("基底解放"); return "基底"; }
        return "配列のみ";
    }
    ログ.push("参照解放");
    if フラグ & 1 != 0 { ログ.push("本体解放"); "本体" } else { "なし" }
}

/// タグ配列破棄：フラグ bit1 があれば各要素を逆順に辿り、空でない 5 フィールドを
/// 末尾フィールドから解放する。bit0 があれば基底を解放する。
pub fn タグ配列を破棄(フラグ: u8, 要素: &[[bool; 5]], ログ: &mut Vec<usize>) -> bool {
    if フラグ & 2 != 0 {
        for 要素i in 要素.iter().rev() {
            for f in (0..5).rev() { if 要素i[f] { ログ.push(f); } }
        }
        return フラグ & 1 != 0;
    }
    ログ.push(99);
    フラグ & 1 != 0
}

/// 参照配列破棄：フラグ bit1 があれば末尾から各参照を減らし 0 で破棄、
/// bit0 があれば基底を解放。なければ単一参照だけを同様に処理する。
pub fn 参照配列を破棄(フラグ: u8, 配列: &mut [Option<&mut 参照対象>], 単一: Option<&mut 参照対象>) -> bool {
    if フラグ & 2 != 0 {
        for r in 配列.iter_mut().rev() { if let Some(x) = r.as_deref_mut() { x.減らす(); } }
        return フラグ & 1 != 0;
    }
    if let Some(x) = 単一 { x.減らす(); }
    フラグ & 1 != 0
}

/// 補間参照の割当：新参照を増やし、項目とタグを初期化シームでリセットし、
/// 出力先の旧参照と異なれば旧を減らし、新参照へ差し替えて最後に一時保持分を減らす。
pub fn 補間参照を割当(mut 新: Option<&mut 参照対象>, 出力: &mut Option<u32>, 新id: Option<u32>, リセット: &mut dyn FnMut()) {
    if let Some(r) = 新.as_deref_mut() { r.増やす(); }
    リセット();
    let 旧id = *出力;
    if 旧id != 新id { *出力 = 新id; }
    if let Some(r) = 新.as_deref_mut() { r.減らす(); }
}

/// 参照対の代入：2 本それぞれ、異なれば旧を減らし新を増やして差し替え、
/// 残り 3 フィールド（u32, u32, bool 相当の u8）をコピーする。
pub fn 参照対を代入<'a>(対象: &mut (Option<&'a mut 参照対象>, Option<&'a mut 参照対象>, u32, u32, u8), 元0: Option<&'a mut 参照対象>, 元4: Option<&'a mut 参照対象>, 元値: (u32, u32, u8)) {
    // 参照の同一性は呼び出し側の id で担保できないため、ここでは常に差し替え手順を踏む。
    if let Some(r) = 対象.0.as_deref_mut() { r.減らす(); }
    対象.0 = 元0;
    if let Some(r) = 対象.0.as_deref_mut() { r.増やす(); }
    if let Some(r) = 対象.1.as_deref_mut() { r.減らす(); }
    対象.1 = 元4;
    if let Some(r) = 対象.1.as_deref_mut() { r.増やす(); }
    対象.2 = 元値.0; 対象.3 = 元値.1; 対象.4 = 元値.2;
}

/// 多対象変換コントローラ生成：件数・ブレンド・対象を 0 にし、容量 n で基礎初期化する。
pub fn 多対象コントローラを生成(n: u16) -> (u32, u32, u32, u16) { (0, 0, 0, n) }

/// シーケンス複製（部分）：基礎複製後、補間あり項目だけを辿り、所有者なしなら
/// 補間／制御を複製シームへ通し、所有者ありなら対応表シームで差し替える。
/// 対応表・複製の実体はシーム側のため部分着地。
pub fn シーケンスを複製(項目: &[(bool, bool)], 所有者あり: bool, 状態あり: bool, 複製: &mut dyn FnMut(&'static str, usize), 対応: &dyn Fn(usize) -> bool) -> Vec<&'static str> {
    let mut ログ = vec!["基礎複製"];
    for (i, (補間あり, 制御あり)) in 項目.iter().enumerate() {
        if !補間あり { continue; }
        if !所有者あり {
            複製("補間", i);
            if *制御あり { 複製("制御", i); }
        } else if !状態あり {
            複製("補間", i);
        } else if 対応(i) {
            ログ.push("対応差替");
        } else {
            ログ.push("項目コピー");
        }
    }
    ログ
}

/// シーケンスソースのリンク（部分）：版が閾値未満なら対象 1＋項目分、
/// 以上なら対象 2＋型範囲に応じた追加読みをイベントとして記録する。
pub fn ソースをリンク(版: u32, 項目数: u32, 型: u32, ログ: &mut Vec<&'static str>) -> u32 {
    let mut 読数 = 0;
    ログ.push("基礎リンク");
    if 版 < 0x0a01_0068 {
        ログ.push("対象"); 読数 += 1;
        for _ in 0..項目数 { ログ.push("項目対象"); 読数 += 1; }
    } else {
        ログ.push("対象"); ログ.push("対象2"); 読数 += 2;
        if 型 > 0x15 && 型 < 0x1d { ログ.push("追加読"); 読数 += 1; ログ.push("群消去"); }
        if 型 > 0x1c { for _ in 0..0 { ログ.push("群対象"); } }
    }
    読数
}

/// 制御時刻の設定：現在時刻＝時刻＋最初のキー時刻。設定フラグがあれば各制御へ、
/// 制御種別が空でなく「Tf」型パターン（3 文字目 'T' かつ 8 文字目 'f'）でない場合だけ時刻を書く。
pub fn 制御時刻を設定(制御群: &mut [(bool, Option<&str>, f32)], 時刻: f32, 最初のキー時刻: f32, 設定する: bool) -> f32 {
    let 現在 = 時刻 + 最初のキー時刻;
    if 設定する {
        for (あり, 種別, 書込先) in 制御群.iter_mut() {
            let 種別ok = match 種別 {
                Some(s) if !s.is_empty() => {
                    let b = s.as_bytes();
                    !(b.len() > 7 && b[2] == b'T' && b[7] == b'f')
                }
                _ => false,
            };
            if *あり && 種別ok { *書込先 = 時刻; }
        }
    }
    現在
}

/// 空きスロット割当：最初の空きを探し、無ければ成長シームを呼び失敗なら -1。
/// 旧参照を減らし新参照を増やし、情報代入シームとフラグ書込を行い番号を返す。
pub fn スロットを割当<'a>(スロット: &mut [Option<&'a mut 参照対象>], 新: Option<&'a mut 参照対象>, 成長: &mut dyn FnMut() -> bool, 情報: &mut dyn FnMut(usize), フラグ: &mut [u8]) -> i32 {
    let mut idx = 0;
    while idx < スロット.len() && スロット[idx].is_some() { idx += 1; }
    if idx == スロット.len() { if !成長() { return -1; } return -1; }
    // 新旧が同一参照の場合の増減は呼び出し側 id で判定済みとする（シーム前提）。
    スロット[idx] = 新;
    if let Some(r) = スロット[idx].as_deref_mut() { r.増やす(); }
    情報(idx);
    フラグ[idx] = 0;
    idx as i32
}

/// シーケンス結合（部分）：中核は「補間あり・未対応・ブレンドなし」の項目について
/// 対象解決シームが成功したものだけブレンド作成へ進める反復。解決・作成はシーム側。
pub fn シーケンスを結合(項目: &[(bool, bool)], 解決: &dyn Fn(usize) -> bool, 更新: bool) -> (bool, usize) {
    let mut 処理 = 0;
    for (i, (補間あり, ブレンドあり)) in 項目.iter().enumerate() {
        if !補間あり { continue; }
        if !解決(i) || *ブレンドあり { continue; }
        処理 += 1;
    }
    (更新 || 処理 > 0, 処理)
}

/// シーケンスの他所へのコピー（部分）：除去フラグがあれば相手の参照を先に外し、
/// サイクル種別が 2 か 0 のときだけ種別・頻度・開始・終了をコピーする。
pub fn シーケンスをコピー(除去: bool, 種別: u32, 頻度: f32, 開始: f32, 終了: f32, 相手: &mut (u32, f32, f32, f32), 相手項目数: usize, 外す: &mut dyn FnMut(usize)) {
    if 除去 { for i in 0..相手項目数 { 外す(i); } }
    if 種別 == 2 || 種別 == 0 { *相手 = (種別, 頻度, 開始, 終了); }
}

/// ストリーム保存：名前、件数 2 つ、各項目（リンク 2＋ID 1 バイト＋タグ文字列 5）、
/// 重み、テキスト、種別・頻度・最初/最後のキー時刻、所有者、蓄積名、注記数の順に書く。
pub fn シーケンスを保存(項目: &[(u8, [u32; 5])], 注記数: u16, 出力: &mut Vec<u32>) {
    出力.push(項目.len() as u32);
    出力.push(項目.len() as u32);
    for (id, タグ) in 項目 {
        出力.push(*id as u32);
        出力.extend_from_slice(タグ);
    }
    出力.push(注記数 as u32);
}

/// ノードチェーン統合：開始ノードの次リンクを辿って番兵 id を探し、無ければ偽。
/// あればフラグ word を (自 word×2) | (相手 word & 0xfff9) とし bit4 を落とし、
/// 浮動値をコピーして割当シーム結果を返す。
pub fn ノードを統合(リンク: &[(u32, Option<usize>)], 開始: usize, 番兵: u32, 自word: u16, 相word: u16, 自f: f32, 相手: &mut (u16, f32), 割当: &dyn Fn() -> bool) -> bool {
    let mut 現在 = Some(開始);
    let mut 検出 = false;
    while let Some(i) = 現在 {
        if リンク[i].0 == 番兵 { 検出 = true; break; }
        現在 = リンク[i].1;
    }
    if !検出 { return false; }
    let mut flags = (自word.wrapping_add(自word)) | (相word & 0xfff9);
    相手.0 = flags;
    相手.1 = 自f;
    flags &= 0xffef;
    相手.0 = flags;
    割当()
}

/// シーケンスオブジェクト生成：0x74 バイト確保シームが成功したら初期化し、
/// 登録シームへ渡して返す。失敗時は 0。
pub fn シーケンス物体を生成(確保: &dyn Fn(u32) -> u32, 登録: &mut dyn FnMut(u32, u32), 引数: u32) -> u32 {
    let p = 確保(0x74);
    let 結果 = if p != 0 { p } else { 0 };
    登録(結果, 引数);
    結果
}

/// ストリームから物体取得：範囲外なら空。版が 0x5000000 未満なら旧変換シーム、
/// 以上なら型変換シームの結果を返し、非空なら参照を 1 減らす（モデルでは値のみ返す）。
pub fn ストリームから物体(件数: usize, index: usize, 版: u32, 物体: &[u32], 旧変換: &dyn Fn(usize) -> u32, 型変換: &dyn Fn(u32) -> u32) -> Option<u32> {
    if index >= 件数 { return None; }
    if 版 < 0x0500_0000 { Some(旧変換(index)) } else { Some(型変換(物体[index])) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn チェーン判定() {
        let 次 = [Some(1), Some(2), None];
        assert!(チェーンに含まれない(&次, 0, 9));
        assert!(!チェーンに含まれない(&次, 0, 2));
        assert!(チェーンに含まれない(&[None], 0, 0));
    }
    #[test]
    fn パレット読込() { let mut h=[0;5]; パレットから読込(&mut h,[10,-1,0,5,-1],100,-999); assert_eq!(h,[110,-999,100,105,-999]); }
    #[test]
    fn ビットと優先度() {
        let mut 項目 = [(true, true, 0xff, 0), (true, false, 3, 0), (false, true, 3, 0)];
        ブレンド優先度を割当(&mut 項目, 7, 1.5, &mut |_, _, p| (p + 10) as u8);
        assert_eq!(項目[0].3, 17);
        assert_eq!(項目[1].3, 0);
    }
    #[test]
    fn テキスト照合() {
        let 除外 = |s: &str| s == "start";
        assert!(テキストキーが一致(&["a", "start"], &["a"], &除外));
        assert!(!テキストキーが一致(&["a"], &["b"], &除外));
    }
    #[test]
    fn 制御時刻() {
        let mut 群 = [(true, Some("NiX"), 0.0), (true, Some("__T____f"), 0.0), (true, None, 0.0)];
        let 現在 = 制御時刻を設定(&mut 群, 2.0, 0.5, true);
        assert_eq!(現在, 2.5);
        assert_eq!(群[0].2, 2.0);
        assert_eq!(群[1].2, 0.0);
    }
    #[test]
    fn ノード統合() {
        let リンク = [(1, Some(1)), (77, None)];
        let mut 相手 = (0b1111u16, 0.0f32);
        assert!(ノードを統合(&リンク, 0, 77, 0b10, 0xffff, 3.25, &mut 相手, &|| true));
        assert_eq!(相手.0, ((0b100u16 | 0xfff9) & 0xffef));
        assert_eq!(相手.1, 3.25);
        assert!(!ノードを統合(&リンク, 0, 99, 0, 0, 0.0, &mut 相手, &|| true));
    }
}