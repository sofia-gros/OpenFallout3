pub fn g00639990_m_FUN_00639990_0(env: &mut Env, this_: u32, mut state: i32, arg: i32) -> () {
    let mut v: i32 = 0;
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
    return;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((v as i32) < (0 as i32)) { 3 } else { 1 };
    }
    5 => {
    state = ((state) - 1);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    v = (env.x87_to_i64((env.fix::<f32>((env.gptr(1) as u32) + 68) as f64)) as i32);
    __pc = 6;
    }
    8 => {
    __pc = if (((state as i32) == (1 as i32)) || ((state as i32) == (6 as i32))) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00639990_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
