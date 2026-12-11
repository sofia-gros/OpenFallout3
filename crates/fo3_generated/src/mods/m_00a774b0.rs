pub fn g00a774b0_fn_3(env: &mut Env, collector: u32, name: u32, type_: i32, array: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (!(((env.fix::<i32>(array + 8) as i64) & (2147483648 as i64)) != 0)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a774b0_m_FUN_00a774b0_0(env: &mut Env, this_: u32, collector: u32) -> () {
    let mut __pc: u32 = 6;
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
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00a774b0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a774b0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a774b0_vdisp_4(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32, a3: i32, a4: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a774b0_vdisp_5(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
