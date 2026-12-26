//! 出荷メニュー XML (`menus\*.xml`) のパーサ。
//!
//! 参照元 (出荷データ実測, 2026-12-16 センサス):
//! - `Fallout - Misc.bsa` 内 `menus\` 配下 99 ファイル。タイル要素は
//!   menu / rect / image / text / hotrect / template / nif の 7 種。
//! - `<include src="prefabs\..."/>` はフラグメント (トレイト列 + 子タイル列)
//!   を差し込み位置へ展開し、後に書かれた同名トレイトが前の定義を上書きする
//!   (`menus/prefabs/text_box.xml` の USER TRAITS 規約)。
//! - トレイト値は定数 (数値 / 文字列 / `&実体;`) または演算子列
//!   (copy/add/sub/mul/div/min/max/and/or/not/eq/gt/lt/onlyif/onlyifnot)。
//!   演算子は入れ子になりうる (`text_box.xml` の `<filename>` 参照)。
//! - `&名前;` エンティティは数値化せず記号のまま保持する。対応表は
//!   exe 側にしか存在しないため (シーム S-GUI-7)。

/// タイル要素の種別。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TileKind {
    Menu,
    Rect,
    Image,
    Text,
    HotRect,
    Template,
    Nif,
}

impl TileKind {
    fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            "menu" => Some(Self::Menu),
            "rect" => Some(Self::Rect),
            "image" => Some(Self::Image),
            "text" => Some(Self::Text),
            "hotrect" => Some(Self::HotRect),
            "template" => Some(Self::Template),
            "nif" => Some(Self::Nif),
            _ => None,
        }
    }
}

/// トレイトの定数値。エンティティは記号のまま保持する。
#[derive(Clone, PartialEq, Debug)]
pub enum TraitValue {
    Number(f32),
    Text(String),
    /// `&hudmain;` の `hudmain` 部分 (記号保持)。
    Entity(String),
}

