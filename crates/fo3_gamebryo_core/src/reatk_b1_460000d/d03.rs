//! d03: 0x0047d610, 0x00460340, 0x00471830 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／引数）として差し込む。

// ---------- 0x0047d610: アイテム価格の計算 ----------

/// 効果設定。
#[derive(Clone, Copy, Debug)]
pub struct EffectSettingData {
    /// 効果単価。
    pub cost: f32,
    /// フラグ8の有無（真なら大きさは全域設定から取る）。
    pub flag8: bool,
}

/// 効果項目。
#[derive(Clone, Copy, Debug)]
pub struct EffectItemData {
    /// 効果設定。
    pub setting: EffectSettingData,
    /// 大きさ（フラグ8でない場合の計算 seam 結果に対応する値）。
    pub magnitude: i32,
}

/// 付与情報。
#[derive(Clone, Debug)]
pub struct EnchInfo {
    /// 付与種別。
    pub ench_type: u32,
    /// 効果列。
    pub effects: Vec<EffectItemData>,
    /// 効果列の基礎価格（仮想関数 seam の結果）。
    pub effects_base: f32,
}

/// フォーム情報（型キャスト結果を畳んだもの）。
#[derive(Clone, Debug)]
pub struct FormInfo {
    /// 価格フォームとしての値（キャスト成功時のみ）。
    pub value: Option<i32>,
    /// 魔法アイテムとしてのキャスト成否。
    pub is_magic: bool,
    /// 魔法効果列の基礎価格。
    pub magic_base: f32,
    /// 付与（付与可能フォームかつ付与有りの場合のみ）。
    pub enchantment: Option<EnchInfo>,
    /// フォーム種別 ID。
    pub type_id: u8,
}

/// 0x0047d610 が使う外部呼び出しの seam 群。
pub trait CostSeams {
    /// スキル値を取得する。
    fn skill_level(&mut self, form: usize) -> u16;
    /// 価格・スキル・基礎価格の合成。
    fn combine_value(&mut self, value: f32, skill: f32, base: f32) -> f32;
    /// 全域設定値（フラグ8の効果の大きさ）。
    fn global_setting(&mut self) -> f32;
    /// プレイヤー用パーク倍率。
    fn player_mult_a(&mut self, actor: usize) -> f32;
    /// 非プレイヤー用パーク倍率。
    fn player_mult_b(&mut self, actor: usize) -> f32;
    /// パーク項目の適用（値を書き換える）。
    fn apply_perk_entry(&mut self, id: i32, who: usize, form: usize, value: &mut f32);
    /// 丸め。
    fn round_value(&mut self, v: f32) -> f32;
    /// 価格とモード1価格の合成。
    fn combine2(&mut self, a: f32, b: f32) -> f32;
    /// モード1の価格（自身の別メソッドに対応する seam）。
    fn cost_mode1(&mut self) -> f32;
    /// 行為者の所持金。
    fn actor_wealth(&mut self, actor: usize) -> u32;
}

/// 0x0047d610: フォームの価格を計算する。該当しないフォームは -1 を経て 0 に丸められる。
/// 上限・下限の向きは原典の比較ヘルパの定義どおり（プレイヤー側は元価格が下限、
/// 非プレイヤー側は元価格と所持金が上限）。
pub fn item_cost(
    form_token: usize,
    form: &FormInfo,
    apply_perks: bool,
    actor: usize,
    is_player: bool,
    player_token: usize,
    seams: &mut dyn CostSeams,
) -> f32 {
    let mut result: f32 = -1.0;
    if form.value.is_some() || form.is_magic {
        result = 0.0;
        if let Some(value) = form.value {
            if let Some(ench) = &form.enchantment {
                if ench.ench_type == 3 {
                    result = value as f32;
                    if result != 0.0 {
                        for item in &ench.effects {
                            let mag = if item.setting.flag8 {
                                seams.global_setting() as i32
                            } else {
                                item.magnitude
                            };
                            result += item.setting.cost * mag as f32;
                        }
                    }
                } else {
                    let skill = seams.skill_level(form_token) as f32;
                    let base = ench.effects_base;
                    if form.type_id == 0x19 {
                        result += value as f32;
                    } else {
                        result = seams.combine_value(value as f32, skill, base);
                    }
                }
            } else {
                result = value as f32;
            }
        } else {
            result = form.magic_base;
        }
        let orig = result;
        if apply_perks {
            if is_player {
                let mult = seams.player_mult_a(actor);
                result = mult * result;
                seams.apply_perk_entry(0x11, player_token, form_token, &mut result);
                result = seams.round_value(result);
                result = if result < orig { orig } else { result };
            } else {
                let mult = seams.player_mult_b(actor);
                result = mult * result;
                let mode1 = seams.cost_mode1();
                result = seams.combine2(result, mode1);
                seams.apply_perk_entry(0x11, actor, form_token, &mut result);
                result = seams.round_value(result);
                result = if result > orig { orig } else { result };
                let wealth = seams.actor_wealth(actor) as f32;
                result = if result > wealth { wealth } else { result };
            }
        } else {
            let mode1 = seams.cost_mode1();
            result = seams.combine2(result, mode1);
        }
    }
    if result > 0.0 { result } else { 0.0 }
}

// ---------- 0x00460340: 状態リセット ----------

