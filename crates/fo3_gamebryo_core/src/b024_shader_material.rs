//! # シェーダマテリアル
//!
//! シェーダマテリアルの構築・照合と、マテリアルキャッシュ検索を実装する。
//! ファクトリや文字列表は名前つきシームとして明示する。
//! 深度ステンシルバッファやシェーダエントリは `b024_shader_entry` 側。

/// シェーダへの参照（参照カウントつき）。
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderRef {
    /// ファイル名文字列の識別子。
    pub filename_id: u32,
    /// 参照カウント。
    pub ref_count: i32,
}

impl ShaderRef {
    /// 参照を増やす。
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }

    /// 参照を減らし、減らした後の値を返す。
    pub fn dec_ref(&mut self) -> i32 {
        self.ref_count -= 1;
        self.ref_count
    }
}

/// シェーダ生成ファクトリのシーム。
pub trait ShaderFactory {
    /// 名前からシェーダを生成する（生成できなければ `None`）。
    fn create(&mut self, name: Option<&str>) -> Option<ShaderRef>;
}

/// シェーダマテリアル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShaderMaterial {
    /// 名前文字列の識別子（文字列表のハンドル）。
    pub name_id: u32,
    /// ジオメトリシェーダへのハンドル（0 は無し）。
    pub geometry_shader: usize,
    /// フラグ。
    pub flag: bool,
}

impl ShaderMaterial {
    /// シェーダマテリアルを構築する。
    ///
    /// 順序: 基底構築（シーム）→ 名前が無ければ空文字列の識別子、
    /// あれば文字列表へ追加した識別子を入れる → ジオメトリシェーダは
    /// 無し、フラグは偽 → シェーダ生成が有効ならファクトリ（シーム）で
    /// 生成し、参照を増やしてから減らし、0 になったら破棄する（シーム）。
    #[allow(clippy::too_many_arguments)]
    pub fn construct(
        base_construct: &dyn Fn(&mut ShaderMaterial),
        name: Option<&str>,
        add_string: &dyn Fn(&str) -> u32,
        empty_string_id: u32,
        create_shader: bool,
        factory: &mut dyn ShaderFactory,
        destroy_shader: &mut dyn FnMut(ShaderRef),
    ) -> ShaderMaterial {
        let mut material = ShaderMaterial::default();
        base_construct(&mut material);
        material.name_id = match name {
            None => empty_string_id,
            Some(text) => add_string(text),
        };
        material.geometry_shader = 0;
        material.flag = false;
        if create_shader {
            if let Some(mut shader) = factory.create(name) {
                shader.inc_ref();
                if shader.dec_ref() == 0 {
                    destroy_shader(shader);
                }
            }
        }
        material
    }

    /// シェーダのファイル名が自身の名前と一致するかどうか。
    ///
    /// シェーダがあり、そのファイル名文字列の識別子が自身の
    /// 名前識別子と一致する場合に真。
    pub fn matches_shader_filename(&self, shader: Option<&ShaderRef>) -> bool {
        match shader {
            Some(shader) => shader.filename_id == self.name_id,
            None => false,
        }
    }
}

/// マテリアルエントリのシーム。
pub trait MaterialEntry {
    /// キャッシュ照合キー。
    fn cache_key(&self) -> i32;
    /// 有効フラグ A。
    fn flag_a(&self) -> bool;
    /// 有効フラグ B。
    fn flag_b(&self) -> bool;
}

/// マテリアル管理者のシーム。
pub trait MaterialManager {
    /// キャッシュ済みエントリが有効かどうかを確認する。
    fn validate_cached(&mut self, entry: &dyn MaterialEntry) -> bool;
    /// ハンドルとキーでエントリを引く。
    fn lookup(&mut self, handle: usize, key: i32, flag: u32) -> Option<Box<dyn MaterialEntry>>;
}

/// マテリアルキャッシュ保持。
pub struct MaterialCache {
    /// 管理者ハンドル。
    pub manager_handle: usize,
    /// キャッシュ済みエントリ。
    pub cached: Option<Box<dyn MaterialEntry>>,
}

/// マテリアル検索の結果。
pub enum MaterialFind {
    /// キャッシュ済みエントリが答え。
    Cached,
    /// 管理者から引いたエントリが答え。
    Found(Box<dyn MaterialEntry>),
    /// 見つからなかった。
    NotFound,
}