/// 式の 1 演算子。`src`/`trait` 属性による他タイル参照、リテラル本体、
/// 入れ子式本体のいずれかを持つ。
#[derive(Clone, PartialEq, Debug)]
pub struct Op {
    pub name: String,
    pub src: Option<String>,
    pub trait_name: Option<String>,
    pub body: Option<OpBody>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum OpBody {
    Literal(TraitValue),
    Expr(Vec<Op>),
}

/// トレイト 1 件の定義 (定数または式)。
#[derive(Clone, PartialEq, Debug)]
pub enum TraitExpr {
    Const(TraitValue),
    Ops(Vec<Op>),
}

/// include 展開済みのタイルツリー (パース結果)。
#[derive(Clone, Debug)]
pub struct RawTile {
    pub kind: TileKind,
    pub name: String,
    /// 文書順のトレイト定義。同名は後の定義が勝つ (評価側で解決)。
    pub traits: Vec<(String, TraitExpr)>,
    pub children: Vec<RawTile>,
    /// `<ref src=.. trait=.. />` 束縛: (入力要素名, 対象タイル名, トレイト名)。
    pub bindings: Vec<(String, String, String)>,
}

/// テキストをトレイト定数へ変換する。
/// `&名前;` は Entity、数値として読めれば Number、それ以外は Text。
pub fn parse_trait_value(raw: &str) -> TraitValue {
    let t = raw.trim();
    if t.len() >= 3 && t.starts_with('&') && t.ends_with(';') && !t.contains(char::is_whitespace) {
        return TraitValue::Entity(t[1..t.len() - 1].to_string());
    }
    if let Ok(v) = t.parse::<f32>() {
        return TraitValue::Number(v);
    }
    TraitValue::Text(t.to_string())
}

// ---------------------------------------------------------------------------
// 素朴な XML フラグメント読み取り (コーパスの文法に必要な範囲のみ)

#[derive(Clone, Debug)]
struct XmlNode {
    tag: String,
    attrs: Vec<(String, String)>,
    children: Vec<XmlNode>,
    text: String,
}

impl XmlNode {
    fn attr(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// XML 文字列をフラグメント (最上位要素の列) として読む。
/// コメントと処理命令は読み飛ばす。出荷 XML は整形式でない
/// フラグメント (prefabs) を含むため、文書ではなく断片として扱う。
fn parse_fragment(xml: &str) -> Vec<XmlNode> {
    let bytes = xml.as_bytes();
    let mut pos = 0usize;
    let mut roots: Vec<XmlNode> = Vec::new();
    let mut stack: Vec<XmlNode> = Vec::new();

    let push_text = |stack: &mut Vec<XmlNode>, roots: &mut Vec<XmlNode>, s: &str| {
        if let Some(top) = stack.last_mut() {
            top.text.push_str(s);
        } else if !s.trim().is_empty() {
            let _ = roots;
        }
    };

    while pos < bytes.len() {
        if bytes[pos] == b'<' {
            if xml[pos..].starts_with("<!--") {
                match xml[pos..].find("-->") {
                    Some(end) => pos += end + 3,
                    None => break,
                }
            } else if xml[pos..].starts_with("<?") || xml[pos..].starts_with("<!") {
                match xml[pos..].find('>') {
                    Some(end) => pos += end + 1,
                    None => break,
                }
            } else if xml[pos..].starts_with("</") {
                match xml[pos..].find('>') {
                    Some(end) => {
                        pos += end + 1;
                        if let Some(node) = stack.pop() {
                            if let Some(top) = stack.last_mut() {
                                top.children.push(node);
                            } else {
                                roots.push(node);
                            }
                        }
                    }
                    None => break,
                }
            } else {
                // 開始タグまたは自己終了タグ
                let gt = match xml[pos..].find('>') {
                    Some(g) => pos + g,
                    None => break,
                };
                let inner = &xml[pos + 1..gt];
                let self_close = inner.trim_end().ends_with('/');
                let inner = inner.trim_end().trim_end_matches('/');
                let mut parts = inner.splitn(2, char::is_whitespace);
                let tag = parts.next().unwrap_or("").trim().to_string();
                let attr_src = parts.next().unwrap_or("");
                let node = XmlNode {
                    tag,
                    attrs: parse_attrs(attr_src),
                    children: Vec::new(),
                    text: String::new(),
                };
                pos = gt + 1;
                if self_close {
                    if let Some(top) = stack.last_mut() {
                        top.children.push(node);
                    } else {
                        roots.push(node);
                    }
                } else {
                    stack.push(node);
                }
            }
        } else {
            let next = xml[pos..].find('<').map(|i| pos + i).unwrap_or(bytes.len());
            let text = &xml[pos..next];
            push_text(&mut stack, &mut roots, text);
            pos = next;
        }
    }
    while let Some(node) = stack.pop() {
        if let Some(top) = stack.last_mut() {
            top.children.push(node);
        } else {
            roots.push(node);
        }
    }
    roots
}

fn parse_attrs(src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let b = src.as_bytes();
    let mut i = 0usize;
    while i < b.len() {
        while i < b.len() && (b[i] as char).is_whitespace() {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        let name_start = i;
        while i < b.len() && b[i] != b'=' && !(b[i] as char).is_whitespace() {
            i += 1;
        }
        let name = &src[name_start..i];
        while i < b.len() && (b[i] as char).is_whitespace() {
            i += 1;
        }
        if i < b.len() && b[i] == b'=' {
            i += 1;
            while i < b.len() && (b[i] as char).is_whitespace() {
                i += 1;
            }
            if i < b.len() && (b[i] == b'"' || b[i] == b'\'') {
                let q = b[i];
                i += 1;
                let vstart = i;
                while i < b.len() && b[i] != q {
                    i += 1;
                }
                out.push((name.to_string(), src[vstart..i].to_string()));
                i += 1;
            } else {
                let vstart = i;
                while i < b.len() && !(b[i] as char).is_whitespace() {
                    i += 1;
                }
                out.push((name.to_string(), src[vstart..i].to_string()));
            }
        } else if !name.is_empty() {
            out.push((name.to_string(), String::new()));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// フラグメント → タイルツリー (include 展開)

/// フラグメントの 1 項目。
enum Item {
    Trait(String, TraitExpr),
    Tile(RawTile),
    Include(String),
}

/// XML ノード列を項目列へ変換する。
/// `resolver`: include の src (例 `prefabs\top_bracket.xml`) から
/// フラグメント XML 文字列を引く関数。
fn nodes_to_items(
    nodes: &[XmlNode],
    resolver: &dyn Fn(&str) -> Option<String>,
    depth: usize,
) -> Vec<Item> {
    let mut items = Vec::new();
    if depth > 16 {
        return items;
    }
    for node in nodes {
        if node.tag == "include" {
            if let Some(src) = node.attr("src") {
                items.push(Item::Include(src.to_string()));
            }
            continue;
        }
        if node.tag == "ref" {
            // 束縛はタイル構築側で親要素名と共に回収する (ここでは落とす)。
            continue;
        }
        if let Some(kind) = TileKind::from_tag(&node.tag) {
            items.push(Item::Tile(build_tile(node, kind, resolver, depth)));
            continue;
        }
        // 入力要素 (<xbuttona> 等) は子に <ref> を持つ。それ以外はトレイト。
        if node.children.iter().any(|c| c.tag == "ref") {
            continue;
        }
        items.push(Item::Trait(node.tag.clone(), node_to_expr(node)));
    }
    items
}

/// トレイト要素を式へ変換する。子要素があれば演算子列、無ければ定数。
fn node_to_expr(node: &XmlNode) -> TraitExpr {
    if node.children.is_empty() {
        return TraitExpr::Const(parse_trait_value(&node.text));
    }
    TraitExpr::Ops(nodes_to_ops(&node.children))
}

fn nodes_to_ops(nodes: &[XmlNode]) -> Vec<Op> {
    nodes
        .iter()
        .map(|n| {
            let body = if !n.children.is_empty() {
                Some(OpBody::Expr(nodes_to_ops(&n.children)))
            } else if !n.text.trim().is_empty() {
                Some(OpBody::Literal(parse_trait_value(&n.text)))
            } else {
                None
            };
            Op {
                name: n.tag.clone(),
                src: n.attr("src").map(str::to_string),
                trait_name: n.attr("trait").map(str::to_string),
                body,
            }
        })
        .collect()
}

/// タイル要素 1 つを RawTile へ構築する (include を文書順に展開)。
fn build_tile(
    node: &XmlNode,
    kind: TileKind,
    resolver: &dyn Fn(&str) -> Option<String>,
    depth: usize,
) -> RawTile {
    let mut tile = RawTile {
        kind,
        name: node.attr("name").unwrap_or("").to_string(),
        traits: Vec::new(),
        children: Vec::new(),
        bindings: Vec::new(),
    };
    // <ref> 束縛の回収: 入力要素 (<xbuttona><ref .../></xbuttona>) から。
    for child in &node.children {
        for sub in &child.children {
            if sub.tag == "ref" {
                if let (Some(src), Some(tr)) = (sub.attr("src"), sub.attr("trait")) {
                    tile.bindings
                        .push((child.tag.clone(), src.to_string(), tr.to_string()));
                }
            }
        }
    }
    apply_items(&mut tile, nodes_to_items(&node.children, resolver, depth), resolver, depth);
    tile
}

/// 項目列をタイルへ適用する。include は再帰展開し、出現順を保つ
/// (同名トレイトの後勝ち解決は評価側)。
fn apply_items(
    tile: &mut RawTile,
    items: Vec<Item>,
    resolver: &dyn Fn(&str) -> Option<String>,
    depth: usize,
) {
    for item in items {
        match item {
            Item::Trait(name, expr) => tile.traits.push((name, expr)),
            Item::Tile(child) => tile.children.push(child),
            Item::Include(src) => {
                if let Some(frag_xml) = resolver(&src) {
                    let frag_nodes = parse_fragment(&frag_xml);
                    let frag_items = nodes_to_items(&frag_nodes, resolver, depth + 1);
                    apply_items(tile, frag_items, resolver, depth + 1);
                }
            }
        }
    }
}

/// メニュー文書を RawTile (ルート) へ変換する。
/// ルート要素が `<menu>` でない文書 (globals.xml 等) もそのまま扱う。
pub fn parse_menu_document(
    xml: &str,
    resolver: &dyn Fn(&str) -> Option<String>,
) -> Option<RawTile> {
    let nodes = parse_fragment(xml);
    for node in &nodes {
        if let Some(kind) = TileKind::from_tag(&node.tag) {
            return Some(build_tile(node, kind, resolver, 0));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_resolver(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn value_parsing() {
        assert_eq!(parse_trait_value(" 720 "), TraitValue::Number(720.0));
        assert_eq!(
            parse_trait_value(" &hudmain; "),
            TraitValue::Entity("hudmain".to_string())
        );
        assert_eq!(
            parse_trait_value(" &-sEnterName; "),
            TraitValue::Entity("-sEnterName".to_string())
        );
        assert_eq!(
            parse_trait_value(" solid.dds "),
            TraitValue::Text("solid.dds".to_string())
        );
    }

    #[test]
    fn include_override_order_is_document_order() {
        // include で入った既定値の後に書かれた定義が列の後ろに来ること
        // (後勝ちは評価側。ここでは順序の保存を確認する)。
        let frag = "<_x> 1 </_x><string> Frag </string>";
        let resolver = |src: &str| -> Option<String> {
            if src.contains("frag") {
                Some(frag.to_string())
            } else {
                None
            }
        };
        let xml = r#"<menu name="M"><rect name="R"><include src="prefabs\frag.xml"/><_x> 2 </_x></rect></menu>"#;
        let root = parse_menu_document(xml, &resolver).expect("root");
        let rect = &root.children[0];
        let xs: Vec<&TraitExpr> = rect
            .traits
            .iter()
            .filter(|(n, _)| n == "_x")
            .map(|(_, e)| e)
            .collect();
        assert_eq!(xs.len(), 2);
        assert_eq!(*xs[0], TraitExpr::Const(TraitValue::Number(1.0)));
        assert_eq!(*xs[1], TraitExpr::Const(TraitValue::Number(2.0)));
    }

    #[test]
    fn nested_ops_parse() {
        // text_box.xml の _line_alpha と同じ入れ子形。
        let xml = r#"<menu name="M"><rect name="R"><_line_alpha>
            <copy> 128 </copy>
            <add><copy> 127 </copy><onlyif><copy src="me()" trait="target"/></onlyif></add>
        </_line_alpha></rect></menu>"#;
        let root = parse_menu_document(xml, &no_resolver).expect("root");
        let rect = &root.children[0];
        let (_, expr) = rect.traits.iter().find(|(n, _)| n == "_line_alpha").unwrap();
        match expr {
            TraitExpr::Ops(ops) => {
                assert_eq!(ops.len(), 2);
                assert_eq!(ops[0].name, "copy");
                assert_eq!(ops[1].name, "add");
                match &ops[1].body {
                    Some(OpBody::Expr(inner)) => {
                        assert_eq!(inner.len(), 2);
                        assert_eq!(inner[1].name, "onlyif");
                    }
                    other => panic!("unexpected add body: {other:?}"),
                }
            }
            other => panic!("unexpected expr: {other:?}"),
        }
    }

    #[test]
    fn mult_operator_and_semicolonless_string_ref() {
        use super::super::eval::{resolve_string_refs, EvalEnv, ScreenEnv};
        use super::super::fontset::FontSet;
        use super::super::TileMenu;
        use std::collections::HashMap;

        let mut strings = HashMap::new();
        strings.insert("sStats".to_string(), "STATS".to_string());
        assert_eq!(resolve_string_refs("&-sStats", &strings), "STATS");
        assert_eq!(resolve_string_refs("&-sStats;!", &strings), "STATS!");
        assert_eq!(resolve_string_refs("&-sUnknown", &strings), "&-sUnknown");

        let xml = r#"<menu name="M"><rect name="R">
            <_v><copy> 10 </copy><mult> 3 </mult></_v>
            <string> &-sStats </string>
        </rect></menu>"#;
        let globals = r#"<menu name="Globals"></menu>"#;
        let mut menu = TileMenu::load(xml, globals, &no_resolver).expect("menu");
        let fonts = FontSet {
            fonts: HashMap::new(),
            texture_paths: HashMap::new(),
            default_id: 1,
        };
        let palette = HashMap::new();
        let io = HashMap::new();
        let env = EvalEnv {
            screen: ScreenEnv {
                width: 1024.0,
                height: 768.0,
                cropx: 0.0,
                cropy: 0.0,
                resolutionconverter: 1.0,
            },
            fonts: &fonts,
            strings: &strings,
            palette: &palette,
            io: &io,
        };
        assert_eq!(menu.tile_trait_num(&env, "R", "_v"), Some(30.0));
        assert_eq!(
            menu.tile_trait_string(&env, "R", "string").as_deref(),
            Some("STATS")
        );
    }
}
