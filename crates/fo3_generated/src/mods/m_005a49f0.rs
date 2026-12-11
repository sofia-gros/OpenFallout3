pub fn g005a49f0_m_FUN_005a49f0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((env.fix::<u32>(this_ + 28) as u32) & (16384 as u32)) != 0) { true } else { false });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
