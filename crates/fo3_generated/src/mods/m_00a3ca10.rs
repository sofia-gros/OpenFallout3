pub fn g00a3ca10_m_FUN_00a3ca10_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(0, 4) as u32);
    env.set_fix::<u32>((this_ as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
