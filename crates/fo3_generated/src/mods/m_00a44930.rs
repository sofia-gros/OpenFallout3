pub fn g00a44930_m_FUN_00a44930_0(env: &mut Env, this_: u32, apTextKey: u32) -> bool {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(apTextKey + 0);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
