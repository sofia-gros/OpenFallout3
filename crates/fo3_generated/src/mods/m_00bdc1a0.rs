pub fn g00bdc1a0_m_FUN_00bdc1a0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 720, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = false;
    env.set_fix::<bool>(this_ + 732, __t2);
    __pc = 1;
    }
    3 => {
    env.set_fix::<i32>(this_ + 724, 0);
    env.set_fix::<i32>(this_ + 728, 0);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
