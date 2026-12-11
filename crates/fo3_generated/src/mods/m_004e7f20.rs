pub fn g004e7f20_m_FUN_004e7f20_0(env: &mut Env, this_: u32) -> bool {
    let mut value: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((value as u32) >= (61 as u32)) && ((value as u32) <= (64 as u32))) { true } else { false });
    __pc = 0;
    }
    2 => {
    value = (env.fix::<u8>(this_ + 4) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
