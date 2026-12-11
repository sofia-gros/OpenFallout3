pub fn g005515e0_m_FUN_005515e0_0(env: &mut Env, this_: u32, amount: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 64) as u32) + (amount as u32));
    env.set_fix::<u32>(this_ + 64, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005515e0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
