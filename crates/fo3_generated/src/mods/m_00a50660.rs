pub fn g00a50660_m_SetPoint3ControlHandle_0(env: &mut Env, this_: u32, kControlHandle: u32, usChannel: u16) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = kControlHandle;
    env.set_fix::<u32>((this_ as u32) + 40, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (!(usChannel != 0)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
