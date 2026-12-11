pub fn g005b3dd0_m_FUN_005b3dd0_0(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((((env.fix::<u8>(this_ + 28) as i32) != (0 as i32)) && ((env.fix::<i32>(this_ + 24) as i32) != (0 as i32)))) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
