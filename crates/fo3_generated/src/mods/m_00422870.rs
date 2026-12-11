pub fn g00422870_m_FUN_00422870_0(env: &mut Env, this_: u32) -> u8 {
    let mut r: u8 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    r = (((((env.fix::<u8>(this_ + 12) as i32) >> ((2) as u32)) as i32) & (1 as i32)) as u8);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
