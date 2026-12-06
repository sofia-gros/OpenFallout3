//! Band D2 draft: canon 0x00612f70 (tree LOD type/texture loading).

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct StencilProp {
    pub flags: u16,
    pub reference: u32,
    pub mask: u32,
}

impl StencilProp {
    pub fn new() -> Self {
        StencilProp { flags: 0x4180, reference: 0, mask: 0xffffffff }
    }
    pub fn set_draw_mode(&mut self, mode: u16) {
        self.flags = (self.flags & !0x0c00) | (mode << 10);
    }
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct AlphaProp {
    pub flags: u16,
    pub test_ref: u8,
}

impl AlphaProp {
    pub fn new() -> Self {
        AlphaProp { flags: 0xec, test_ref: 0 }
    }
    pub fn set_alpha_blending(&mut self, on: bool) {
        if on {
            self.flags |= 0x0001;
        } else {
            self.flags &= !0x0001;
        }
    }
    pub fn set_alpha_testing(&mut self, on: bool) {
        if on {
            self.flags |= 0x0200;
        } else {
            self.flags &= !0x0200;
        }
    }
    pub fn set_test_mode(&mut self, mode: u16) {
        self.flags = (self.flags & !0x1c00) | (mode << 10);
    }
    pub fn set_test_ref(&mut self, value: u8) {
        self.test_ref = value;
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct TreeGlobals {
    pub texture: Option<usize>,
    pub texture_mirror: Option<usize>,
    pub loaded_flag: bool,
    pub stencil: Option<StencilProp>,
    pub alpha: Option<AlphaProp>,
}

pub const LIST_TEMPLATE: &str = "Data\\Meshes\\Landscape\\LOD\\%s\\Trees\\TreeTypes.lst";
pub const TEXTURE_TEMPLATE: &str = "\\Data\\Textures\\Landscape\\Trees\\%s";
pub const DEAD_TEXTURE: &str = "TreeDeadLOD.dds";
pub const SWAMP_TEXTURE: &str = "TreeSwampLOD.dds";

/// Canon 0x00612f70: load the tree-type list file if present, pick the
/// LOD tree texture (swamp variant for names starting with "DLC4"),
/// then create the stencil and alpha properties with canon flag math.
#[allow(clippy::too_many_arguments)]
pub fn load_tree_lod(
    globals: &mut TreeGlobals,
    editor_name: &str,
    format_path: &mut dyn FnMut(&str, &str) -> String,
    open_file: &mut dyn FnMut(&str, i32, u32) -> Option<usize>,
    process_file: &mut dyn FnMut(usize),
    delete_file: &mut dyn FnMut(usize),
    load_texture: &mut dyn FnMut(&str) -> usize,
    create_stencil: &mut dyn FnMut() -> StencilProp,
    create_alpha: &mut dyn FnMut() -> AlphaProp,
) {
    let path = format_path(LIST_TEMPLATE, editor_name);
    if let Some(file) = open_file(&path, 0, 0x800) {
        process_file(file);
        delete_file(file);
    }
    let tex_name = if editor_name.starts_with("DLC4") { SWAMP_TEXTURE } else { DEAD_TEXTURE };
    let tex_path = format_path(TEXTURE_TEMPLATE, tex_name);
    let texture = load_texture(&tex_path);
    globals.texture = Some(texture);
    globals.texture_mirror = Some(texture);
    globals.loaded_flag = true;
    let mut stencil = create_stencil();
    stencil.set_draw_mode(3);
    globals.stencil = Some(stencil);
    let mut alpha = create_alpha();
    alpha.set_alpha_testing(true);
    alpha.set_alpha_blending(false);
    alpha.set_test_ref(0x80);
    alpha.set_test_mode(4);
    globals.alpha = Some(alpha);
}
