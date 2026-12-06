//! B008 ドラフト: 基幹系 (RTTI・文字列テーブル・材質レジストリ・
//! ジオメトリデータ・テクスチャ変換・鏡面プロパティ等) の関数群。

use crate::nw_b008_collision::Point3Value;

/// 2 成分ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point2Value {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
}

/// RGBA 色。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RgbaColorValue {
    /// 赤。
    pub r: f32,
    /// 緑。
    pub g: f32,
    /// 青。
    pub b: f32,
    /// 不透明度。
    pub a: f32,
}

/// RTTI ノード。原典トレース: コンストラクタは名前と基底 RTTI への
/// ポインタをそのまま保持する。
#[derive(Debug)]
pub struct RttiNode {
    /// 型名。
    pub name: String,
    /// 基底型の RTTI (所有権は持たない参照相当の識別子)。
    pub base_name: Option<String>,
}

impl RttiNode {
    /// 名前と基底名から RTTI ノードを作る。
    pub fn new(name: &str, base_name: Option<&str>) -> RttiNode {
        RttiNode { name: name.to_string(), base_name: base_name.map(str::to_string) }
    }
}

/// オブジェクト構築ヘルパ。原典トレース: 基底構築 (継ぎ目) を行い、
/// 先頭ワードへ vtable 相当の識別値を書き、オフセット 0x10 のワードを
/// 0 にし、グローバルカウンタを 1 増やし、オフセット 0x0c の 16 ビット
/// へ 0x41 を書いて、オブジェクト自身を返す。
pub fn construct_counted_object(
    object: &mut [u32],
    vtable_word: u32,
    counter: &mut u32,
    construct_base: impl FnOnce(&mut [u32]),
) {
    construct_base(object);
    object[0] = vtable_word;
    object[4] = 0;
    *counter += 1;
    // オフセット 0x0c の下位 16 ビットへ 0x41。
    object[3] = (object[3] & 0xffff_0000) | 0x41;
}

/// 3 成分ベクトルの文字列化。原典トレース: 接頭辞の長さ + 0x40 バイト
/// を確保し、`"%s = (%g,%g,%g)"` で整形した文字列を返す。
pub fn point3_to_prefixed_string(prefix: &str, point: Point3Value) -> String {
    let capacity = prefix.len() + 0x40;
    let mut text = format!("{} = ({},{},{})", prefix, format_g(point.x), format_g(point.y), format_g(point.z));
    text.truncate(capacity);
    text
}

/// C の %g 形式 (有効数字 6 桁) の近似整形。
fn format_g(value: f32) -> String {
    let text = format!("{value:.6e}");
    let (mantissa, exponent) = text.split_once('e').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    if (-4..6).contains(&exponent) {
        let plain = format!("{value:.6}");
        let trimmed = plain.trim_end_matches('0').trim_end_matches('.');
        trimmed.to_string()
    } else {
        let trimmed = mantissa.trim_end_matches('0').trim_end_matches('.');
        format!("{trimmed}e{exponent:+03}")
    }
}

/// 平方根ルックアップテーブルの構築。原典トレース: 0x400 バイトを
/// 確保し、指数 0..0x80 について仮数ビット (i | 0x3f80) << 16 の平方根
/// の仮数部 (下位 23 ビット) を前半へ、(i | 0x4000) << 16 の平方根の
/// 仮数部を後半 (オフセット 0x80) へ書く。
pub fn build_sqrt_lookup_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    for index in 0..0x80usize {
        let mut bits = (index as u32 | 0x3f80) << 16;
        let mut value = f32::from_bits(bits).sqrt();
        bits = value.to_bits();
        table[index] = bits & 0x7f_ffff;
        bits = (index as u32 | 0x4000) << 16;
        value = f32::from_bits(bits).sqrt();
        table[index + 0x80] = value.to_bits() & 0x7f_ffff;
    }
    table
}

