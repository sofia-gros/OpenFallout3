pub fn g00e06aa0_m_FUN_00e06aa0_0(env: &mut Env, this_: u32, item: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(item + 116, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(item + 112, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((!env.fix::<bool>(item + 4)) && env.fix::<bool>((this_ as u32) + 100)) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00e06aa0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
