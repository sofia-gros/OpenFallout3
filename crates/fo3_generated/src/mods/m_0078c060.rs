pub fn g0078c060_m_TestBit21_2(env: &mut Env, this_: u32) -> u8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((((env.fix::<u32>(this_ + 8) as u32) >> ((21) as u32)) as u8) as i32) & (1 as i32)) as u8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0078c060_m_FUN_0078c060_0(env: &mut Env, this_: u32, v: u32) -> () {
    let mut idx: i32 = 0;
    let mut stop: u32 = 0;
    let mut i: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 11;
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
    __pc = if ((i as u32) < (stop as u32)) { 8 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if (g0078c060_m_TestBit21_2(env, item) != 0) { 4 } else { 3 };
    }
    6 => {
    __pc = 1;
    }
    7 => {
    __pc = if (!(item != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    __pc = 7;
    }
    9 => {
    i = env.fix::<u32>((this_ + 20) + ((idx as u32) * 4));
    __pc = 2;
    }
    10 => {
    stop = env.fix::<u32>((this_ + 36) + ((idx as u32) * 4));
    __pc = 9;
    }
    11 => {
    idx = env.fix::<i32>(v + 4);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}

pub fn g0078c060_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
