//! m05: ゲームセッション終了・表値のスケール取得。

/// ゲームセッションの可変状態（大域オブジェクトの写し）。
#[derive(Clone, Debug)]
pub struct GameState {
    pub present: bool,
    pub flag74: bool,
    pub flag75: bool,
    pub flag76: bool,
    pub inner_active: bool,
    pub has_result: bool,
}

/// 0x006f99e0: セッション終了。大域があれば flag75=0・flag74=1 とし、
/// param1 が非 0 なら flag76=1。内部が active で結果があれば結果へ 0.0 を設定し
/// 内部の2セッタへ 0 を渡す。flag76 が偽なら通知 (0,2,0,1,1) を送り、
/// 真なら flag76 を 0 に戻す。大域を 0 にし、param2 が 0 なら timescale を復元値へ戻す。
/// 大域が無ければ大域を 0 にするだけ（既に空）。
#[allow(clippy::too_many_arguments)]
pub fn end_game_session(
    param1: i32,
    param2: i32,
    global: &mut Option<()>,
    game: &mut GameState,
    timescale: &mut f32,
    restore_value: f32,
    set_result: &mut dyn FnMut(f32),
    set_inner_a: &mut dyn FnMut(i32),
    set_inner_b: &mut dyn FnMut(i32),
    notify: &mut dyn FnMut(i32, i32, i32, i32, i32),
) {
    if game.present {
        game.flag75 = false;
        game.flag74 = true;
        if param1 != 0 {
            game.flag76 = true;
        }
        if game.inner_active && game.has_result {
            set_result(0.0);
            set_inner_a(0);
            set_inner_b(0);
        }
        if !game.flag76 {
            notify(0, 2, 0, 1, 1);
        } else {
            game.flag76 = false;
        }
        *global = None;
        if param2 == 0 {
            *timescale = restore_value;
        }
    } else {
        *global = None;
    }
}

/// 0x006f50c0: 大域所有者の context を取り、表値を先に評価して
/// (context, 種別16, 表値) の seam 結果に入力値を掛けて返す。第2引数は原典どおり未使用。
pub fn scaled_table_value(
    value: f32,
    owner: u32,
    context: u32,
    table_value: &mut dyn FnMut(u32) -> f32,
    scale_lookup: &mut dyn FnMut(u32, i32, f32) -> f32,
) -> f32 {
    let tv = table_value(owner);
    scale_lookup(context, 16, tv) * value
}
