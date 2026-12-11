pub fn g00e484e0_m_ScatterBytes_0(env: &mut Env, this_: u32, dst: u32) -> () {
    let mut i: i32 = 0;
    let mut v: u32 = 0;
    let mut b: u8 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 16) as i32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = b;
    env.set_fix::<u8>((env.fix::<u32>(dst + 32) + ((((v as u32) >> ((8) as u32)) as u32) * 1)), __t1);
    __pc = 1;
    }
    4 => {
    b = env.fix::<u8>(((env.fix::<u32>(this_ + 12) + ((i as u32) * 4)) as u32));
    __pc = 3;
    }
    5 => {
    v = env.fix::<u32>(env.fix::<u32>(this_ + 12) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
