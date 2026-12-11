pub fn g00944490_fn_0(env: &mut Env, val: u32, apIslandA: u32, apIslandB: u32) -> u32 {
    let mut less: bool = false;
    let mut p: u32 = 0;
    let mut n: i32 = 0;
    let mut found: bool = false;
    let mut i: i32 = 0;
    let mut v: i32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (((if found { true } else { false }) as bool) ^ ((if less { true } else { false }) as bool)) { apIslandB } else { apIslandA });
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (n as i32)) { 7 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t1 = true;
    found = __t1;
    __pc = 4;
    }
    6 => {
    __pc = if (((v as u32) <= (val as u32)) && ((val as u32) < (((v as i32) + (512 as i32)) as u32))) { 5 } else { 2 };
    }
    7 => {
    v = env.fix::<i32>(env.fix::<u32>(p + 92) + ((i as u32) * 4));
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 3;
    }
    9 => {
    found = false;
    __pc = 8;
    }
    10 => {
    n = env.fix::<i32>(p + 96);
    __pc = 9;
    }
    11 => {
    p = (if less { apIslandA } else { apIslandB });
    __pc = 10;
    }
    12 => {
    less = ((env.fix::<i32>(apIslandA + 96) as i32) <= (env.fix::<i32>(apIslandB + 96) as i32));
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
