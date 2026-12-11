pub fn g005be410_m_FUN_005be410_0(env: &mut Env, this_: u32, id: u16) -> u32 {
    let mut i: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 112) as u32)) { 5 } else { 1 };
    }
    4 => {
    return (env.fix::<u32>(this_ + 108) + ((i as u32) * 8));
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u16>((env.fix::<u32>(this_ + 108) + ((i as u32) * 8)) + 4) as u16) == (id as u16)) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
