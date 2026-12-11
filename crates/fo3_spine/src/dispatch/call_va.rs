//! 背骨スロットの VA 呼出表（配線済みモジュール優先で機械生成）。
//! this には大域オブジェクトのハンドルを、他の引数には 0 値を渡す。
//! 各スロット本体は実状態（state）から本来の入力を読む。

use crate::state::with_state;

/// VA に対応する背骨スロットが存在するか。
pub fn has_slot(va: u32) -> bool {
    matches!(va, 0x00404eb0 | 0x00405170 | 0x004302c0 | 0x00431ba0 | 0x00432f70 | 0x004340c0 | 0x004340e0 | 0x00435fb0 | 0x0043b7a0 | 0x0043bbe0 | 0x0043cd60 | 0x0044f4b0 | 0x0046b710 | 0x004766a0 | 0x00476920 | 0x004792a0 | 0x0048f980 | 0x0048f9b0 | 0x0048fb40 | 0x0048fee0 | 0x00491390 | 0x00491a90 | 0x00491e00 | 0x004a0370 | 0x004c0cc0 | 0x00539fa0 | 0x00539ff0 | 0x0056a290 | 0x0056ca20 | 0x0058ee80 | 0x0058ef20 | 0x0059b5f0 | 0x005cc010 | 0x005cc090 | 0x005e31d0 | 0x005e9a60 | 0x005e9ad0 | 0x005f1140 | 0x00609220 | 0x00609300 | 0x00617ca0 | 0x00619140 | 0x00619c40 | 0x0061ab60 | 0x0061abe0 | 0x0061aef0 | 0x0061cfd0 | 0x0069d7d0 | 0x006a0250 | 0x006bd950 | 0x006beb00 | 0x006c3990 | 0x006e2360 | 0x006e2570 | 0x006e4010 | 0x006e4170 | 0x006e4240 | 0x006e49d0 | 0x006e4be0 | 0x006e4c30 | 0x006e4e40 | 0x006e4fd0 | 0x006e5720 | 0x006e7db0 | 0x006e80e0 | 0x006e8670 | 0x006e8740 | 0x006e9720 | 0x006e9ba0 | 0x006eb0c0 | 0x006eb130 | 0x006eb1a0 | 0x006ecb50 | 0x006edbe0 | 0x006ef260 | 0x006ef370 | 0x007241b0 | 0x00724a80 | 0x00772750 | 0x0078cf20 | 0x007a91b0 | 0x007f9140 | 0x007f92a0 | 0x007f9d50 | 0x007facb0 | 0x007fb230 | 0x00829290 | 0x00829880 | 0x0084c0d0 | 0x0089f850 | 0x0089f910 | 0x00aa4b30 | 0x00aa5d90 | 0x00aa5dc0 | 0x00aa5df0 | 0x00aa5e20 | 0x00aa5e70 | 0x00aa65e0 | 0x00ab5c60 | 0x00ab5ca0 | 0x00af0de0 | 0x00b458d0 | 0x00b458f0 | 0x00bc7cc0 | 0x00bc8140 | 0x00bc8600 | 0x00bccee0 | 0x00bce1f0 | 0x00bce5f0 | 0x00bfc3f0 | 0x00bfc650 | 0x00c24b70)
}

