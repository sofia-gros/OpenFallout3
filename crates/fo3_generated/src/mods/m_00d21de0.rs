pub fn g00d21de0_m_FUN_00d21de0_0(env: &mut Env, this_: u32, arg0: i32) -> u32 {
    let mut __pc: u32 = 2;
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
    let __t1 = (((((((env.fix::<u8>(this_ + 9) as u8) + (env.fix::<u8>(this_ + 8) as u8)) as i32) + (5 as i32)) as i32) * (4 as i32)) as u8);
    env.set_fix::<u8>(this_ + 10, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
