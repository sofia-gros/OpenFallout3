pub fn g0047b250_m_FUN_0047b250_0(env: &mut Env, this_: u32, row: u32, column: u32, value: u32) -> () {
    let mut stride: u32 = 0;
    let mut cell: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    return;
    __pc = 1;
    }
    3 => {
    let __t1 = value;
    env.set_fix::<u32>(cell, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (0 as u32);
    cell = __t2;
    __pc = 3;
    }
    5 => {
    let __t3 = (env.fix::<u32>(this_ + 16) + ((((((stride as u32) * (row as u32)) as u32) + (column as u32)) as u32) * 4));
    cell = __t3;
    __pc = 3;
    }
    6 => {
    __pc = if (((row as u32) >= (stride as u32)) || ((column as u32) >= (stride as u32))) { 4 } else { 5 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    stride = env.fix::<u32>(this_ + 12);
    __pc = 7;
    }
    9 => {
    __pc = if (value != 0) { 8 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g0047b250_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
