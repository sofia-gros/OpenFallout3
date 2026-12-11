pub fn g0072b260_m_FUN_0072b260_0(env: &mut Env, this_: u32, value: u16, count: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = count;
    env.set_fix::<u32>(this_ + 744, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = value;
    env.set_fix::<u16>(this_ + 740, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
