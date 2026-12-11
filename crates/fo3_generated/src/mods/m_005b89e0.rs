pub fn g005b89e0_m_FUN_005b89e0_0(env: &mut Env, this_: u32, i: u16, a: u32, b: u32, c: u32) -> () {
    let mut f: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 44) + ((env.fix::<u16>(f + 4) as u32) * 12));
    env.set_fix::<u32>(c, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.fix::<u32>(this_ + 44) + ((env.fix::<u16>(f + 2) as u32) * 12));
    env.set_fix::<u32>(b, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.fix::<u32>(this_ + 44) + ((env.fix::<u16>(f + 0) as u32) * 12));
    env.set_fix::<u32>(a, __t3);
    __pc = 2;
    }
    4 => {
    f = (env.fix::<u32>(this_ + 60) + ((i as u32) * 16));
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