/// グローバル文字列テーブルの追加。原典トレース: 空ポインタなら 0 を
/// 返す。長さを測り、排他区間の中で既存検索し、見つかれば参照数
/// (文字列の 8 バイト前) を増やして返す。無ければ TLS 値を 8 に退避
/// 切替し、長さ + 9 を 4 バイト境界へ切り上げて確保し、先頭ワードに
/// 参照数 1 と長さを書き、文字列を終端含めてコピーし、テーブルへ
/// 登録してから TLS 値を戻して返す。
pub struct StringTableSeams<'a> {
    /// 既存検索: 見つかれば文字列への識別子を返す。
    pub lookup: &'a mut dyn FnMut(&str) -> Option<usize>,
    /// 新規登録。
    pub insert: &'a mut dyn FnMut(&str) -> usize,
    /// 参照数の加算 (識別子に対して)。
    pub add_reference: &'a mut dyn FnMut(usize),
}

/// 文字列テーブルへ文字列を追加し、識別子を返す (空なら None)。
pub fn global_string_table_add(text: Option<&str>, seams: &mut StringTableSeams<'_>) -> Option<usize> {
    let text = text?;
    if let Some(existing) = (seams.lookup)(text) {
        (seams.add_reference)(existing);
        return Some(existing);
    }
    Some((seams.insert)(text))
}

/// 材質オブジェクトの構築。原典トレース: 名前を保持し、グローバル
/// レジストリへ (名前, 自身) を登録する。
pub fn material_construct(name: &str, register: impl FnOnce(&str)) -> String {
    register(name);
    name.to_string()
}

/// レジストリハンドラの実行。原典トレース: レジストリのエントリを
/// 先頭から走査して最初の非空エントリを現在位置とし、ハンドラ取得
/// (継ぎ目) が現在位置を進める間、ハンドラがあれば実行する。終了後、
/// 作業データが静的初期値と異なればその参照数を 1 減らす。
pub fn run_registry_handlers<Next>(
    entries: &[usize],
    static_data_id: usize,
    mut next_handler: Next,
    run_handler: impl Fn(usize),
    release_data: impl FnOnce(usize),
) where
    Next: FnMut(usize) -> Option<(usize, usize, usize)>,
{
    let mut current = 0usize;
    let mut found = false;
    for (index, entry) in entries.iter().enumerate() {
        if *entry != 0 {
            current = entries[index];
            found = true;
            break;
        }
        let _ = index;
    }
    if !found {
        return;
    }
    let mut data = static_data_id;
    loop {
        match next_handler(current) {
            Some((next_current, next_data, handler)) => {
                current = next_current;
                data = next_data;
                if handler != 0 {
                    run_handler(handler);
                }
                if current == 0 {
                    break;
                }
            }
            None => break,
        }
    }
    if data != static_data_id {
        release_data(data);
    }
}

/// ビューア文字列リスト (16 ビットフィールド版)。容量はオフセット 8、
/// 件数はオフセット 10、増加量はオフセット 14 の各 16 ビット値。
#[derive(Debug, Default)]
pub struct ViewerStringList16 {
    /// 容量。
    pub capacity: u16,
    /// 件数。
    pub count: u16,
    /// 増加量。
    pub grow_by: u16,
    /// 文字列本体。
    pub items: Vec<String>,
}

impl ViewerStringList16 {
    /// 末尾へ文字列を追加する。原典トレース: 件数が容量以上なら
    /// 件数 + 増加量へ容量を広げてから、件数位置へ書き込む。
    pub fn append(&mut self, text: String) {
        let count = self.count as usize;
        if count >= self.capacity as usize {
            let new_capacity = count + self.grow_by as usize;
            self.capacity = new_capacity as u16;
            self.items.resize(new_capacity, String::new());
        }
        if self.items.len() <= count {
            self.items.resize(count + 1, String::new());
        }
        self.items[count] = text;
        self.count += 1;
    }
}

/// ビューア文字列リスト (32 ビットフィールド版)。
#[derive(Debug, Default)]
pub struct ViewerStringList32 {
    /// 容量。
    pub capacity: u32,
    /// 件数。
    pub count: u32,
    /// 増加量。
    pub growth: u32,
    /// 文字列本体。
    pub items: Vec<String>,
}

impl ViewerStringList32 {
    /// 末尾へ文字列を追加する (16 ビット版と同じトレース)。
    pub fn append(&mut self, text: String) {
        let count = self.count as usize;
        if count >= self.capacity as usize {
            let new_capacity = count + self.growth as usize;
            self.capacity = new_capacity as u32;
            self.items.resize(new_capacity, String::new());
        }
        if self.items.len() <= count {
            self.items.resize(count + 1, String::new());
        }
        self.items[count] = text;
        self.count += 1;
    }
}

