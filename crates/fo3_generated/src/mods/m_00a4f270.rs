pub fn g00a4f270_m_GetFloatValue_0(env: &mut Env, this_: u32, pfOut: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 72) as f32);
    env.set_fix::<f32>(pfOut, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
