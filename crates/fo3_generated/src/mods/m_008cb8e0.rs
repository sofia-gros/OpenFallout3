pub fn g008cb8e0_m_GetChannelResult_0(env: &mut Env, this_: u32, usChannel: u16) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((0 as i32) == (usChannel as i32)) { 3 } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
