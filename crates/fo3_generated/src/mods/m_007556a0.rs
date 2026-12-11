pub fn g007556a0_m_FUN_007556a0_0(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_div((1.0f32 as f64), (env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 276) + 8) + 308) as f64)) as f32);
    env.set_fix::<f32>(this_ + 468, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 468, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if ((((env.fix::<u32>(this_ + 276) != PTR_NULL) && (env.fix::<i32>(this_ + 280) != 0)) && (((env.fix::<u8>(env.fix::<u32>(env.fix::<u32>(this_ + 276) + 8) + 256) as i32) & (2 as i32)) != 0)) && b) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
