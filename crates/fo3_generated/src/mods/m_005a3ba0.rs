pub fn g005a3ba0_m_FUN_005a3ba0_0(env: &mut Env, this_: u32) -> u8 {
    let mut v: u8 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return v;
    __pc = 0;
    }
    2 => {
    v = (((((env.fix::<u32>(this_ + 28) as u32) >> ((8) as u32)) as u32) & (1 as u32)) as u8);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
