pub fn g00a71520_fn_0(env: &mut Env, pOwner: u32, uiOffset: u32, uiBit: u32) -> () {
    let mut uiIndex: u32 = 0;
    let mut pBase: u32 = 0;
    let mut uiShift: u32 = 0;
    let mut ucMask: u8 = 0;
    let mut ucValue: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((env.fix::<u8>(pBase + ((uiOffset as u32) * 1)) as u8) & ((!ucMask) as u8)) as u8) | (ucValue as u8));
    env.set_fix::<u8>((pBase + ((uiOffset as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    ucValue = (((0 as u32) << ((uiShift) as u32)) as u8);
    __pc = 1;
    }
    3 => {
    ucMask = (((3 as u32) << ((uiShift) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    uiShift = ((uiBit as u32) * (2 as u32));
    __pc = 3;
    }
    5 => {
    pBase = env.ptr_add(env.fix::<u32>((((env.fix::<u32>((env.ptr_add((pOwner as u32), (40 as i64)) as u32)) as u32) + (28 as u32)) as u32)), (((uiIndex as u32) * (48 as u32)) as i64));
    __pc = 4;
    }
    6 => {
    uiIndex = env.fix::<u32>((((env.fix::<u32>((env.ptr_add((pOwner as u32), (12 as i64)) as u32)) as u32) + (28 as u32)) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
