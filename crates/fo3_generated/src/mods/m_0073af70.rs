pub fn g0073af70_m_FUN_0073af70_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u8>((this_ as u32) + ((48 as u32) * 1)) as i32) >> ((3) as u32)) as i32) & (1 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
