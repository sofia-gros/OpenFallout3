pub fn g00c9abc0_m_FUN_00c9abc0_0(env: &mut Env, this_: u32, param2: i32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return;
    __pc = 0;
    }
    2 => {
    let __t1 = ((-(1.0f32 as f64)) as f32);
    env.set_fix::<f32>(this_ + 84, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 80, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(this_ + 84);
    env.set_fix::<f32>((((param2 as i32) + (28 as i32)) as u32), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(this_ + 80);
    env.set_fix::<f32>((((param2 as i32) + (24 as i32)) as u32), __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (((((env.fix::<u8>(this_ + 9) as i32) & (1 as i32)) as i32) != (0 as i32)) && ((env.fix::<f32>(this_ + 80) as f64) >= (0.0f32 as f64))) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
}
