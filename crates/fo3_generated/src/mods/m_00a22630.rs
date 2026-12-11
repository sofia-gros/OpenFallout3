pub fn g00a22630_m_SetFlags_0(env: &mut Env, this_: u32, a1: u32, uiFlags: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u8>(env.fix::<u32>((a1 as u32) + 40) + 18) as u8) | ((uiFlags as u8) as u8));
    env.set_fix::<u8>(env.fix::<u32>((a1 as u32) + 40) + 18, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 32) as u32) | (uiFlags as u32));
    env.set_fix::<u32>(this_ + 32, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (env.fix::<u32>((a1 as u32) + 40) != PTR_NULL) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
