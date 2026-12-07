//! キャップ構築のリンク符号化と終了時リンク整合確認（バンドル B082）。

use crate::b082_mesh_build::{BuildFaceInput, BuiltFace};

/// リンク値の符号化（面添字 + 1 を 16 倍し辺添字を加える。16 未満は無効）。
pub fn build_link_encode(face: usize, side: usize) -> usize {
    (face + 1) * 16 + side
}

/// 生成記録のリンク値の符号化（入力面の後ろに生成記録が続く単一のリンク空間）。
pub fn build_created_link_encode(face_count: usize, record: usize, side: usize) -> usize {
    (face_count + record + 1) * 16 + side
}

/// 辺記録の対応先（入力面か、この呼び出しで生成した記録か）。
#[derive(Clone, Copy)]
pub(crate) enum EdgeTarget {
    InputFace(usize, usize),
    CreatedFace(usize, usize),
}

/// 終了時のリンク整合確認。入力面と生成記録を単一リンク空間で辿り、リンク先の
/// 頂点と自面の頂点が一致する箇所があれば不整合として真を返す。
pub fn link_integrity_failed(faces: &[BuildFaceInput], created: &[BuiltFace]) -> bool {
    let face_count = faces.len();
    let total = face_count + created.len();
    let vertex_of = |i: usize, v: usize| -> i64 {
        if i < face_count {
            faces[i].values[v] as i64
        } else {
            created[i - face_count].vertices[v] as i64
        }
    };
    let link_of = |i: usize, mn: usize| -> i64 {
        if i < face_count {
            faces[i].values[3 + mn] as i64
        } else {
            created[i - face_count].links[mn] as i64
        }
    };
    for src in 0..total {
        for mn in 0..3 {
            let link = link_of(src, mn);
            if link >= 16 {
                let ef = (link / 16 - 1) as usize;
                let ei = (link % 16) as usize;
                if ef < total && ei < 3 {
                    let s = (0x12 >> (ei * 2)) & 3;
                    let rec = (0x12 >> (mn << 1)) & 3;
                    if vertex_of(src, rec) == vertex_of(ef, s) {
                        return true;
                    }
                }
            }
        }
    }
    false
}
