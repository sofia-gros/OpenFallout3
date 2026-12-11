pub fn g005ad690_m_FUN_005ad690_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (2 as u8);
    env.set_fix::<u8>(this_ + 0, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
