pub fn g00c2b570_m_FUN_00c2b570_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>(env.fix::<u32>(this_ + 60) + 40, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
