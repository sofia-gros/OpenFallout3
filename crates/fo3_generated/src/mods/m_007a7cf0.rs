pub fn g007a7cf0_m_FUN_007a7cf0_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut g: u32 = 0;
    let mut n: u32 = 0;
    let mut j: u32 = 0;
    let mut off: u32 = 0;
    let mut __pc: u32 = 17;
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
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 10) as u32)) { 16 } else { 0 };
    }
    3 => {
    __pc = if ((j as u32) < (n as u32)) { 10 } else { 1 };
    }
    4 => {
    let __t1 = ((off as u32) + (20 as u32));
    off = __t1;
    __pc = 3;
    }
    5 => {
    j = ((j) + 1);
    __pc = 4;
    }
    6 => {
    let __t2 = ((off as u32) - (20 as u32));
    off = __t2;
    __pc = 5;
    }
    7 => {
    j = ((j) - 1);
    __pc = 6;
    }
    8 => {
    let __t3 = env.fix::<u32>(g + 32);
    n = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u32>(g + 32) as u32) != (n as u32)) { 8 } else { 5 };
    }
    10 => {
    __pc = 9;
    }
    11 => {
    off = (0 as u32);
    __pc = 10;
    }
    12 => {
    __pc = if ((j as u32) < (n as u32)) { 11 } else { 1 };
    }
    13 => {
    j = (0 as u32);
    __pc = 12;
    }
    14 => {
    n = env.fix::<u32>(g + 32);
    __pc = 13;
    }
    15 => {
    __pc = if (g != PTR_NULL) { 14 } else { 1 };
    }
    16 => {
    g = env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
    __pc = 15;
    }
    17 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g007a7cf0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
