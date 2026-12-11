pub fn g005a3b90_m_FUN_005a3b90_0(env: &mut Env, this_: u32) -> u8 {
    let mut v: u8 = 0;
    let mut __pc: u32 = 4;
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
    let __t1 = (((v as i32) & (1 as i32)) as u8);
    v = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (((v as i32) >> ((5) as u32)) as u8);
    v = __t2;
    __pc = 2;
    }
    4 => {
    v = env.fix::<u8>(this_ + 28);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
