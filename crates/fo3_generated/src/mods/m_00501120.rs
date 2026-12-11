pub fn g00501120_m_FUN_00501120_0(env: &mut Env, this_: u32) -> u8 {
    let mut value: u8 = 0;
    let mut __pc: u32 = 3;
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
    value = (((env.fix::<u32>(this_ + 8) as u32) >> ((19) as u32)) as u8);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return 0;
}
