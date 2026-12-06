//! d12: アニメーションファイル読み込みの下書き。
//! 根拠: 原典本体 0x0042ea50 の計算トレース。
//! 注: 特殊でない側でアクターが無い場合の IsCharacter 参照、および
//! パスに区切りが無い場合の置換は原典では未定義動作（一致対象外）。
//! モデルではアクター無しは末尾処理へ進み、区切り無しは置換を省く。
//! 文字列定数は全てシームであり、内容は発明しない。

/// アクター情報モデル。
#[derive(Clone)]
pub struct ActorInfo {
    pub special: bool,
    pub is_actor: bool,
    pub is_character: bool,
    pub is_child: bool,
    /// 性別判定の結果。
    pub gender: u32,
    /// 種族型（あれば）。
    pub race_type: Option<u32>,
    /// 種族文脈。
    pub race_ctx: u32,
}

/// 0x0042ea50 のシーム。名前付き呼び出しは `record` へ順序どおり流れる。
pub struct AnimSeams {
    /// 骨格名シーム（先頭 8 文字を大小無視で比較）。
    pub skeleton_name: String,
    /// 特殊経路の基底シーム。
    pub special_base: String,
    /// 特殊経路のディレクトリシーム（先頭 7 文字を比較）。
    pub special_dir: String,
    /// 末尾置換シーム A。
    pub tail_a: String,
    /// 末尾置換シーム C。
    pub tail_c: String,
    /// 末尾置換シーム D（末尾処理用）。
    pub tail_d: String,
    /// 子供用接尾シーム。
    pub child_suffix: String,
    /// 男性用接尾シーム。
    pub male_suffix: String,
    /// 女性用接尾シーム。
    pub female_suffix: String,
    /// 種族名引きシーム。
    pub race_name: Box<dyn FnMut(u32) -> Option<String>>,
    /// 書式 A シーム（種族名から末尾文字列を作る）。
    pub fmt_a: Box<dyn FnMut(&str) -> String>,
    /// 書式 B シーム。
    pub fmt_b: Box<dyn FnMut(&str) -> String>,
    /// 走査シーム (パス, アイドルパス) -> リスト id。
    pub scan: Box<dyn FnMut(&str, &str) -> u32>,
    /// 骨格読み込みシーム (アイドルパス, 種族文脈) -> リスト id。
    pub load_skeleton: Box<dyn FnMut(&str, u32) -> u32>,
    /// リスト生成シーム。
    pub make_list: Box<dyn FnMut() -> u32>,
    /// アニメーションファイル名列シーム（モデル id はパス文字列で代用）。
    pub anim_files: Box<dyn FnMut(&str) -> Vec<String>>,
    /// イベント記録シーム。
    pub record: Box<dyn FnMut(&str)>,
}

fn starts_with_ci(s: &str, prefix: &str, n: usize) -> bool {
    let a: Vec<char> = s.chars().take(n).collect();
    let b: Vec<char> = prefix.chars().take(n).collect();
    a.len() == n
        && b.len() == n
        && a.iter()
            .zip(b.iter())
            .all(|(x, y)| x.eq_ignore_ascii_case(y))
}

fn submit(seams: &mut AnimSeams, list: u32, priority: i32, queued: u32, extra: Option<&str>) {
    match extra {
        Some(e) => (seams.record)(&format!(
            "submit:{list}:prio={priority}:queued={queued}:extra={e}"
        )),
        None => (seams.record)(&format!(
            "submit:{list}:prio={priority}:queued={queued}:extra=null"
        )),
    }
    (seams.record)(&format!("delete_list:{list}"));
}

fn scan_submit(seams: &mut AnimSeams, path: &str, idle: &str, priority: i32, queued: u32) {
    let list = (seams.scan)(path, idle);
    submit(seams, list, priority, queued, None);
}

/// 0x0042ea50: モデルのアニメーションファイルを読み込む。
#[allow(clippy::too_many_arguments)]
pub fn load_animation_files(
    seams: &mut AnimSeams,
    model_path: &str,
    priority: i32,
    queued: u32,
    actor: Option<&ActorInfo>,
    use_skeleton: bool,
    force_skeleton: bool,
) {
    let idle = model_path.to_string();
    let special = actor.map(|a| a.special).unwrap_or(false);
    if special {
        let a = actor.unwrap();
        let slash = idle.rfind('\\');
        let name_ok = match slash {
            Some(p) => starts_with_ci(&idle[p + 1..], &seams.skeleton_name, 8),
            None => false,
        };
        if slash.is_some() && name_ok {
            let mut path = seams.special_base.clone();
            if !starts_with_ci(&idle, &seams.special_dir, 7) {
                path.push_str(&seams.special_dir);
            }
            path.push_str(&idle);
            let extra_pos = path.rfind('\\').unwrap_or(0);
            let prefix = path[..extra_pos].to_string();
            let mut p = format!("{prefix}{}", seams.tail_a);
            scan_submit(seams, &p, &idle, priority, queued);
            if a.is_actor {
                if let Some(ty) = a.race_type {
                    if let Some(name) = (seams.race_name)(ty) {
                        if !name.is_empty() {
                            p = format!("{prefix}{}", (seams.fmt_a)(&name));
                            scan_submit(seams, &p, &idle, priority, queued);
                            p = format!("{prefix}{}", (seams.fmt_b)(&name));
                            scan_submit(seams, &p, &idle, priority, queued);
                        }
                    }
                }
            }
            p = format!("{prefix}{}", seams.tail_c);
            scan_submit(seams, &p, &idle, priority, queued);
        }
        return;
    }
    let weapon = idle.rfind('\\').map(|p| &idle[p + 1..]);
    let skeleton_named = weapon
        .map(|w| starts_with_ci(w, &seams.skeleton_name, 8))
        .unwrap_or(false);
    let mut went_tail = false;
    if ((weapon.is_some() && skeleton_named) || force_skeleton) && use_skeleton {
        let ctx = match actor {
            Some(a) if a.is_actor => a.race_ctx,
            _ => 0,
        };
        let list = (seams.load_skeleton)(&idle, ctx);
        submit(seams, list, priority, queued, None);
    } else if actor.map(|a| a.is_character).unwrap_or(false) {
        let a = actor.unwrap();
        let mut path = idle.clone();
        if let Some(dir) = path.rfind('\\') {
            let suffix = if a.is_child {
                &seams.child_suffix
            } else if a.gender == 1 {
                &seams.male_suffix
            } else {
                &seams.female_suffix
            };
            path = format!("{}{suffix}", &path[..dir]);
        }
        let list = (seams.make_list)();
        (seams.record)(&format!("new_list:{list}"));
        (seams.record)(&format!("char_load:{path}"));
        submit(seams, list, priority, queued, None);
    } else {
        went_tail = true;
    }
    let _ = went_tail;
    // 末尾処理（特殊でない側の合流先）。
    let files = (seams.anim_files)(model_path);
    if !files.is_empty() {
        let list = (seams.make_list)();
        for f in &files {
            (seams.record)(&format!("copy:{f}"));
        }
        let mut path = model_path.to_string();
        if let Some(idx) = path.rfind('\\') {
            path = format!("{}{}", &path[..idx], seams.tail_d);
        }
        submit(seams, list, priority, queued, Some(&path));
    }
}

#[cfg(test)]
#[path = "d12_tests.rs"]
mod tests;
