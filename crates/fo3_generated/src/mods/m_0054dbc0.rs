pub fn g0054dbc0_m_FUN_0054dbc0_0(env: &mut Env, this_: u32, arg: i32) -> i32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_to_i64((value as f64)) as i32);
    __pc = 0;
    }
    2 => {
    value = (((g0054dbc0_vdisp_1(env, this_, arg) as f64)).floor() as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0054dbc0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> f32 {
    let __v = env.fix::<u32>(obj);

    0.0
}
