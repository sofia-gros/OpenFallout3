pub fn g00e29380_fn_1(env: &mut Env, mut a: u32, b: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = { let __t: u32 = env.alloc(16); env.set_fix::<f32>(__t + 0, ({ let __x = env.fix::<f32>(a + 0); let __y = env.fix::<f32>(b + 0); __x - __y }));env.set_fix::<f32>(__t + 4, ({ let __x = env.fix::<f32>(a + 4); let __y = env.fix::<f32>(b + 4); __x - __y }));env.set_fix::<f32>(__t + 8, ({ let __x = env.fix::<f32>(a + 8); let __y = env.fix::<f32>(b + 8); __x - __y }));env.set_fix::<f32>(__t + 12, ({ let __x = env.fix::<f32>(a + 12); let __y = env.fix::<f32>(b + 12); __x - __y })); __t };
    a = __t1;
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00e29380_fn_2(env: &mut Env, d: u32, s: u32) -> () {
    let mut __pc: u32 = 3;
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
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00e29380_fn_0(env: &mut Env, destination: u32, source: u32) -> () {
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
    __pc = 1;
    }
    3 => {
    __pc = 2;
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
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
