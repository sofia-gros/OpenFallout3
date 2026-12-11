pub fn g00e2baa0_fn_0(env: &mut Env, out: u32, src: u32, flag: i32) -> u32 {
    let mut iSrc30: i32 = 0;
    let mut iSrc24: i32 = 0;
    let mut v: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = (if ((v as i32) != (0 as i32)) { ((v as i32) + (16 as i32)) } else { 0 });
    env.set_fix::<i32>(out + 84, __t1);
    __pc = 1;
    }
    3 => {
    v = (((if ((env.fix::<i8>(src + 32) as i32) != (0 as i32)) { (-1) } else { 0 }) as i32) & (flag as i32));
    __pc = 2;
    }
    4 => {
    let __t2 = iSrc24;
    env.set_fix::<i32>(out + 80, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (src as i32);
    env.set_fix::<i32>((out + 28), __t3);
    __pc = 4;
    }
    6 => {
    iSrc24 = env.fix::<i32>(src + 36);
    __pc = 5;
    }
    7 => {
    let __t4 = iSrc30;
    env.set_fix::<i32>(out + 40, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = (src as i32);
    env.set_fix::<i32>((out + 32), __t5);
    __pc = 7;
    }
    9 => {
    iSrc30 = env.fix::<i32>(src + 48);
    __pc = 8;
    }
    10 => {
    let __t6 = env.fix::<i32>((src + 48));
    env.set_fix::<i32>((out + 36), __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = (0 as u8);
    env.set_fix::<u8>(out + 24, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = 1.0f32;
    env.set_fix::<f32>(out + 20, __t8);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
