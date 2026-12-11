pub fn g005a4a20_m_FUN_005a4a20_0(env: &mut Env, this_: u32) -> i8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return (1 as i8);
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u32>(this_ + 28) as u32) & (32768 as u32)) != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
