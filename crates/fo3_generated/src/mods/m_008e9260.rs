pub fn g008e9260_m_FUN_008e9260_0(env: &mut Env, this_: u32, x: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((x as f64) * (env.g::<f64>(52) as f64)) as f32);
    env.set_fix::<f32>(this_ + 972, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1;
    env.set_fix::<i32>(this_ + 848, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