/// VA の背骨スロットを実行する。存在しなければ false。
pub fn call_va(va: u32) -> bool {
    let g = with_state(|st| st.globals_obj as usize);
    match va {
        0x00404eb0 => { crate::canon_impls::batch1::slot_00404eb0(g, g); true }
        0x00405170 => { crate::canon_impls::batch3::slot_00405170(); true }
        0x004302c0 => { super::wired_init::slot_004302c0(); true }
        0x00431ba0 => { crate::canon_impls::batch3::slot_00431ba0(g); true }
        0x00432f70 => { crate::canon_impls::batch1::slot_00432f70(); true }
        0x004340c0 => { crate::canon_impls::batch1::slot_004340c0(); true }
        0x004340e0 => { crate::canon_impls::batch3::slot_004340e0(); true }
        0x00435fb0 => { crate::canon_impls::batch1::slot_00435fb0(g, g); true }
        0x0043b7a0 => { super::wired_init::slot_0043b7a0(); true }
        0x0043bbe0 => { crate::canon_impls::batch1::slot_0043bbe0(g); true }
        0x0043cd60 => { crate::canon_impls::batch1::slot_0043cd60(g, g); true }
        0x0044f4b0 => { crate::canon_impls::batch1::slot_0044f4b0(); true }
        0x0046b710 => { crate::canon_impls::batch3::slot_0046b710(); true }
        0x004766a0 => { crate::canon_impls::batch1::slot_004766a0(g); true }
        0x00476920 => { crate::canon_impls::batch1::batch1_b::slot_00476920(); true }
        0x004792a0 => { super::wired_rest::slot_004792a0(); true }
        0x0048f980 => { super::wired_rest::slot_0048f980(); true }
        0x0048f9b0 => { crate::canon_impls::batch3::slot_0048f9b0(); true }
        0x0048fb40 => { crate::canon_impls::batch1::batch1_b::slot_0048fb40(false); true }
        0x0048fee0 => { crate::canon_impls::batch1::batch1_b::slot_0048fee0(); true }
        0x00491390 => { crate::canon_impls::batch1::batch1_b::slot_00491390(); true }
        0x00491a90 => { super::wired_init::slot_00491a90(); true }
        0x00491e00 => { super::wired_rest::slot_00491e00(); true }
        0x004a0370 => { super::wired_init::slot_004a0370(g, g); true }
        0x004c0cc0 => { crate::canon_impls::batch3::slot_004c0cc0(); true }
        0x00539fa0 => { crate::canon_impls::batch3::slot_00539fa0(g, g); true }
        0x00539ff0 => { crate::canon_impls::batch1::batch1_b::slot_00539ff0(g, g); true }
        0x0056a290 => { crate::canon_impls::batch3::slot_0056a290(); true }
        0x0056ca20 => { crate::canon_impls::batch3::slot_0056ca20(); true }
        0x0058ee80 => { super::wired_init::slot_0058ee80(); true }
        0x0058ef20 => { super::wired_rest::slot_0058ef20(); true }
        0x0059b5f0 => { super::wired_rest::slot_0059b5f0(); true }
        0x005cc010 => { super::wired_init::slot_005cc010(); true }
        0x005cc090 => { super::wired_rest::slot_005cc090(); true }
        0x005e31d0 => { crate::canon_impls::batch1::batch1_b::slot_005e31d0(g); true }
        0x005e9a60 => { crate::canon_impls::batch3::slot_005e9a60(g); true }
        0x005e9ad0 => { crate::canon_impls::batch1::batch1_b::slot_005e9ad0(); true }
        0x005f1140 => { super::wired_init::slot_005f1140(); true }
        0x00609220 => { crate::canon_impls::batch1::batch1_b::slot_00609220(g); true }
        0x00609300 => { crate::canon_impls::batch3::slot_00609300(g); true }
        0x00617ca0 => { crate::canon_impls::batch1::batch1_b::slot_00617ca0(g); true }
        0x00619140 => { crate::canon_impls::batch3::slot_00619140(); true }
        0x00619c40 => { crate::canon_impls::batch1::batch1_b::slot_00619c40(); true }
        0x0061ab60 => { crate::canon_impls::batch1::batch1_b::slot_0061ab60(0); true }
        0x0061abe0 => { crate::canon_impls::batch1::batch1_b::slot_0061abe0(); true }
        0x0061aef0 => { crate::canon_impls::batch3::slot_0061aef0(); true }
        0x0061cfd0 => { crate::canon_impls::batch3::slot_0061cfd0(0); true }
        0x0069d7d0 => { super::wired_rest::slot_0069d7d0(); true }
        0x006a0250 => { crate::canon_impls::batch3::batch3_b::slot_006a0250(0, 0); true }
        0x006bd950 => { crate::canon_impls::batch3::batch3_b::slot_006bd950(g); true }
        0x006beb00 => { crate::canon_impls::batch3::batch3_b::slot_006beb00(); true }
        0x006c3990 => { crate::canon_impls::batch3::batch3_b::slot_006c3990(); true }
        0x006e2360 => { super::wired_rest::slot_006e2360(); true }
        0x006e2570 => { crate::canon_impls::batch1::batch1_b::slot_006e2570(); true }
        0x006e4010 => { super::wired_rest::slot_006e4010(); true }
        0x006e4170 => { crate::canon_impls::batch1::batch1_b::slot_006e4170(); true }
        0x006e4240 => { crate::canon_impls::batch1::batch1_b::slot_006e4240(g); true }
        0x006e49d0 => { crate::canon_impls::batch1::batch1_b::slot_006e49d0(g, false); true }
        0x006e4be0 => { crate::canon_impls::batch1::batch1_b::slot_006e4be0(g, 0); true }
        0x006e4c30 => { super::wired_init::slot_006e4c30(g); true }
        0x006e4e40 => { crate::canon_impls::batch1::batch1_b::slot_006e4e40(); true }
        0x006e4fd0 => { crate::canon_impls::batch3::batch3_b::slot_006e4fd0(); true }
        0x006e5720 => { crate::canon_impls::batch2::slot_006e5720(); true }
        0x006e7db0 => { crate::canon_impls::batch2::slot_006e7db0(g, g); true }
        0x006e80e0 => { super::wired_init::slot_006e80e0(g); true }
        0x006e8670 => { super::wired_rest::slot_006e8670(g, g); true }
        0x006e8740 => { super::wired_rest::slot_006e8740(g, g); true }
        0x006e9720 => { super::wired_init::slot_006e9720(g, 0, 0); true }
        0x006e9ba0 => { super::wired_init::slot_006e9ba0(g); true }
        0x006eb0c0 => { crate::canon_impls::batch2::slot_006eb0c0(g, 0, 0); true }
        0x006eb130 => { crate::canon_impls::batch2::slot_006eb130(g, g, 0); true }
        0x006eb1a0 => { super::wired_init::slot_006eb1a0(g, g); true }
        0x006ecb50 => { super::wired_init::slot_006ecb50(); true }
        0x006edbe0 => { super::wired_init::slot_006edbe0(g); true }
        0x006ef260 => { crate::canon_impls::batch3::batch3_b::slot_006ef260(g); true }
        0x006ef370 => { crate::canon_impls::batch3::batch3_b::slot_006ef370(g, 0); true }
        0x007241b0 => { crate::canon_impls::batch3::batch3_b::slot_007241b0(g); true }
        0x00724a80 => { crate::canon_impls::batch2::slot_00724a80(g); true }
        0x00772750 => { crate::canon_impls::batch2::slot_00772750(g); true }
        0x0078cf20 => { crate::canon_impls::batch2::slot_0078cf20(g); true }
        0x007a91b0 => { crate::canon_impls::batch3::batch3_b::slot_007a91b0(); true }
        0x007f9140 => { crate::canon_impls::batch2::slot_007f9140(); true }
        0x007f92a0 => { crate::canon_impls::batch2::slot_007f92a0(); true }
        0x007f9d50 => { super::wired_init::slot_007f9d50(g); true }
        0x007facb0 => { super::wired_init::slot_007facb0(g, g, false, 0); true }
        0x007fb230 => { super::wired_init::slot_007fb230(g, 0, 0, 0, 0, 0, 0, false, 0, 0); true }
        0x00829290 => { crate::canon_impls::batch2::slot_00829290(); true }
        0x00829880 => { crate::canon_impls::batch3::batch3_b::slot_00829880(); true }
        0x0084c0d0 => { crate::canon_impls::batch3::batch3_b::slot_0084c0d0(); true }
        0x0089f850 => { crate::canon_impls::batch2::slot_0089f850(g); true }
        0x0089f910 => { crate::canon_impls::batch3::batch3_b::slot_0089f910(); true }
        0x00aa4b30 => { crate::canon_impls::batch2::slot_00aa4b30(g, 0); true }
        0x00aa5d90 => { crate::canon_impls::batch2::slot_00aa5d90(g); true }
        0x00aa5dc0 => { crate::canon_impls::batch2::slot_00aa5dc0(g); true }
        0x00aa5df0 => { crate::canon_impls::batch2::slot_00aa5df0(g); true }
        0x00aa5e20 => { crate::canon_impls::batch2::slot_00aa5e20(g); true }
        0x00aa5e70 => { super::wired_init::slot_00aa5e70(0, 0, 0, 0, 0); true }
        0x00aa65e0 => { crate::canon_impls::batch2::slot_00aa65e0(); true }
        0x00ab5c60 => { crate::canon_impls::batch2::slot_00ab5c60(); true }
        0x00ab5ca0 => { crate::canon_impls::batch3::batch3_b::slot_00ab5ca0(); true }
        0x00af0de0 => { crate::canon_impls::batch3::batch3_b::slot_00af0de0(g, g); true }
        0x00b458d0 => { crate::canon_impls::batch2::slot_00b458d0(); true }
        0x00b458f0 => { crate::canon_impls::batch3::batch3_b::slot_00b458f0(); true }
        0x00bc7cc0 => { crate::canon_impls::batch2::slot_00bc7cc0(g, g); true }
        0x00bc8140 => { crate::canon_impls::batch2::slot_00bc8140(g, 0, 0, false); true }
        0x00bc8600 => { super::wired_init::slot_00bc8600(); true }
        0x00bccee0 => { crate::canon_impls::batch2::slot_00bccee0(); true }
        0x00bce1f0 => { crate::canon_impls::batch2::slot_00bce1f0(); true }
        0x00bce5f0 => { super::wired_init::slot_00bce5f0(0, 0); true }
        0x00bfc3f0 => { crate::canon_impls::batch2::slot_00bfc3f0(); true }
        0x00bfc650 => { super::wired_rest::slot_00bfc650(); true }
        0x00c24b70 => { crate::canon_impls::batch2::slot_00c24b70(); true }
        _ => false,
    }
}
