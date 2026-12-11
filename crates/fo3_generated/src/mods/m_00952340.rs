pub fn g00952340_m_FUN_00952340_0(env: &mut Env, this_: u32, a: i32, b: i32, c: i32) -> () {
    let mut t: u32 = 0;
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
    __pc = if (t != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    t = env.fix::<u32>(this_ + 8);
    __pc = 2;
    }
    4 => {
    __pc = if (this_ != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00952340_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
