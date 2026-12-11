pub fn g00613880_m_FUN_00613880_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if env.fix::<bool>(this_ + 205) { (1 as u32) } else { env.fix::<u32>(this_ + 200) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
