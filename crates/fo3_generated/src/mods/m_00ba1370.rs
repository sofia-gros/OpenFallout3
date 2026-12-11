pub fn g00ba1370_m_FUN_00ba1370_0(env: &mut Env, this_: u32, flag: i8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = flag;
    env.set_fix::<i8>(env.fix::<u32>(this_ + 16) + 20, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
