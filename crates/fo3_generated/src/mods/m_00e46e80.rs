pub fn g00e46e80_m_FUN_00e46e80_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 8, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 4, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 0, __t5);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
