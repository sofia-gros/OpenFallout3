pub fn g005ad730_m_FUN_005ad730_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
