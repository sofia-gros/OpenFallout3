pub fn g0091ef40_m_FUN_0091ef40_0(env: &mut Env, this_: u32, apCollector: u32) -> () {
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
    __pc = if ((((env.fix::<i32>((this_ + 128) + 8) as i64) & (2147483648 as i64)) as i64) == (0 as i64)) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((((env.fix::<i32>((this_ + 152) + 8) as i64) & (2147483648 as i64)) as i64) == (0 as i64)) { 3 } else { 2 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if ((((env.fix::<i32>((this_ + 140) + 8) as i64) & (2147483648 as i64)) as i64) == (0 as i64)) { 5 } else { 4 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if ((((env.fix::<i32>((this_ + 116) + 8) as i64) & (2147483648 as i64)) as i64) == (0 as i64)) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g0091ef40_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32, a3: i32, a4: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
