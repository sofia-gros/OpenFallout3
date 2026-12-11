pub fn g00e44280_m_InitializeDefaults_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 10;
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
    let __t1 = 2000.0f32;
    env.set_fix::<f32>(this_ + 44, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 32, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 36, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>(this_ + 40, __t4);
    __pc = 2;
    }
    4 => {
    let __t5 = 1.0f32;
    env.set_fix::<f32>(this_ + 24, __t5);
    let __t6 = __t5;
    env.set_fix::<f32>(this_ + 28, __t6);
    __pc = 3;
    }
    5 => {
    let __t7 = env.g::<f32>(9);
    env.set_fix::<f32>(this_ + 20, __t7);
    __pc = 4;
    }
    6 => {
    let __t8 = env.g::<f32>(8);
    env.set_fix::<f32>(this_ + 16, __t8);
    __pc = 5;
    }
    7 => {
    let __t9 = env.obj_base(10, 4);
    env.set_fix::<u32>(this_ + 0, __t9);
    __pc = 6;
    }
    8 => {
    let __t10 = (1 as u16);
    env.set_fix::<u16>((env.ptr_add((this_ as u32), (6 as i64)) as u32), __t10);
    __pc = 7;
    }
    9 => {
    let __t11 = env.g::<f32>(7);
    env.set_fix::<f32>(this_ + 12, __t11);
    __pc = 8;
    }
    10 => {
    let __t12 = 1000.0f32;
    env.set_fix::<f32>(this_ + 8, __t12);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
