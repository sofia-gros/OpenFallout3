pub fn g007988d0_m_FUN_007988d0_0(env: &mut Env, this_: u32, x: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = x;
    env.set_fix::<i32>(env.fix::<u32>(this_ + 156) + 116, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
