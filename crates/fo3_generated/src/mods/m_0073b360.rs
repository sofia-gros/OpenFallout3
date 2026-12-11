pub fn g0073b360_m_FUN_0073b360_0(env: &mut Env, this_: u32, mask: i8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i8>(this_ + 396) as i8) * ((!mask) as i8));
    env.set_fix::<i8>(this_ + 396, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
