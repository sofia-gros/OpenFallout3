//! 実セーブ検証ハーネス (V4a): 指定ディレクトリ内の全 `.fos` に対して
//! (1) 全体パース、(2) 書き戻しのバイト完全一致、(3) フィールド標本
//! (ヘッダ / プラグイン列 / クエストステージ) を実行し、ファイルごとに
//! 結果を表示する。実セーブは Phase 6 の合成セーブ検証より上位の
//! ground truth であり、本ハーネスの PASS が V4(a) の証拠になる。
//!
//! 使い方: `cargo run -p fo3_save --example verify_real_saves -- <dir>`

use fo3_save::buffer::ByteReader;
use fo3_save::header::SaveHeader;
use fo3_save::payload::QuestBlock;
use fo3_save::{SaveFile, QUEST_TYPE_INDEX};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn lossy(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// 元バイト列から領域境界 (開始, 終了, 名前) を求める。書き戻し差分の
/// 診断用。ディレクトリの実測フィールドを使うため、reader の解釈と
/// 独立に領域を特定できる。
fn regions(bytes: &[u8]) -> Vec<(usize, usize, &'static str)> {
    let mut out = Vec::new();
    let mut r = ByteReader::new(bytes);
    if SaveHeader::read(&mut r).is_err() {
        return out;
    }
    let header_end = r.pos();
    out.push((0, header_end, "header+screenshot"));
    // ボディバージョン 1 バイト + プラグインセクション
    let plugins_start = r.pos();
    if r.read_u8().is_err() || r.read_section_raw().is_err() {
        return out;
    }
    let dir_start = r.pos();
    out.push((plugins_start, dir_start, "body-version+plugins"));
    let Ok(raw_dir) = r.read_bytes(110) else {
        return out;
    };
    let dir_end = r.pos();
    out.push((dir_start, dir_end, "directory"));
    let field = |i: usize| -> usize {
        u32::from_le_bytes([
            raw_dir[i * 4],
            raw_dir[i * 4 + 1],
            raw_dir[i * 4 + 2],
            raw_dir[i * 4 + 3],
        ]) as usize
    };
    let (arrays_start, arrays_end) = (field(0), field(1));
    let (table1_start, table1_end) = (field(2), field(3));
    let records_end = field(4);
    out.push((table1_start, table1_end, "global-data-table-1"));
    out.push((table1_end, records_end, "change-records"));
    out.push((records_end, arrays_start, "global-data-1000"));
    out.push((arrays_start, arrays_end, "formID-arrays"));
    out.push((arrays_end, bytes.len(), "trailing-string-table"));
    out
}

fn region_name(regions: &[(usize, usize, &'static str)], offset: usize) -> &'static str {
    for &(start, end, name) in regions {
        if offset >= start && offset < end {
            return name;
        }
    }
    "unknown"
}

fn verify(path: &Path) {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    println!("=== {name}");
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            println!("READ-ERROR {e}");
            return;
        }
    };
    println!("size {}", bytes.len());
    let file = match SaveFile::read(&bytes, &|v: u32| Some(v)) {
        Ok(f) => f,
        Err(e) => {
            println!("PARSE FAIL: {e}");
            return;
        }
    };
    println!("PARSE OK");
    let h = &file.header;
    println!(
        "header name={:?} level={} karma={:?} location={:?} playtime={:?} shot={}x{} save_counter={}",
        lossy(&h.player_name),
        h.player_level,
        lossy(&h.karma_title),
        lossy(&h.location_name),
        lossy(&h.play_time),
        h.shot_width,
        h.shot_height,
        h.save_counter
    );
    println!("plugins {}: {}", file.plugins.len(), file.plugins.join(", "));
    let gd_types: Vec<String> = file.global_data.iter().map(|e| e.type_id.to_string()).collect();
    let gd1000_types: Vec<String> = file
        .global_data_1000
        .iter()
        .map(|e| e.type_id.to_string())
        .collect();
    println!(
        "global-data table1 {} entries (types {}), type-1000 {} entries (types {})",
        file.global_data.len(),
        gd_types.join(","),
        file.global_data_1000.len(),
        gd1000_types.join(",")
    );
    println!(
        "change-records {}, formID arrays {}/{}, string-table {} entries, dir-reserved nonzero {}",
        file.change_records.len(),
        file.form_id_array_1.len(),
        file.form_id_array_2.len(),
        file.string_table.len(),
        file.directory_reserved.iter().filter(|&&b| b != 0).count()
    );
    // フォームタイプ index の分布
    let mut hist: BTreeMap<u8, usize> = BTreeMap::new();
    for rec in &file.change_records {
        *hist.entry(rec.form_type_index).or_default() += 1;
    }
    let hist_str: Vec<String> = hist.iter().map(|(k, v)| format!("{k}:{v}")).collect();
    println!("type-index histogram: {}", hist_str.join(" "));
    // クエスト標本: QUST payload を spacer 文法の QuestBlock として読む
    let mut q_total = 0usize;
    let mut q_with_stages = 0usize;
    let mut q_stage_entries = 0usize;
    let mut q_script_vars = 0usize;
    let mut q_decode_fail = 0usize;
    let mut q_first_fail = String::new();
    for rec in &file.change_records {
        if rec.form_type_index != QUEST_TYPE_INDEX {
            continue;
        }
        q_total += 1;
        match QuestBlock::decode(&rec.data, rec.change_flags) {
            Ok(qb) => {
                if let Some(stages) = &qb.stages {
                    q_with_stages += 1;
                    q_stage_entries += stages.len();
                }
                if let Some(script) = &qb.script {
                    q_script_vars += script.vars.len();
                }
            }
            Err(e) => {
                q_decode_fail += 1;
                if q_first_fail.is_empty() {
                    q_first_fail = format!("ref {:08X}: {e}", rec.ref_id);
                }
            }
        }
    }
    println!(
        "quests total={q_total} with-stage-section={q_with_stages} stage-entries={q_stage_entries} script-vars={q_script_vars} decode-fail={q_decode_fail}"
    );
    if !q_first_fail.is_empty() {
        println!("quest first decode failure: {q_first_fail}");
    }
    // 書き戻し往復
    let out = file.write();
    if out == bytes {
        println!("ROUNDTRIP PASS (byte-identical, {} bytes)", out.len());
    } else {
        let regs = regions(&bytes);
        let first = (0..bytes.len().min(out.len())).find(|&i| bytes[i] != out[i]);
        let diff_count = (0..bytes.len().min(out.len()))
            .filter(|&i| bytes[i] != out[i])
            .count()
            + bytes.len().abs_diff(out.len());
        match first {
            Some(off) => println!(
                "ROUNDTRIP DIFF: first at offset {off} (region {}), orig 0x{:02X} vs written 0x{:02X}, total differing bytes {diff_count}, len {} vs {}",
                region_name(&regs, off),
                bytes[off],
                out[off],
                bytes.len(),
                out.len()
            ),
            None => println!(
                "ROUNDTRIP DIFF: common prefix identical, length differs {} vs {} (first extra offset {}, region {})",
                bytes.len(),
                out.len(),
                bytes.len().min(out.len()),
                region_name(&regs, bytes.len().min(out.len()))
            ),
        }
    }
}

fn main() {
    let dir = std::env::args()
        .nth(1)
        .expect("usage: verify_real_saves <staging-dir>");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .expect("cannot read staging dir")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension()
                .map(|x| x.eq_ignore_ascii_case("fos"))
                .unwrap_or(false)
        })
        .collect();
    paths.sort();
    println!("FILES {}", paths.len());
    for path in &paths {
        verify(path);
    }
}
