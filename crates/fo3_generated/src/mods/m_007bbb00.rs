pub fn g007bbb00_m_FUN_007bbb00_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut amount: f32 = 0.0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 128) as f64), (amount as f64)) as f32);
    env.set_fix::<f32>(this_ + 128, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    amount = env.g::<f32>(7);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g007bbb00_vdisp_1(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
