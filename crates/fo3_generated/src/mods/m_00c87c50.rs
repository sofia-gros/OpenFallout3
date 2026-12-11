pub fn g00c87c50_m_FUN_00c87c50_0(env: &mut Env, this_: u32, apObject: u32) -> () {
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
    let __t1 = apObject;
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 8) != apObject) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00c87c50_vdisp_1(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
