// ---------- 0x005b9140 ----------
// The cross-mesh helper itself was drafted by parent lane B1-15 (0x005b8a30);
// here it is a seam.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LookupOutput {
    pub id: u32,
    pub subindex: u16,
    pub index: u32,
}

pub fn cross_lookup(
    token_id: u16,
    token_index: u32,
    helper: impl Fn(u16, u32) -> Option<(u32, u16, u32)>,
) -> Option<LookupOutput> {
    let (info_id, out_tri, out_edge) = helper(token_id, token_index)?;
    Some(LookupOutput { id: info_id, subindex: out_tri, index: out_edge })
}

