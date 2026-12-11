pub fn g005a49a0_m_FUN_005a49a0_0(env: &mut Env, this_: u32) -> i8 {
    let mut t: u8 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (t as i8);
    __pc = 0;
    }
    2 => {
    let __t1 = (((t as i32) & (1 as i32)) as u8);
    t = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<u32>(this_ + 28) as u32) >> ((11) as u32)) as u8);
    t = __t2;
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
