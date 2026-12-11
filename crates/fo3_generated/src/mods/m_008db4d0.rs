pub fn g008db4d0_m_FUN_008db4d0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1;
    env.set_fix::<i32>(this_ + 404, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as i8);
    env.set_fix::<i8>(this_ + 385, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 404) as i32) == (0 as i32)) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
