pub fn g00c5df00_m_AccumulateStatistics_0(env: &mut Env, this_: u32, pStats: u32) -> () {
    let mut cf: u32 = 0;
    let mut eb: u32 = 0;
    let mut f: u32 = 0;
    let mut s: u32 = 0;
    let mut q: u32 = 0;
    let mut b: u32 = 0;
    let mut ba: u32 = 0;
    let mut k: u16 = 0;
    let mut l: u32 = 0;
    let mut c: u16 = 0;
    let mut e: u32 = 0;
    let mut j: u32 = 0;
    let mut __pc: u32 = 32;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = s;
    env.set_fix::<u32>(pStats + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = j;
    env.set_fix::<u32>(pStats + 16, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(this_ + 180);
    j = __t3;
    __pc = 2;
    }
    4 => {
    let __t4 = (env.fix::<u16>(this_ + 184) as u32);
    env.set_fix::<u32>(pStats + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = f;
    env.set_fix::<u32>(pStats + 20, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = eb;
    env.set_fix::<u32>(pStats + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = cf;
    env.set_fix::<u32>(pStats + 4, __t7);
    __pc = 6;
    }
    8 => {
    q = ((q) + 1);
    __pc = 9;
    }
    9 => {
    __pc = if ((q as u32) < (s as u32)) { 19 } else { 7 };
    }
    10 => {
    let __t8 = ((f as u32) + (e as u32));
    f = __t8;
    __pc = 8;
    }
    11 => {
    let __t9 = env.fix::<u32>(b + 208);
    e = __t9;
    __pc = 10;
    }
    12 => {
    let __t10 = ((eb as u32) + (c as u32));
    eb = __t10;
    __pc = 11;
    }
    13 => {
    let __t11 = env.fix::<u16>(l + 8);
    c = __t11;
    __pc = 12;
    }
    14 => {
    let __t12 = env.fix::<u32>(b + 184);
    l = __t12;
    __pc = 13;
    }
    15 => {
    let __t13 = ((cf as u32) + (k as u32));
    cf = __t13;
    __pc = 14;
    }
    16 => {
    let __t14 = env.fix::<u16>(ba + 80);
    k = __t14;
    __pc = 15;
    }
    17 => {
    let __t15 = env.fix::<u32>(b + 184);
    ba = __t15;
    __pc = 16;
    }
    18 => {
    __pc = if (b != PTR_NULL) { 17 } else { 8 };
    }
    19 => {
    let __t16 = env.fix::<u32>(env.fix::<u32>(this_ + 208) + ((q as u32) * 4));
    b = __t16;
    __pc = 18;
    }
    20 => {
    let __t17 = (0 as u32);
    q = __t17;
    __pc = 9;
    }
    21 => {
    __pc = 20;
    }
    22 => {
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    __pc = 23;
    }
    25 => {
    __pc = 24;
    }
    26 => {
    __pc = 25;
    }
    27 => {
    __pc = 26;
    }
    28 => {
    __pc = 27;
    }
    29 => {
    s = (env.fix::<u16>(this_ + 214) as u32);
    __pc = 28;
    }
    30 => {
    f = (0 as u32);
    __pc = 29;
    }
    31 => {
    eb = (0 as u32);
    __pc = 30;
    }
    32 => {
    cf = (0 as u32);
    __pc = 31;
    }
    _ => { break; }
    }
    }
}
