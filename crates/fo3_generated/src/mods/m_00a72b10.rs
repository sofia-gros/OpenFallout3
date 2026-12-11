pub fn g00a72b10_fn_3(env: &mut Env, ar: u32, name: u32, data: u32, count: u32, capacity: u32, stride: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a72b10_m_FUN_00a72b10_0(env: &mut Env, this_: u32, ar: u32) -> () {
    let mut __pc: u32 = 8;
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
    __pc = if (!(((env.fix::<u32>(this_ + 56) as i64) & (2147483648 as i64)) != 0)) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (!(((env.fix::<u32>(this_ + 44) as i64) & (2147483648 as i64)) != 0)) { 4 } else { 3 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if (!(((env.fix::<u32>(this_ + 32) as i64) & (2147483648 as i64)) != 0)) { 6 } else { 5 };
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00a72b10_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a72b10_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32, a3: u32, a4: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a72b10_vdisp_4(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
