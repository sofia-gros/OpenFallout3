pub fn g008d5b70_fn_0(env: &mut Env, p: u32) -> () {
    let mut a: u32 = 0;
    let mut b: u32 = 0;
    let mut c: u32 = 0;
    let mut flag: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((c == 0) || ((flag as i32) == (7 as i32))) { 1 } else { 0 };
    }
    3 => {
    let __t1 = (env.fix::<u8>(c + 216) as i32);
    flag = __t1;
    __pc = 2;
    }
    4 => {
    __pc = if (c != 0) { 3 } else { 2 };
    }
    5 => {
    flag = 0;
    __pc = 4;
    }
    6 => {
    c = env.fix::<u32>(b + 8);
    __pc = 5;
    }
    7 => {
    __pc = if (b != 0) { 6 } else { 0 };
    }
    8 => {
    b = g008d5b70_vdisp_2(env, a);
    __pc = 7;
    }
    9 => {
    __pc = if (a != 0) { 8 } else { 0 };
    }
    10 => {
    a = env.fix::<u32>(p + 16);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g008d5b70_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g008d5b70_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
