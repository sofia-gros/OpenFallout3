pub fn g00d9fb90_m_FUN_00d9fb90_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 131072;
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.obj_base(1, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (1 as i16);
    env.set_fix::<i16>(this_ + 6, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
