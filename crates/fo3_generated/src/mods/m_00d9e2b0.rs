pub fn g00d9e2b0_m_S_00d9e2b0_Bool_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((b) as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00d9e2b0_m_Equals_0(env: &mut Env, this_: u32, other: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00d9e2b0_m_S_00d9e2b0_Bool_1(env, __ctor_tmp_2, ((((env.fix::<i32>(other + 0) as i32) == (env.fix::<i32>(this_ + 0) as i32)) && ((env.fix::<i32>(other + 4) as i32) == (env.fix::<i32>(this_ + 4) as i32))) && ((env.fix::<i32>(other + 8) as i32) == (env.fix::<i32>(this_ + 8) as i32)))); __ctor_tmp_2 };
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
