pub fn g006aa8d0_m_FUN_006aa8d0_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((!(((env.fix::<u32>(this_ + 8) as u32) >> ((5) as u32)) as u8)) as i32) & (1 as i32)) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
