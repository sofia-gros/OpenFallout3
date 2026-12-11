pub fn g00cb8fe0_fn_0(env: &mut Env, self_: u32, arg1: i32, a: i32, b: bool) -> () {
    let mut p: u32 = 0;
    let mut f: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((f + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>((f + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>((f + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>((f + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (f != PTR_NULL) { 4 } else { 0 };
    }
    6 => {
    f = env.fix::<u32>((env.ptr_add((p as u32), (28 as i64)) as u32));
    __pc = 5;
    }
    7 => {
    __pc = if (p != PTR_NULL) { 6 } else { 0 };
    }
    8 => {
    p = env.fix::<u32>((env.ptr_add((a as u32), (40 as i64)) as u32));
    __pc = 7;
    }
    9 => {
    __pc = if (a != 0) { 8 } else { 0 };
    }
    10 => {
    let __t5 = (((!b)) as i8);
    env.set_fix::<i8>((self_ + ((182 as u32) * 1)), __t5);
    __pc = 9;
    }
    11 => {
    let __t6 = ((b) as i8);
    env.set_fix::<i8>((self_ + ((162 as u32) * 1)), __t6);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
