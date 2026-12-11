pub fn g00509b90_m_FUN_00509b90_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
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
    __pc = if ((i as i32) < (12 as i32)) { 4 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(((this_ + 0) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    let __t2: u32 = env.fix::<u32>((this_ + 0) + ((i as u32) * 4));
    if __t2 != PTR_NULL {
    g00509b90_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 3;
    }
    5 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00509b90_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