impl MaterialCache {
    /// キーでマテリアルを引く。
    ///
    /// 順序: キャッシュがありキーが一致すればキャッシュが答え。キーが -1 で
    /// 管理者があり、キャッシュの有効確認（シーム）が通ればキャッシュが答え。
    /// そうでなければ管理者へ引き（シーム）、結果があり有効フラグの
    /// どちらかが立っていればそれが答え、それ以外は見つからない。
    pub fn find_material(
        &self,
        key: i32,
        manager: Option<&mut dyn MaterialManager>,
    ) -> MaterialFind {
        let mut manager = manager;
        if let Some(cached) = &self.cached {
            if cached.cache_key() == key {
                return MaterialFind::Cached;
            }
            if key == -1 {
                if let Some(mgr) = manager.as_deref_mut() {
                    if mgr.validate_cached(cached.as_ref()) {
                        return MaterialFind::Cached;
                    }
                }
            }
        }
        if let Some(mgr) = manager.as_deref_mut() {
            if let Some(result) = mgr.lookup(self.manager_handle, key, 1) {
                if result.flag_a() || result.flag_b() {
                    return MaterialFind::Found(result);
                }
            }
        }
        MaterialFind::NotFound
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeFactory {
        shader: Option<ShaderRef>,
    }

    impl ShaderFactory for FakeFactory {
        fn create(&mut self, _name: Option<&str>) -> Option<ShaderRef> {
            self.shader.take()
        }
    }

    #[test]
    fn construct_uses_empty_id_without_name() {
        let mut factory = FakeFactory { shader: None };
        let mut destroyed = Vec::new();
        let material = ShaderMaterial::construct(
            &|_| {},
            None,
            &|_| 55,
            3,
            false,
            &mut factory,
            &mut |s| destroyed.push(s),
        );
        assert_eq!(material.name_id, 3);
        assert_eq!(material.geometry_shader, 0);
        assert!(!material.flag);
        assert!(destroyed.is_empty());
    }

    #[test]
    fn construct_creates_shader_and_balances_refs() {
        let mut factory = FakeFactory {
            shader: Some(ShaderRef {
                filename_id: 9,
                ref_count: 1,
            }),
        };
        let mut destroyed = Vec::new();
        let material = ShaderMaterial::construct(
            &|_| {},
            Some("shader.fx"),
            &|_| 9,
            3,
            true,
            &mut factory,
            &mut |s| destroyed.push(s),
        );
        assert_eq!(material.name_id, 9);
        // 参照は 1 → 増やして 2 → 減らして 1 なので破棄されない
        assert!(destroyed.is_empty());
    }

    #[test]
    fn filename_matching() {
        let material = ShaderMaterial {
            name_id: 9,
            ..Default::default()
        };
        assert!(material.matches_shader_filename(Some(&ShaderRef {
            filename_id: 9,
            ref_count: 1,
        })));
        assert!(!material.matches_shader_filename(Some(&ShaderRef {
            filename_id: 8,
            ref_count: 1,
        })));
        assert!(!material.matches_shader_filename(None));
    }

    struct FakeEntry {
        key: i32,
        a: bool,
        b: bool,
    }

    impl MaterialEntry for FakeEntry {
        fn cache_key(&self) -> i32 {
            self.key
        }
        fn flag_a(&self) -> bool {
            self.a
        }
        fn flag_b(&self) -> bool {
            self.b
        }
    }

    struct FakeManager {
        validate: bool,
        result: Option<FakeEntry>,
    }

    impl MaterialManager for FakeManager {
        fn validate_cached(&mut self, _entry: &dyn MaterialEntry) -> bool {
            self.validate
        }
        fn lookup(
            &mut self,
            _handle: usize,
            _key: i32,
            _flag: u32,
        ) -> Option<Box<dyn MaterialEntry>> {
            self.result
                .take()
                .map(|e| Box::new(e) as Box<dyn MaterialEntry>)
        }
    }

    #[test]
    fn find_material_cache_and_lookup_paths() {
        let cache = MaterialCache {
            manager_handle: 3,
            cached: Some(Box::new(FakeEntry {
                key: 7,
                a: false,
                b: false,
            })),
        };
        // キー一致ならキャッシュ
        assert!(matches!(cache.find_material(7, None), MaterialFind::Cached));
        // キー -1 で有効確認が通ればキャッシュ
        let mut mgr = FakeManager {
            validate: true,
            result: None,
        };
        assert!(matches!(
            cache.find_material(-1, Some(&mut mgr)),
            MaterialFind::Cached
        ));
        // それ以外は管理者検索。有効フラグが無ければ見つからない
        let mut mgr2 = FakeManager {
            validate: false,
            result: Some(FakeEntry {
                key: 1,
                a: false,
                b: false,
            }),
        };
        assert!(matches!(
            cache.find_material(5, Some(&mut mgr2)),
            MaterialFind::NotFound
        ));
        let mut mgr3 = FakeManager {
            validate: false,
            result: Some(FakeEntry {
                key: 1,
                a: true,
                b: false,
            }),
        };
        assert!(matches!(
            cache.find_material(5, Some(&mut mgr3)),
            MaterialFind::Found(_)
        ));
    }

}
