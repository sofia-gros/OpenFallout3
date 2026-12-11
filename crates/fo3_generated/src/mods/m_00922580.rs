pub fn g00922580_m_UpdateBoundsFromElements_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut a: f32 = 0.0;
    let mut b: f32 = 0.0;
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut c: f32 = 0.0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 52) as f64), (a as f64)) as f32);
    env.set_fix::<f32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 52) as f64), (b as f64)) as f32);
    env.set_fix::<f32>(this_ + 28, __t2);
    __pc = 1;
    }
    3 => {
    let __t6 = i;
    i = ((__t6) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 16) as i32)) { 13 } else { 2 };
    }
    5 => {
    let __t5 = j;
    j = ((__t5) + 1);
    __pc = 6;
    }
    6 => {
    __pc = if ((j as i32) < (env.fix::<i32>(this_ + 20) as i32)) { 12 } else { 3 };
    }
    7 => {
    p = env.ptr_add(p, 12);
    __pc = 5;
    }
    8 => {
    let __t3 = c;
    b = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if (!((b as f64) > (c as f64))) { 8 } else { 7 };
    }
    10 => {
    let __t4 = c;
    a = __t4;
    __pc = 9;
    }
    11 => {
    __pc = if (!((a as f64) < (c as f64))) { 10 } else { 9 };
    }
    12 => {
    c = env.fix::<f32>(p + 8);
    __pc = 11;
    }
    13 => {
    j = 0;
    __pc = 6;
    }
    14 => {
    i = 0;
    __pc = 4;
    }
    15 => {
    b = env.fix::<f32>(p + 8);
    __pc = 14;
    }
    16 => {
    a = env.fix::<f32>(p + 8);
    __pc = 15;
    }
    17 => {
    __pc = if (p != PTR_NULL) { 16 } else { 0 };
    }
    18 => {
    p = env.fix::<u32>(this_ + 48);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
