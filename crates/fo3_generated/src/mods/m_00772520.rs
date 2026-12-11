pub fn g00772520_m_FUN_00772520_0(env: &mut Env, this_: u32) -> () {
    let mut n: u32 = 0;
    let mut it: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(n + 4);
    n = __t1;
    __pc = 2;
    }
    2 => {
    __pc = if (n != PTR_NULL) { 6 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = 0;
    }
    5 => {
    __pc = if (!(it != PTR_NULL)) { 4 } else { 3 };
    }
    6 => {
    it = env.fix::<u32>(n + 0);
    __pc = 5;
    }
    7 => {
    n = (g00772520_vdisp_2(env, this_) + 48);
    __pc = 2;
    }
    8 => {
    __pc = if (g00772520_vdisp_2(env, this_) != PTR_NULL) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00772520_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00772520_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
