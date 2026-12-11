pub fn g00da4960_fn_0(env: &mut Env, savedValue: i32, out: u32, obj: u32, value: i32) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = savedValue;
    env.set_fix::<i32>(out + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = result;
    env.set_fix::<i32>(out + 0, __t2);
    __pc = 2;
    }
    4 => {
    result = g00da4960_vdisp_1(env, obj, savedValue, value);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00da4960_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
