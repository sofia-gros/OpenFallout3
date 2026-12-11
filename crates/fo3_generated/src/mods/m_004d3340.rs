pub fn g004d3340_m_FUN_004d3340_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.fix::<u8>(this_ + 36) as i32) | (32 as i32)) as u8);
    env.set_fix::<u8>(this_ + 36, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<u8>(this_ + 36) as i32) & (13 as i32)) as u8);
    env.set_fix::<u8>(this_ + 36, __t2);
    __pc = 1;
    }
    4 => {
    __pc = if enabled { 2 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g004d3340_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
