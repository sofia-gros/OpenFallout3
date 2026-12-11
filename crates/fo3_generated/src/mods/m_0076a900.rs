pub fn g0076a900_m_FUN_0076a900_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 0, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