/// フェードノード系オブジェクトの生成。原典トレース: 52 バイトを
/// 確保し、基底構築 (継ぎ目) を行い、vtable を書き、ワード 11 と 12 を
/// 0 にして返す。確保に失敗したら 0 (None) を返す。
pub fn create_fade_node_object(allocate: impl FnOnce() -> Option<Vec<u32>>, construct_base: impl FnOnce(&mut [u32])) -> Option<Vec<u32>> {
    let mut memory = allocate()?;
    construct_base(&mut memory);
    memory[11] = 0;
    memory[12] = 0;
    Some(memory)
}

/// パック済み追加ジオメトリデータのビューア文字列。原典トレース:
/// 基底の文字列追加を先に行い、続いて固定文字列 1 件と、名前で整形
/// した文字列 1 件をリストへ追加する。
pub fn packed_geometry_append_viewer_strings(
    list: &mut ViewerStringList32,
    name: &str,
    append_base: impl FnOnce(&mut ViewerStringList32),
    intern: impl Fn(&str) -> String,
    format_named: impl FnOnce(&str) -> String,
) {
    append_base(list);
    let first = intern("packed-geometry");
    list.append(first);
    let second = format_named(name);
    list.append(second);
}

/// テクスチャ変換のバイナリ読み込み。原典トレース: 2 つの点を読み、
/// オフセット 0x08 の値を読み、もう 1 つの値を読んでオフセット 0x44
/// へ書き、3 つ目の点を読み、読み込み済みフラグを立てる。
#[derive(Debug, Default)]
pub struct TextureTransformState {
    /// オフセット 0x00 の点。
    pub point_00: Point2Value,
    /// オフセット 0x0c の点。
    pub point_0c: Point2Value,
    /// オフセット 0x08 の値。
    pub value_08: u32,
    /// オフセット 0x14 の点。
    pub point_14: Point2Value,
    /// オフセット 0x44 の値。
    pub value_44: u32,
    /// 読み込み済みかどうか。
    pub loaded: bool,
}

impl TextureTransformState {
    /// バイナリ形式で読み込む (点読み込みは継ぎ目)。
    pub fn load_binary(
        &mut self,
        load_point: impl Fn(&mut Point2Value),
        read_value: impl Fn(&mut u32),
    ) {
        load_point(&mut self.point_00);
        load_point(&mut self.point_0c);
        read_value(&mut self.value_08);
        let mut value = 0u32;
        read_value(&mut value);
        self.value_44 = value;
        load_point(&mut self.point_14);
        self.loaded = true;
    }

    /// ストリーム形式で読み込む (点読み込みは継ぎ目)。
    pub fn load_stream(
        &mut self,
        load_point: impl Fn(&mut Point2Value),
        read_value: impl Fn(&mut u32),
    ) {
        load_point(&mut self.point_00);
        load_point(&mut self.point_0c);
        read_value(&mut self.value_08);
        read_value(&mut self.value_44);
        load_point(&mut self.point_14);
    }
}

/// 三角形ベースジオメトリデータ。原典トレース: 基底へ頂点数・頂点・
/// 法線・色・テクスチャ座標・追加引数・データフラグを渡して構築し、
/// 三角形数 (オフセット 0x40 の 16 ビット) を保持する。
#[derive(Debug, Default)]
pub struct TriBasedGeometryDataState {
    /// 頂点数。
    pub vertex_count: u16,
    /// データフラグ。
    pub data_flags: u32,
    /// 三角形数 (オフセット 0x40)。
    pub triangle_count: u16,
}

impl TriBasedGeometryDataState {
    /// 構築する。
    pub fn new(vertex_count: u16, data_flags: u32, triangle_count: u16) -> TriBasedGeometryDataState {
        TriBasedGeometryDataState { vertex_count, data_flags, triangle_count }
    }

    /// バイナリ保存。原典トレース: 基底の保存を先に行い、ストリームの
    /// 書き込み関数へオフセット 0x40 から 2 バイトを 1 要素として渡し、
    /// 書き込みバイト数だけストリームフラグ位置を進める。
    pub fn save_binary(
        &self,
        save_base: impl FnOnce(),
        write: impl FnOnce(u16) -> usize,
        stream_position: &mut usize,
    ) {
        save_base();
        let written = write(self.triangle_count);
        *stream_position += written;
    }
}

