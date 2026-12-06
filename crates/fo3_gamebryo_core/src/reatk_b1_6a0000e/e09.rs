//! 0x006a0900: 効果ノードとエミッタの初期化。

/// 大域定数群（エミッタへ書き込む値）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmitterConsts {
    pub f130: f32,
    pub f134: f32,
    pub f144: f32,
    pub f148: f32,
    pub f150: f32,
    pub f138: f32,
    pub f13c: f32,
    pub i128: i32,
    pub c1: [f32; 3],
    pub c2: [f32; 3],
}

/// エミッタへ書き込まれた状態。色は alpha=1.0 を補った 4 成分。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmitterState {
    pub f130: f32,
    pub f134: f32,
    pub f144: f32,
    pub f148: f32,
    pub f150: f32,
    pub f138: f32,
    pub f13c: f32,
    pub i128: i32,
    pub c1: [f32; 4],
    pub c2: [f32; 4],
    pub b175: u8,
    pub b177: u8,
}

/// actor の要約。bones: None=ホルダなし、Some(None)=脊椎ボーンなし、Some(Some(id))=ボーン。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorIn {
    pub skeleton: Option<i32>,
    pub bones: Option<Option<i32>>,
    pub root: i32,
}

/// 初期化結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InitOut {
    pub property_flags: u32,
    pub bone50: Option<i32>,
    pub bone54: Option<i32>,
    pub emitter: Option<EmitterState>,
}

/// 0x006a0900: ノードを新規作成し、大域名のプロパティを取得（無ければ作成して追加）
/// してフラグに 1 を立てる。両 actor が揃わなければそこで終了。
/// 揃えばスケルトンへ装着し、エミッタを生成し、相手側ホルダから脊椎ボーンを
/// （無ければ第一 actor の root で代替）、自分側ホルダからもう一方のボーンを
/// （無ければ第二 actor の root で代替）取り、エミッタへ大域定数を書き込んで初期化する。
pub fn effect_init(
    has_property: bool,
    first: Option<ActorIn>,
    second: Option<ActorIn>,
    consts: &EmitterConsts,
    mut ev: impl FnMut(String),
) -> InitOut {
    ev("node_new".to_string());
    if !has_property {
        ev("prop_new".to_string());
    }
    let mut out = InitOut { property_flags: 1, bone50: None, bone54: None, emitter: None };
    let (first, second) = match (first, second) {
        (Some(f), Some(s)) => (f, s),
        _ => return out,
    };
    match first.skeleton {
        Some(id) => ev(format!("attach:{}", id)),
        None => ev("attach:null".to_string()),
    }
    ev("emitter_new".to_string());
    if let Some(bones) = second.bones {
        out.bone50 = Some(bones.unwrap_or(first.root));
    }
    if let Some(bones) = first.bones {
        out.bone54 = Some(bones.unwrap_or(second.root));
    }
    out.emitter = Some(EmitterState {
        f130: consts.f130,
        f134: consts.f134,
        f144: consts.f144,
        f148: consts.f148,
        f150: consts.f150,
        f138: consts.f138,
        f13c: consts.f13c,
        i128: consts.i128,
        c1: [consts.c1[0], consts.c1[1], consts.c1[2], 1.0],
        c2: [consts.c2[0], consts.c2[1], consts.c2[2], 1.0],
        b175: 0,
        b177: 1,
    });
    ev("emitter_init".to_string());
    out
}
