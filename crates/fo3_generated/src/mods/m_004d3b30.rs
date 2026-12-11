pub fn g004d3b30_m_FUN_004d3b30_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((env.fix::<u8>(this_ + 36) as i32) & (16 as i32)) as i32) != (0 as i32))) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
