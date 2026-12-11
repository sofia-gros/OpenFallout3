pub fn g006b25d0_m_FUN_006b25d0_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u8);
    __pc = 0;
    }
    2 => {
    return (1 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<i32>(this_ + 76) as i32) == (0 as i32)) && (env.fix::<u32>(this_ + 28) != PTR_NULL)) && (env.fix::<u32>(this_ + 24) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
