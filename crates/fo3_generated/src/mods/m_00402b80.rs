pub fn g00402b80_m_FUN_00402b80_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(this_ + 0);
    env.set_g::<i32>(152, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
