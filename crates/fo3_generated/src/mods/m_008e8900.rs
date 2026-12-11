pub fn g008e8900_m_FUN_008e8900_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 11;
    env.set_fix::<i32>(this_ + 848, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(this_ + 848);
    env.set_fix::<i32>(this_ + 624, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 848) as i32) != (11 as i32)) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
