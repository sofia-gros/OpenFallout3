pub fn g009877d0_m_FUN_009877d0_0(env: &mut Env, this_: u32, stream: u32) -> () {
    let mut __pc: u32 = 5;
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
    __pc = if ((((env.fix::<i32>(this_ + 40) as i64) & (2147483648 as i64)) as i64) == (0 as i64)) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g009877d0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009877d0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32, a3: i32, a4: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009877d0_vdisp_3(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
