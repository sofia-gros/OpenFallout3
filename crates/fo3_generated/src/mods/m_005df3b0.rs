pub fn g005df3b0_m_FUN_005df3b0_0(env: &mut Env, this_: u32) -> u32 {
    let mut inner: u32 = 0;
    let mut maxv: u32 = 0;
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut v: u16 = 0;
    let mut count2: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return maxv;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (count2 as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = (v as u32);
    maxv = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((maxv as u32) <= (v as u32)) { 4 } else { 2 };
    }
    6 => {
    v = (((((env.fix::<u32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 60) + ((env.fix::<u16>((env.fix::<u32>(inner + 52) + ((i as u32) * 12)) + 0) as u32) * 16)) + 12) as u32) >> ((13) as u32)) as u32) & (7 as u32)) as u16);
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    8 => {
    count2 = env.fix::<u32>(inner + 56);
    __pc = 7;
    }
    9 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 10;
    }
    10 => {
    __pc = if ((i as u32) < (count as u32)) { 13 } else { 8 };
    }
    11 => {
    let __t3 = (v as u32);
    maxv = __t3;
    __pc = 9;
    }
    12 => {
    __pc = if ((maxv as u32) <= (v as u32)) { 11 } else { 9 };
    }
    13 => {
    v = (((((env.fix::<u32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 60) + ((env.fix::<u16>(env.fix::<u32>(inner + 36) + ((i as u32) * 2)) as u32) * 16)) + 12) as u32) >> ((13) as u32)) as u32) & (7 as u32)) as u16);
    __pc = 12;
    }
    14 => {
    i = (0 as u32);
    __pc = 10;
    }
    15 => {
    count = env.fix::<u32>(inner + 40);
    __pc = 14;
    }
    16 => {
    maxv = (0 as u32);
    __pc = 15;
    }
    17 => {
    inner = env.fix::<u32>(this_ + 8);
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return 0;
}
