pub fn g00eae720_m_FUN_00eae720_0(env: &mut Env, this_: u32, a: f32, b: f32, c: f32, d: i32) -> () {
    let mut fDefault: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fDefault;
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_fix::<f32>(this_ + 16, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_div((1.0f32 as f64), (b as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = b;
    env.set_fix::<f32>(this_ + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = a;
    env.set_fix::<f32>(this_ + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = 0;
    env.set_fix::<i32>((this_ + 24), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = d;
    env.set_fix::<i32>((this_ + 20), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = fDefault;
    env.set_fix::<f32>(this_ + 52, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = fDefault;
    env.set_fix::<f32>(this_ + 48, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = fDefault;
    env.set_fix::<f32>(this_ + 44, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = fDefault;
    env.set_fix::<f32>(this_ + 40, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = fDefault;
    env.set_fix::<f32>(this_ + 36, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = fDefault;
    env.set_fix::<f32>((this_ + 32), __t13);
    __pc = 12;
    }
    14 => {
    fDefault = env.g::<f32>(0);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
