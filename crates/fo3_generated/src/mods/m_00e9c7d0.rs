pub fn g00e9c7d0_fn_0(env: &mut Env, afValue: f32, apComponents: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.obj_base(0, 4);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i32>(apComponents + ((2 as u32) * 4));
    env.set_g::<i32>(3, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(apComponents + ((1 as u32) * 4));
    env.set_g::<i32>(2, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(apComponents + ((0 as u32) * 4));
    env.set_g::<i32>(1, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = afValue;
    env.set_g::<f32>(4, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
