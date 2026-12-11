pub fn g008f9be0_m_GetColl_3(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 8) != PTR_NULL) { (env.fix::<u32>(this_ + 8) + 16) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008f9be0_fn_2(env: &mut Env, o: u32, v: u32) -> () {
    let mut c: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<u32>(c + 28, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (c != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    c = (if (o != PTR_NULL) { g008f9be0_m_GetColl_3(env, o) } else { (0 as u32) });
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g008f9be0_fn_4(env: &mut Env, o: u32) -> u32 {
    let mut c: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (c != PTR_NULL) { env.fix::<u32>(c + 28) } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    c = (if (o != PTR_NULL) { g008f9be0_m_GetColl_3(env, o) } else { (0 as u32) });
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008f9be0_m_FUN_008f9be0_0(env: &mut Env, this_: u32, flag: i8) -> () {
    let mut f: u32 = 0;
    let mut n: u32 = 0;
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
    __pc = 1;
    }
    3 => {
    let __t1 = ((f as u32) | (16384 as u32));
    n = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = ((f as u32) & ((!16384 as u32) as u32));
    n = __t2;
    __pc = 2;
    }
    5 => {
    __pc = if ((flag as i32) == (0 as i32)) { 3 } else { 4 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    f = g008f9be0_fn_4(env, this_);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g008f9be0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
