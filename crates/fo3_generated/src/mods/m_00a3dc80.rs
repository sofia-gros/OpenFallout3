pub fn g00a3dc80_m_FUN_00a3dc80_0(env: &mut Env, this_: u32, kCloning: u32) -> () {
    let mut pkPath: u32 = 0;
    let mut pkPct: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (pkPct != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    pkPct = env.fix::<u32>((this_ + 28) + 0);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (pkPath != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    pkPath = env.fix::<u32>((this_ + 24) + 0);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00a3dc80_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
