pub fn g005acd90_m_FUN_005acd90_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
