pub fn g00a05790_m_SetEntryValue_0(env: &mut Env, this_: u32, key: i32, value: i32) -> i32 {
    let mut i: i32 = 0;
    let mut v: u32 = 0;
    let mut old: u32 = 0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 11;
    }
    2 => {
    return 0;
    __pc = 0;
    }
    3 => {
    let __t1 = value;
    env.set_fix::<i32>((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 4, __t1);
    __pc = 2;
    }
    4 => {
    let __t2: u32 = old;
    if __t2 != PTR_NULL {
    g00a05790_vdisp_1(env, __t2);
    }
    let _ = ();
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i16>(old + 6) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    let __t3 = env.fix::<i16>(old + 6);
    env.set_fix::<i16>(old + 6, ((__t3) - 1));
    __pc = 5;
    }
    7 => {
    __pc = if ((old != PTR_NULL) && ((env.fix::<u16>(old + 4) as i32) != (0 as i32))) { 6 } else { 3 };
    }
    8 => {
    old = (env.fix::<i32>((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 4) as u32);
    __pc = 7;
    }
    9 => {
    let __t4 = env.fix::<i16>(v + 6);
    env.set_fix::<i16>(v + 6, ((__t4) + 1));
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<u16>(v + 4) as i32) != (0 as i32)) { 9 } else { 8 };
    }
    11 => {
    v = (value as u32);
    __pc = 10;
    }
    12 => {
    return 1;
    __pc = 1;
    }
    13 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 4) as i32)) { 16 } else { 12 };
    }
    14 => {
    i = ((i) + 1);
    __pc = 13;
    }
    15 => {
    __pc = 1;
    }
    16 => {
    __pc = if (((env.fix::<i32>((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 0) as i32) == (key as i32)) || ((env.fix::<i32>((env.fix::<u32>(this_ + 0) + ((i as u32) * 12)) + 4) as i32) == (key as i32))) { 15 } else { 14 };
    }
    17 => {
    __pc = if ((env.fix::<i32>(this_ + 4) as i32) > (0 as i32)) { 16 } else { 12 };
    }
    18 => {
    i = 0;
    __pc = 17;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00a05790_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
