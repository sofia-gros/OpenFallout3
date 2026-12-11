pub fn g00a530a0_m_FUN_00a530a0_0(env: &mut Env, this_: u32, unused: i32) -> u8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u8>(this_ + 12) as u8) != (env.g::<u8>(1) as u8))) as u8);
    __pc = 0;
    }
    2 => {
    return (0 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 16) as i32) != (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
