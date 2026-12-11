pub fn g007f97c0_m_FUN_007f97c0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as i8);
    env.set_fix::<i8>(this_ + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
