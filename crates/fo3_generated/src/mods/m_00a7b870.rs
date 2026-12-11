pub fn g00a7b870_m_FUN_00a7b870_0(env: &mut Env, this_: u32, self_: u32, arg1: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let _ = self_;
    return;
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(self_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as i16);
    env.set_fix::<i16>(self_ + 0, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
