//! Entry spine, generated from the canon entry function (canon 0x006ee300).
//! Initialization calls run in canon order, then the frame loop,
//! then the shutdown calls in canon order, all through the dispatch layer.

pub fn run() -> i32 {
    let _ = crate::dispatch::slot_00aa5e70(0, 0, 0, 0, 0);
    let _ = crate::dispatch::slot_00aa5d90(0);
    let _ = crate::dispatch::slot_00aa5dc0(0);
    let _ = crate::dispatch::slot_00aa5df0(0);
    let _ = crate::dispatch::slot_00aa5e20(0);
    let _ = crate::dispatch::slot_006e4c30(0);
    let _ = crate::dispatch::slot_004766a0(0);
    // not wired in spine: canon 0x007f92a0 (signature undecided)
    // not wired in spine: canon 0x007f9140 (signature undecided)
    let _ = crate::dispatch::slot_0089f850(0);
    let _ = crate::dispatch::slot_00ab5c60();
    let _ = crate::dispatch::slot_00476920();
    let _ = crate::dispatch::slot_00bfc3f0();
    let _ = crate::dispatch::slot_00b458d0();
    let _ = crate::dispatch::slot_004340c0();
    let _ = crate::dispatch::slot_00aa65e0();
    let _ = crate::dispatch::slot_00404eb0(0, 0);
    // not wired in spine: canon 0x00432f70 (signature undecided)
    // not wired in spine: canon 0x00829290 (signature undecided)
    // not wired in spine: canon 0x006ecb50 (signature undecided)
    let _ = crate::dispatch::slot_00539ff0(0, 0);
    // not wired in spine: canon 0x004302c0 (signature undecided)
    // not wired in spine: canon 0x00491390 (signature undecided)
    let _ = crate::dispatch::slot_0043b7a0();
    let _ = crate::dispatch::slot_0048fee0();
    let _ = crate::dispatch::slot_0048fb40(false);
    let _ = crate::dispatch::slot_00bce1f0();
    let _ = crate::dispatch::slot_006e4be0(0, 0);
    // not wired in spine: canon 0x00bccee0 (signature undecided)
    let _ = crate::dispatch::slot_00bce5f0(0, 0);
    let _ = crate::dispatch::slot_00bc8140(0, 0, 0, false);
    let _ = crate::dispatch::slot_00bc7cc0(0, 0);
    let _ = crate::dispatch::slot_006e4e40();
    let _ = crate::dispatch::slot_006e9720(0, 0, 0);
    let _ = crate::dispatch::slot_00617ca0(0);
    let _ = crate::dispatch::slot_006e4240(0);
    let _ = crate::dispatch::slot_004a0370(0, 0);
    let _ = crate::dispatch::slot_006eb130(0, 0, 0);
    let _ = crate::dispatch::slot_006eb0c0(0, 0, 0);
    let _ = crate::dispatch::slot_006e4170();
    let _ = crate::dispatch::slot_006e9ba0(0);
    let _ = crate::dispatch::slot_0061ab60(0);
    let _ = crate::dispatch::slot_0058ee80();
    let _ = crate::dispatch::slot_006e49d0(0, false);
    let _ = crate::dispatch::slot_005cc010();
    let _ = crate::dispatch::slot_006e5720();
    let _ = crate::dispatch::slot_006e2570();
    let _ = crate::dispatch::slot_007facb0(0, 0, false, 0);
    let _ = crate::dispatch::slot_006eb1a0(0, 0);
    let _ = crate::dispatch::slot_00724a80(0);
    let _ = crate::dispatch::slot_005f1140();
    // not wired in spine: canon 0x0044f4b0 (signature undecided)
    let _ = crate::dispatch::slot_00609220(0);
    // not wired in spine: canon 0x005e9ad0 (signature undecided)
    let _ = crate::dispatch::slot_005e31d0(0);
    let _ = crate::dispatch::slot_00491a90();
    let _ = crate::dispatch::slot_00435fb0(0, 0);
    let _ = crate::dispatch::slot_00772750(0);
    let _ = crate::dispatch::slot_0078cf20(0);
    let _ = crate::dispatch::slot_0043bbe0(0);
    let _ = crate::dispatch::slot_006e7db0(0, 0);
    let _ = crate::dispatch::slot_006e80e0(0);
    let _ = crate::dispatch::slot_0061abe0();
    let _ = crate::dispatch::slot_00c24b70();
    let _ = crate::dispatch::slot_00bc8600();
    let _ = crate::dispatch::slot_0043cd60(0, 0);
    let _ = crate::dispatch::slot_00619c40();
    let _ = crate::dispatch::slot_007f9d50(0);
    let _ = crate::dispatch::slot_007fb230(0, 0, 0, 0, 0, 0, 0, false, 0, 0);
    let _ = crate::dispatch::slot_00aa4b30(0, 0);
    loop {
        let _ = crate::dispatch::slot_006edbe0(0);
        // canon quit check: call to 0x005dc960 on the globals object.
        // That address has no independent function entry in the exe census
        // (it lies inside entry 0x005dc8d0), so the loop cannot wire it yet.
        if quit_requested() { break; }
    }
    let _ = crate::dispatch::slot_0061aef0();
    let _ = crate::dispatch::slot_0061cfd0(0);
    let _ = crate::dispatch::slot_00af0de0(0, 0);
    let _ = crate::dispatch::slot_0084c0d0();
    let _ = crate::dispatch::slot_00431ba0(0);
    let _ = crate::dispatch::slot_007241b0(0);
    let _ = crate::dispatch::slot_006e2360();
    let _ = crate::dispatch::slot_0048f980();
    let _ = crate::dispatch::slot_0048f9b0();
    let _ = crate::dispatch::slot_00619140();
    let _ = crate::dispatch::slot_006e4010();
    let _ = crate::dispatch::slot_00491e00();
    let _ = crate::dispatch::slot_0069d7d0();
    let _ = crate::dispatch::slot_006c3990();
    let _ = crate::dispatch::slot_006beb00();
    let _ = crate::dispatch::slot_0046b710();
    let _ = crate::dispatch::slot_0056a290();
    let _ = crate::dispatch::slot_0056ca20();
    // not wired in spine: canon 0x005e9ad0 (signature undecided)
    let _ = crate::dispatch::slot_005e9a60(0);
    let _ = crate::dispatch::slot_006e4fd0();
    // not wired in spine: canon 0x0044f4b0 (signature undecided)
    let _ = crate::dispatch::slot_00609300(0);
    let _ = crate::dispatch::slot_0058ef20();
    let _ = crate::dispatch::slot_007a91b0();
    let _ = crate::dispatch::slot_00bce1f0();
    let _ = crate::dispatch::slot_0059b5f0();
    let _ = crate::dispatch::slot_004c0cc0();
    let _ = crate::dispatch::slot_00405170();
    let _ = crate::dispatch::slot_006bd950(0);
    // not wired in spine: canon 0x00bccee0 (signature undecided)
    // not wired in spine: canon 0x00491390 (signature undecided)
    let _ = crate::dispatch::slot_00539fa0(0, 0);
    let _ = crate::dispatch::slot_006e8670(0, 0);
    let _ = crate::dispatch::slot_006e8740(0, 0);
    let _ = crate::dispatch::slot_005cc090();
    let _ = crate::dispatch::slot_00829880();
    let _ = crate::dispatch::slot_00b458f0();
    let _ = crate::dispatch::slot_0048fb40(false);
    let _ = crate::dispatch::slot_004340e0();
    let _ = crate::dispatch::slot_00ab5ca0();
    let _ = crate::dispatch::slot_004792a0();
    let _ = crate::dispatch::slot_00bfc650();
    let _ = crate::dispatch::slot_0089f910();
    let _ = crate::dispatch::slot_006ef370(0, 0);
    let _ = crate::dispatch::slot_006a0250(0, 0);
    let _ = crate::dispatch::slot_006ef260(0);
    0
}

fn quit_requested() -> bool {
    crate::unwired::unwired()
}