/// アクションオブジェクトの状態。
#[derive(Clone, Copy, Debug)]
pub struct ActState {
    /// オブジェクトトークン。
    pub id: usize,
    /// フィールド 0x44 の有無。
    pub field44_present: bool,
    /// フィールド 0x58 の値。
    pub field58: Option<usize>,
}

/// リソースオブジェクト。
#[derive(Clone, Copy, Debug)]
pub struct ResObj {
    /// オブジェクトトークン。
    pub id: usize,
}

/// リセット対象の状態。
#[derive(Clone, Debug, Default)]
pub struct ResetState {
    /// フィールド 0x114。
    pub field114: u8,
    /// アニメーション（オフセット 0xD8）。
    pub anim: Option<usize>,
    /// 第1アクション（オフセット 0xF0）。
    pub act_f0: Option<ActState>,
    /// フィールド 0x54。
    pub field54: u8,
    /// フィールド 0xA4。
    pub fielda4: u16,
    /// フィールド 0x6C。
    pub field6c: i32,
    /// 第1リソース（オフセット 0x118）。
    pub res118: Option<ResObj>,
    /// 第2リソース（オフセット 0x11C）。
    pub res11c: Option<ResObj>,
    /// 第2アクション（オフセット 0xFC）。
    pub act_fc: Option<ActState>,
    /// フィールド 0x5A。
    pub field5a: u16,
    /// フィールド 0xAA。
    pub fieldaa: u16,
    /// フィールド 0x78。
    pub field78: i32,
    /// リスト（オフセット 0x128 の連鎖）の各ノード先頭値。
    pub list128: Vec<Option<usize>>,
    /// リスト消去 seam 実行済みか。
    pub list128_cleared: bool,
}

/// 0x00460340 が使う外部呼び出しの seam 群。
pub trait ResetSeams {
    /// 状態チェック。
    fn check(&mut self) -> i32;
    /// 通知（フィールド 0x114 を書き換える副作用がありうる）。
    fn notify(&mut self, index: i32, value: f32, field114: &mut u8);
    /// アニメーションのフェード。
    fn anim_fade(&mut self, anim: usize, target: usize, value: f32);
    /// アクション停止。
    fn act_stop(&mut self, act: usize, value: f32, flag: i32);
    /// 後段クリーンアップ。
    fn cleanup2(&mut self);
    /// リソースポインタのリセット seam（消去しない場合がある）。
    fn reset_resource(&mut self, res: &mut Option<ResObj>);
    /// 関数ポインタ経由の参照チェック（引数はオブジェクト+4 の位置）。
    fn query_ref(&mut self, ptr_plus4: usize) -> i32;
    /// リソースの解放。
    fn res_release(&mut self, res: usize);
    /// アニメーションのイーズ設定。
    fn anim_set_ease(&mut self, anim: usize, value: f32);
    /// ヒープ解放。
    fn heap_free(&mut self, ptr: Option<usize>);
}

/// リソース1件分の後処理: リセット seam の後、残っていれば参照チェックして
/// 0 なら解放し、いずれもポインタを空にする。
fn finish_resource(res: &mut Option<ResObj>, seams: &mut dyn ResetSeams) {
    if res.is_some() {
        seams.reset_resource(res);
    }
    if let Some(t) = *res {
        if seams.query_ref(t.id + 4) == 0 {
            seams.res_release(t.id);
        }
        *res = None;
    }
}

/// 0x00460340: 通知列→アクション停止→フィールド初期化→リソース後処理→
/// リスト解放の順で状態をリセットする。
/// 第2アクションは代入で消去された直後に同じ条件で判定されるため、
/// その分岐は原典でも到達しない（トレース保全のため形を残す）。
pub fn reset_state(state: &mut ResetState, seams: &mut dyn ResetSeams) {
    state.field114 = 0;
    if seams.check() != 1 {
        seams.notify(7, 0.0, &mut state.field114);
        if state.field114 == 0 {
            seams.notify(0, 0.0, &mut state.field114);
        }
    }
    seams.notify(1, 0.0, &mut state.field114);
    if seams.check() != 1 {
        seams.notify(2, 0.0, &mut state.field114);
    }
    seams.notify(3, 0.0, &mut state.field114);
    seams.notify(5, 0.0, &mut state.field114);
    seams.notify(6, 0.0, &mut state.field114);
    if let (Some(anim), Some(act)) = (state.anim, state.act_f0) {
        if act.field44_present {
            if let Some(target) = act.field58 {
                seams.anim_fade(anim, target, 0.0);
            }
            seams.act_stop(act.id, 0.0, 0);
        }
    }
    state.act_f0 = None;
    state.field54 = 0xff;
    state.fielda4 = 0xff;
    state.field6c = -1;
    seams.cleanup2();
    finish_resource(&mut state.res118, seams);
    finish_resource(&mut state.res11c, seams);
    state.act_fc = None;
    if let (Some(anim), Some(act)) = (state.anim, state.act_fc) {
        if act.field44_present {
            if let Some(target) = act.field58 {
                seams.anim_fade(anim, target, 0.0);
            }
            seams.act_stop(act.id, 0.0, 0);
        }
    }
    state.field5a = 0xff;
    state.fieldaa = 0xff;
    state.field78 = -1;
    if let Some(anim) = state.anim {
        seams.anim_set_ease(anim, 0.0);
    }
    for node in &state.list128 {
        seams.heap_free(*node);
    }
    state.list128_cleared = true;
}

