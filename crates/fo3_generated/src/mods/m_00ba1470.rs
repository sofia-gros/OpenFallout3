pub fn g00ba1470_m_FUN_00bbdaf0_1(env: &mut Env, this_: u32, a: f32, b: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64((b as f64)) as i32);
    env.set_fix::<i32>(this_ + 64, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_to_i64((a as f64)) as i32);
    env.set_fix::<i32>(this_ + 68, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00ba1470_m_FUN_00ba1470_0(env: &mut Env, this_: u32, a: f32, b: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
