//! チェーンマッパ生成の下書き。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// マッパのリンクモデル。
#[derive(Debug, Clone, Default)]
pub struct MapperLink {
    /// フォールバック（複製トークン）。
    pub fallback: Option<usize>,
    /// ターゲット列内のオフセット。
    pub offset: i32,
    /// 書き込み済み件数。
    pub count: i32,
}

/// マッパのターゲットモデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct MapperTarget {
    /// 拘束トークン。
    pub constraint: usize,
    /// 対象番号。
    pub target: i32,
}

/// 生成されるマッパのモデル。
#[derive(Debug, Default)]
pub struct Mapper {
    /// リンク列。
    pub links: Vec<MapperLink>,
    /// チェーン列（トークン）。
    pub chains: Vec<usize>,
    /// ターゲット列。
    pub targets: Vec<MapperTarget>,
}

/// エラー報告シームの記録。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorReport {
    /// メッセージ。
    pub message: &'static str,
    /// コード。
    pub code: u32,
    /// 行相当値。
    pub line: u32,
}

/// チェーン構築シームの結果。
#[derive(Debug, Clone, Copy)]
pub struct BuiltChain {
    /// 拘束トークン。
    pub constraint: usize,
    /// 拘束種別。
    pub constraint_type: i32,
}

/// 強化チェーンマッパを生成する（部分着地）。
///
/// リンク ID の件数ぶんの計数配列を 0 で用意し、ID→添字の対応表を
/// 作る。リンク列を 0 初期化で確保し、ペアごとにチェーン探索
/// シーム（戻り 1 は失敗）とチェーン構築シームを呼ぶ。失敗時は
/// エラー報告シームを呼んで解放シームへ渡し None を返す。各
/// チェーンの要素について対応表を引き、訪問記録を作り、種別が
/// 0x66 でなければエラーにする。フォールバック複製条件を満たせ
/// ば複製シームで埋める。最後にオフセットを累積し、訪問記録を
/// ターゲット列へ配置し、未リンクの ID を収集する。
/// 対応表・探索・構築・複製は名前つきシームとして残す。
#[allow(clippy::too_many_arguments)]
pub fn build_powered_chain_mapper<FindChain, BuildChain, Report, Release, CloneInstance>(
    include_chains: bool,
    copy_fallbacks: bool,
    link_ids: &[i32],
    pairs: &[(i32, i32)],
    unlinked: Option<&mut Vec<i32>>,
    find_chain: FindChain,
    build_chain: BuildChain,
    report: Report,
    release: Release,
    clone_instance: CloneInstance,
) -> Option<Mapper>
where
    FindChain: Fn(&[i32], i32, i32) -> (i32, Vec<i32>),
    BuildChain: Fn(&[i32], bool) -> Option<BuiltChain>,
    Report: FnMut(ErrorReport),
    Release: FnMut(),
    CloneInstance: Fn(i32) -> usize,
{
    let mut report = report;
    let mut release = release;
    let mut mapper = Mapper::default();
    let n = link_ids.len();
    let mut link_counts = vec![0i32; n];
    let mut map: std::collections::HashMap<i32, i32> = std::collections::HashMap::new();
    for (i, id) in link_ids.iter().enumerate() {
        map.insert(*id, i as i32);
    }
    mapper.links = vec![MapperLink::default(); n];
    let mut visits: Vec<(i32, usize, i32)> = Vec::new();
    for &(first, second) in pairs {
        let (code, chain_elems) = find_chain(link_ids, first, second);
        if code == 1 {
            report(ErrorReport {
                message: "Cannot find a chain of constraints linking one of the entity pairs.",
                code: 0xabba_aa88,
                line: 0x44,
            });
            release();
            return None;
        }
        let Some(chain) = build_chain(&chain_elems, include_chains) else {
            report(ErrorReport {
                message: "Failed to build a chain.",
                code: 0xabba_ddaa,
                line: 0x4e,
            });
            release();
            return None;
        };
        mapper.chains.push(chain.constraint);
        for (j, key) in chain_elems.iter().enumerate() {
            let Some(&idx) = map.get(key) else {
                report(ErrorReport {
                    message: "Internal error.",
                    code: 0xabba_99dd,
                    line: 0x5d,
                });
                release();
                return None;
            };
            let li = idx as usize;
            visits.push((idx, chain.constraint, j as i32));
            link_counts[li] += 1;
            if chain.constraint_type != 0x66 {
                report(ErrorReport {
                    message: "Internal error ; invalid chain type.",
                    code: 0xabba_9d6d,
                    line: 0x6c,
                });
                release();
                return None;
            }
            if copy_fallbacks && mapper.links[li].fallback.is_none() {
                mapper.links[li].fallback = Some(clone_instance(*key));
            }
        }
    }
    let mut total = 0i32;
    for (i, link) in mapper.links.iter_mut().enumerate() {
        link.offset = total;
        total += link_counts[i];
        link.count = 0;
    }
    mapper.targets = vec![MapperTarget::default(); total.max(0) as usize];
    for &(li, constraint, local) in &visits {
        let link = &mut mapper.links[li as usize];
        let idx = (link.count + link.offset) as usize;
        mapper.targets[idx] = MapperTarget {
            constraint,
            target: local,
        };
        link.count += 1;
    }
    if let Some(unlinked) = unlinked {
        for (i, link) in mapper.links.iter().enumerate() {
            if link.count == 0 {
                unlinked.push(link_ids[i]);
            }
        }
    }
    Some(mapper)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapper_build_success_and_failure() {
        let pairs = vec![(10, 20)];
        let ok = build_powered_chain_mapper(
            true,
            false,
            &[10, 20],
            &pairs,
            None,
            |_, _, _| (0, vec![10, 20]),
            |_, _| Some(BuiltChain {
                constraint: 555,
                constraint_type: 0x66,
            }),
            |_| {},
            || {},
            |_| 0,
        );
        let mapper = ok.expect("mapper");
        assert_eq!(mapper.chains, vec![555]);
        assert_eq!(mapper.targets.len(), 2);
        assert_eq!(mapper.links[0].count, 1);
        let mut reports = Vec::new();
        let ng = build_powered_chain_mapper(
            true,
            false,
            &[10, 20],
            &pairs,
            None,
            |_, _, _| (1, vec![]),
            |_, _| None,
            |r| reports.push(r),
            || {},
            |_| 0,
        );
        assert!(ng.is_none());
        assert_eq!(reports[0].code, 0xabba_aa88);
    }
}
