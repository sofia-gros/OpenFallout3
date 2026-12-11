pub fn g00e10820_fn_0(env: &mut Env, c: u32, key: f64, aiFieldIndex: i32) -> u32 {
    let mut lo: i32 = 0;
    let mut hi: i32 = 0;
    let mut items: u32 = 0;
    let mut mid: i32 = 0;
    let mut it: u32 = 0;
    let mut i: i32 = 0;
    let mut p: u32 = 0;
    let mut f: f32 = 0.0;
    let mut __pc: u32 = 27;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    let __t2 = p;
    p = env.ptr_add(__t2, 4);
    let _ = __t2;
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (hi as i32)) { 11 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    return it;
    __pc = 4;
    }
    6 => {
    __pc = if ((key as f64) >= (env.fix::<f64>(it + 64) as f64)) { 5 } else { 4 };
    }
    7 => {
    __pc = if (((((f as f64) as f64) + (env.fix::<f64>(it + 64) as f64)) as f64) >= (key as f64)) { 6 } else { 2 };
    }
    8 => {
    f = env.fix::<f32>((it as u32) + ((aiFieldIndex as u32) * 4));
    __pc = 7;
    }
    9 => {
    __pc = 2;
    }
    10 => {
    __pc = if ((env.fix::<i32>(it + 84) as i32) == (2 as i32)) { 9 } else { 8 };
    }
    11 => {
    it = env.fix::<u32>(p);
    __pc = 10;
    }
    12 => {
    p = env.ptr_add(env.fix::<u32>(c + 48), (((i as i64)) * 4));
    __pc = 3;
    }
    13 => {
    return (0 as u32);
    __pc = 12;
    }
    14 => {
    __pc = if ((i as i32) >= (hi as i32)) { 13 } else { 12 };
    }
    15 => {
    i = lo;
    __pc = 14;
    }
    16 => {
    __pc = if ((((hi as i32) - (lo as i32)) as i32) > (2 as i32)) { 23 } else { 15 };
    }
    17 => {
    let __t3 = mid;
    hi = __t3;
    __pc = 16;
    }
    18 => {
    let __t4 = mid;
    lo = __t4;
    __pc = 16;
    }
    19 => {
    __pc = if ((key as f64) < (env.fix::<f64>(it + 64) as f64)) { 17 } else { 18 };
    }
    20 => {
    __pc = 15;
    }
    21 => {
    __pc = if ((env.fix::<i32>(it + 84) as i32) == (2 as i32)) { 20 } else { 19 };
    }
    22 => {
    it = env.fix::<u32>(items + ((mid as u32) * 4));
    __pc = 21;
    }
    23 => {
    mid = ((((hi as i32) + (lo as i32)) as i32) >> ((1) as u32));
    __pc = 22;
    }
    24 => {
    items = env.fix::<u32>(c + 48);
    __pc = 23;
    }
    25 => {
    __pc = if ((hi as i32) > (2 as i32)) { 24 } else { 15 };
    }
    26 => {
    hi = env.fix::<i32>(c + 52);
    __pc = 25;
    }
    27 => {
    lo = 0;
    __pc = 26;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
