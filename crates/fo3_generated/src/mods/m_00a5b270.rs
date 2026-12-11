pub fn g00a5b270_fn_0(env: &mut Env, mut pcString: u32, mut uiLength: u32) -> u32 {
    let mut h: u32 = 0;
    let mut count: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((h as u32) % (513 as u32));
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i8>(pcString + ((0 as u32) * 1)) != 0) { 4 } else { 1 };
    }
    3 => {
    let __t1 = pcString;
    pcString = env.ptr_add(__t1, 1);
    __pc = 2;
    }
    4 => {
    let __t2 = ((((h as u32) * (33 as u32)) as u32) + ((env.fix::<i8>(pcString + ((0 as u32) * 1)) as u32) as u32));
    h = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if (count != 0) { 11 } else { 2 };
    }
    6 => {
    count = ((count) - 1);
    __pc = 5;
    }
    7 => {
    let __t3 = env.ptr_add(pcString, (4 as i64));
    pcString = __t3;
    __pc = 6;
    }
    8 => {
    let __t4 = ((((h as u32) * (33 as u32)) as u32) + ((env.fix::<i8>(pcString + ((3 as u32) * 1)) as u32) as u32));
    h = __t4;
    __pc = 7;
    }
    9 => {
    let __t5 = ((((h as u32) * (33 as u32)) as u32) + ((env.fix::<i8>(pcString + ((2 as u32) * 1)) as u32) as u32));
    h = __t5;
    __pc = 8;
    }
    10 => {
    let __t6 = ((((h as u32) * (33 as u32)) as u32) + ((env.fix::<i8>(pcString + ((1 as u32) * 1)) as u32) as u32));
    h = __t6;
    __pc = 9;
    }
    11 => {
    let __t7 = ((((h as u32) * (33 as u32)) as u32) + ((env.fix::<i8>(pcString + ((0 as u32) * 1)) as u32) as u32));
    h = __t7;
    __pc = 10;
    }
    12 => {
    count = ((((((uiLength as u32) - (1 as u32)) as u32) / (4 as u32)) as u32) + (1 as u32));
    __pc = 11;
    }
    13 => {
    __pc = if ((uiLength as u32) > (0 as u32)) { 12 } else { 2 };
    }
    14 => {
    let __t8 = (((uiLength as i64) & (4294967292 as i64)) as u32);
    uiLength = __t8;
    __pc = 13;
    }
    15 => {
    h = (0 as u32);
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return 0;
}
