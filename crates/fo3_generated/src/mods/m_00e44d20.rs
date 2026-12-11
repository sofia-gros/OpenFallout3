pub fn g00e44d20_m_FUN_00e44d20_0(env: &mut Env, this_: u32, value: f32) -> () {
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
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 20) as f64), (value as f64)) as f32);
    env.set_fix::<f32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u8>(this_ + 12) as i32) & (1 as i32)) as i32) == (0 as i32)) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00e44d20_vdisp_1(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
