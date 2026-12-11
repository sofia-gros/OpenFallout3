pub fn g0073b080_m_FUN_0073b080_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u8>(this_ + 293) as u8) | (env.fix::<u8>(this_ + 292) as u8)) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
