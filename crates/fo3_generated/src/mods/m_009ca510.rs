pub fn g009ca510_m_DispatchAndDelete_0(env: &mut Env, this_: u32, apArg: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = this_;
    if __t1 != PTR_NULL {
    g009ca510_vdisp_1(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<u8>(this_ + 49) as i32)) { 4 } else { 1 };
    }
    4 => {
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009ca510_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009ca510_vdisp_2(env: &mut Env, obj: u32, a0: u16, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