/// 鏡面プロパティの複製。原典トレース: 新規オブジェクトを作り、基底の
/// 複製 (継ぎ目) を行い、オブジェクトフラグを写して返す。
pub fn specular_property_clone(
    source_flags: u32,
    copy_base: impl FnOnce(&mut u32),
) -> u32 {
    let mut flags = 0u32;
    copy_base(&mut flags);
    let _ = flags;
    source_flags
}

/// 鏡面プロパティのビューア文字列。原典トレース: 基底の文字列追加を
/// 先に行い、固定文字列を追加し、続いてフラグの下位 1 ビットを
/// 真偽値として整形した文字列を追加する。
pub fn specular_property_append_viewer_strings(
    list: &mut ViewerStringList16,
    spec_flag: u8,
    append_base: impl FnOnce(&mut ViewerStringList16),
    intern: impl Fn(&str) -> String,
    format_flag: impl FnOnce(&str, u32) -> String,
) {
    append_base(list);
    let first = intern("specular-property");
    list.append(first);
    let flag_value = (spec_flag & 1) as u32;
    let second = format_flag("m_bSpec", flag_value);
    list.append(second);
}

/// ジオメトリの削除デストラクタ。原典トレース: vtable を書き、基底の
/// 破棄 (継ぎ目) を行い、フラグの下位 1 ビットが立っていればメモリを
/// 解放し、自身を返す。
pub fn geometry_deleting_destructor<Destroy, Free>(
    object_id: usize,
    flags: u32,
    destroy_base: Destroy,
    free: Free,
) -> usize
where
    Destroy: FnOnce(usize),
    Free: FnOnce(usize),
{
    destroy_base(object_id);
    if flags & 1 != 0 {
        free(object_id);
    }
    object_id
}

/// 粒子下向きパス受信。原典トレース: 更新データの延期フラグが立って
/// いれば要求フラグを立てて戻り、そうでなければディスパッチ (継ぎ目)
/// を行ってから基底処理 (継ぎ目) へ更新データと値を渡す。
pub fn particle_downward_pass_receive(
    defer_update: u32,
    update_requested: &mut u32,
    dispatch: impl FnOnce(),
    base_process: impl FnOnce(),
) {
    if defer_update != 0 {
        *update_requested = 1;
        return;
    }
    dispatch();
    base_process();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqrt_table_first_entries() {
        // 独立リテラル: sqrt(1.0) の仮数部は 0、sqrt(2.0) の仮数部は
        // 0x3504f3 (約 1.4142135 の仮数) である。
        let table = build_sqrt_lookup_table();
        assert_eq!(table[0], 0);
        assert_eq!(table[0x80], 0x35_04f3);
    }

    #[test]
    fn point3_string_format() {
        // 独立リテラル: %g 形式で (1, 2.5, -3) を整形する。
        let text = point3_to_prefixed_string("pos", Point3Value { x: 1.0, y: 2.5, z: -3.0 });
        assert_eq!(text, "pos = (1,2.5,-3)");
    }

    #[test]
    fn counted_object_writes() {
        // 独立リテラル: ワード 4 が 0、ワード 3 の下位 16 ビットが 0x41、
        // カウンタが 1 増える。
        let mut object = [0u32; 8];
        object[3] = 0xdead_0000;
        let mut counter = 41u32;
        construct_counted_object(&mut object, 7, &mut counter, |_| {});
        assert_eq!(object[0], 7);
        assert_eq!(object[4], 0);
        assert_eq!(object[3], 0xdead_0041);
        assert_eq!(counter, 42);
    }

    #[test]
    fn viewer_list_grows() {
        // 独立リテラル: 容量 0・増加量 2 で 1 件追加すると容量 2 になる。
        let mut list = ViewerStringList16 { capacity: 0, count: 0, grow_by: 2, items: Vec::new() };
        list.append("a".to_string());
        assert_eq!(list.capacity, 2);
        assert_eq!(list.count, 1);
        assert_eq!(list.items[0], "a");
    }

    #[test]
    fn texture_transform_load_order() {
        // 独立リテラル: 読み込み後に loaded が立ち、value_44 が入る。
        let mut state = TextureTransformState::default();
        state.load_binary(|_| {}, |value| *value = 9);
        assert!(state.loaded);
        assert_eq!(state.value_44, 9);
    }
}
