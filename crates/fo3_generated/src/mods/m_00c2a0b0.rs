pub fn g00c2a0b0_m_FUN_00c2a0b0_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>(env.fix::<u32>(this_ + 60) + 36, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
