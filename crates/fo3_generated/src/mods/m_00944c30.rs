pub fn g00944c30_fn_1(env: &mut Env, d: u32, p: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(p + 12);
    env.set_fix::<f32>(d + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(p + 8);
    env.set_fix::<f32>(d + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(p + 4);
    env.set_fix::<f32>(d + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(p + 0);
    env.set_fix::<f32>(d + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00944c30_m_FUN_00944c30_0(env: &mut Env, this_: u32, out: u32, list: u32, idx: i32) -> () {
    let mut dst: u32 = 0;
    let mut i: i32 = 0;
    let mut name: u32 = 0;
    let mut found: bool = false;
    let mut n: u32 = 0;
    let mut j: u32 = 0;
    let mut src: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(list + 16) as i32)) { 18 } else { 0 };
    }
    3 => {
    dst = env.ptr_add(dst, 48);
    __pc = 1;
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
    7 => {
    src = (env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 20) + ((idx as u32) * 4)) + 4) + ((((j as u32) - (1 as u32)) as u32) * 48));
    __pc = 6;
    }
    8 => {
    __pc = if found { 7 } else { 3 };
    }
    9 => {
    j = ((j) + 1);
    __pc = 10;
    }
    10 => {
    __pc = if ((j as u32) < (n as u32)) { 14 } else { 8 };
    }
    11 => {
    let __t1 = true;
    found = __t1;
    __pc = 9;
    }
    12 => {
    __pc = if ((({ let __a = name; let __b = env.fix::<u32>(env.fix::<u32>(this_ + 12) + ((j as u32) * 4)); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32)) { 11 } else { 9 };
    }
    13 => {
    __pc = 8;
    }
    14 => {
    __pc = if found { 13 } else { 12 };
    }
    15 => {
    j = (0 as u32);
    __pc = 10;
    }
    16 => {
    n = (env.fix::<i32>(this_ + 8) as u32);
    __pc = 15;
    }
    17 => {
    found = false;
    __pc = 16;
    }
    18 => {
    name = env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(list + 12) + ((i as u32) * 4)) + 0);
    __pc = 17;
    }
    19 => {
    i = 0;
    __pc = 2;
    }
    20 => {
    dst = out;
    __pc = 19;
    }
    _ => { break; }
    }
    }
}
