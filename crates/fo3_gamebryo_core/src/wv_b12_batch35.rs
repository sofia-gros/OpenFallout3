//! バッチ35: VA 0077ea90（統計情報のファイル出力）。

/// インベントリ項目の見え方。
#[derive(Clone)]
pub struct InvEntryView {
    pub name: String,
    pub form_id: u32,
    pub count: u32,
}

/// チャレンジ項目の見え方。
pub struct ChallengeView {
    pub active: bool,
    pub progress: Option<(String, u32)>,
}

/// VA 0077ea90: 統計情報のファイル出力。ファイルを開き、書式付きの行を
/// 順に書き出す。開けなければ何もしない。
#[allow(clippy::too_many_arguments)]
pub fn dump_statistics(
    difficulty: i32,
    file_name: &str,
    player_name_global: &str,
    days: i32,
    difficulty_name: String,
    full_name: String,
    race_name: String,
    sex_name: String,
    level: i32,
    attr_0x18: i32,
    inventory: Vec<Option<InvEntryView>>,
    attr_block: [i32; 0xe],
    special: [(i32, i32); 7],
    skills: [(i32, i32); 0x14],
    changes_present: bool,
    changes_text: String,
    changes_count: i32,
    pos: (f32, f32),
    value_f577: i32,
    health_regen: f32,
    challenges: Vec<ChallengeView>,
    quest_stats: [i32; 0x1a],
    cell_line: String,
    death: Option<DeathView>,
    killer: Option<KillerView>,
    mut open_file: impl FnMut(&str) -> Option<usize>,
    mut seek_end: impl FnMut(usize),
    mut write_line: impl FnMut(usize, &str),
    mut close_file: impl FnMut(usize),
    mut format_str: impl FnMut(&str, &str) -> String,
    mut format_int: impl FnMut(i32) -> String,
    mut format_pair: impl FnMut(f32, f32) -> String,
    mut format_float: impl FnMut(f32) -> String,
    empty_line: &str,
    separator: &str,
) {
    let file = match open_file(file_name) {
        Some(f) => f,
        None => return,
    };
    seek_end(file);
    let name_line = if !player_name_global.is_empty() {
        format_str("name", player_name_global)
    } else {
        format_str("name", "UNKNOWN")
    };
    write_line(file, &name_line);
    write_line(file, &format_str("title", ""));
    write_line(file, &format_int(days));
    write_line(file, &format_str("difficulty", &difficulty_name));
    write_line(file, &format_str("fullname", &full_name));
    write_line(file, &format_str("race", &race_name));
    write_line(file, &format_str("sex", &sex_name));
    write_line(file, &format_int(level));
    write_line(file, &format_int(attr_0x18));
    let mut text = String::new();
    for entry in &inventory {
        if let Some(e) = entry {
            text.push_str(&format!("{} {:08X} {}", e.name, e.form_id, e.count));
        }
    }
    text.push_str(separator);
    write_line(file, &text);
    for v in attr_block {
        write_line(file, &format_int(v));
    }
    for (base, cur) in special {
        write_line(file, &format_int(base));
        write_line(file, &format_int(cur));
    }
    for (base, cur) in skills {
        write_line(file, &format_int(base));
        write_line(file, &format_int(cur));
    }
    if changes_present {
        let mut t = changes_text.clone();
        t.push_str(separator);
        write_line(file, &t);
    } else {
        write_line(file, &format_str("nochanges", ""));
    }
    write_line(file, &format_pair(pos.0, pos.1));
    write_line(file, &format_int(if changes_present { changes_count } else { 0 }));
    write_line(file, &format_int(value_f577));
    write_line(file, &format_float(health_regen));
    let mut text = String::new();
    for c in &challenges {
        if c.active {
            if let Some((name, id)) = &c.progress {
                text.push_str(&format!("{} {:08X}", name, id));
            }
        }
    }
    text.push_str(separator);
    write_line(file, &text);
    for v in quest_stats {
        write_line(file, &format_int(v));
    }
    write_line(file, &cell_line);
    if difficulty == 1 {
        // 死因オブジェクトの書式結果はバッファに残り、次の行と一緒に出力される。
        let mut pending = String::new();
        match &death {
            Some(d) => {
                if d.cause != -1 {
                    write_line(file, &format_str("cause", &d.cause_name));
                } else {
                    write_line(file, empty_line);
                }
                pending = d.object_line.clone();
            }
            None => {
                write_line(file, &format_str("nodeath1", ""));
                write_line(file, &format_str("nodeath2", ""));
            }
        }
        match &killer {
            Some(k) => {
                let mut first = pending.clone();
                first.push_str(&k.name_line);
                write_line(file, &first);
                write_line(file, &k.detail_line);
                write_line(file, &format_float(k.health));
                write_line(file, &k.weapon_line);
            }
            None => {
                let mut line = pending.clone();
                line.push_str(&format_str("nokiller", ""));
                write_line(file, &line);
            }
        }
    }
    write_line(file, &format_str("end", ""));
    close_file(file);
}

/// 死因情報の見え方。
pub struct DeathView {
    pub cause: i32,
    pub cause_name: String,
    pub object_line: String,
}

/// 殺害者の見え方。
pub struct KillerView {
    pub name_line: String,
    pub detail_line: String,
    pub health: f32,
    pub weapon_line: String,
}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholder() {
        assert_eq!(1 + 1, 2);
    }
}
