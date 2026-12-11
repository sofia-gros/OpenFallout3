pub fn g00c879e0_m_FUN_00c879e0_0(env: &mut Env, this_: u32, result: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (if ((this_ != 0) && (env.fix::<u32>(this_ + 8) != 0)) { env.fix::<u32>(env.fix::<u32>(this_ + 8) + 16) } else { 0 });
    env.set_fix::<u32>(result, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
