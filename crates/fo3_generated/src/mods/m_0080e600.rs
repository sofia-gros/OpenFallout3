pub fn g0080e600_m_InitFromParams_0(env: &mut Env, this_: u32, afValue: f32, paiParams: u32) -> u32 {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = afValue;
    env.set_fix::<f32>(((this_ as u32) + ((4 as u32) * 4)), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<i32>(paiParams + ((2 as u32) * 4));
    env.set_fix::<i32>(((this_ as u32) + ((3 as u32) * 4)), __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<i32>(paiParams + ((1 as u32) * 4));
    env.set_fix::<i32>(((this_ as u32) + ((2 as u32) * 4)), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<i32>(paiParams + ((0 as u32) * 4));
    env.set_fix::<i32>(((this_ as u32) + ((1 as u32) * 4)), __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (env.obj_base(0, 4) as i32);
    env.set_fix::<i32>((this_ as u32), __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
