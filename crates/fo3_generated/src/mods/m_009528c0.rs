pub fn g009528c0_m_FUN_009528c0_0(env: &mut Env, this_: u32, a1: i32) -> () {
    let mut count: i32 = 0;
    let mut a0: u32 = 0;
    let mut i: i32 = 0;
    let mut a: u32 = 0;
    let mut c: u32 = 0;
    let mut d: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((i as i32) < (count as i32)) { 10 } else { 0 };
    }
    2 => {
    i = ((i) + 1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (d != 0) { 3 } else { 2 };
    }
    5 => {
    d = env.fix::<u32>(c + 8);
    __pc = 4;
    }
    6 => {
    __pc = if (c != 0) { 5 } else { 2 };
    }
    7 => {
    c = env.fix::<u32>(env.fix::<u32>(a + 68) + ((i as u32) * 4));
    __pc = 6;
    }
    8 => {
    __pc = if (a != 0) { 7 } else { 2 };
    }
    9 => {
    a = env.fix::<u32>(this_ + 8);
    __pc = 8;
    }
    10 => {
    __pc = if (this_ != 0) { 9 } else { 2 };
    }
    11 => {
    __pc = if ((count as i32) > (0 as i32)) { 10 } else { 0 };
    }
    12 => {
    i = 0;
    __pc = 11;
    }
    13 => {
    let __t1 = g009528c0_vdisp_2(env, (a0 + 20));
    count = __t1;
    __pc = 12;
    }
    14 => {
    let __t2 = 0;
    count = __t2;
    __pc = 12;
    }
    15 => {
    __pc = if (a0 != 0) { 13 } else { 14 };
    }
    16 => {
    a0 = (if (this_ != 0) { env.fix::<u32>(this_ + 8) } else { (0 as u32) });
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    _ => { break; }
    }
    }
}

pub fn g009528c0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009528c0_vdisp_2(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
