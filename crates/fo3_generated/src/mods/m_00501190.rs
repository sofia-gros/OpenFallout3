pub fn g00501190_m_FUN_00501190_0(env: &mut Env, this_: u32) -> u8 {
    let mut value: u8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = (((value as i32) & (1 as i32)) as u8);
    value = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (!value);
    value = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (((value as i32) >> ((6) as u32)) as u8);
    value = __t3;
    __pc = 3;
    }
    5 => {
    value = env.fix::<u8>(this_ + 76);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
