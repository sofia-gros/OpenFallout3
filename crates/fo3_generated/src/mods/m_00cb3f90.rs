pub fn g00cb3f90_m_S_00cb3f90_Bool_1(env: &mut Env, this_: u32, b: bool) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<bool>(this_ + 0, b);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00cb3f90_fn_0(env: &mut Env, pObjA: u32, pObjB: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return { let __ctor_tmp_2: u32 = env.alloc(1); g00cb3f90_m_S_00cb3f90_Bool_1(env, __ctor_tmp_2, (((env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(pObjA + 72) + 0) + 192) as u32) as u32) < ((env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(pObjB + 72) + 0) + 192) as u32) as u32))); __ctor_tmp_2 };
    __pc = 0;
    }
    2 => {
    return { let __ctor_tmp_3: u32 = env.alloc(1); g00cb3f90_m_S_00cb3f90_Bool_1(env, __ctor_tmp_3, true); __ctor_tmp_3 };
    __pc = 1;
    }
    3 => {
    __pc = if (!(pObjA != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    return { let __ctor_tmp_4: u32 = env.alloc(1); g00cb3f90_m_S_00cb3f90_Bool_1(env, __ctor_tmp_4, false); __ctor_tmp_4 };
    __pc = 3;
    }
    5 => {
    __pc = if (!(pObjB != PTR_NULL)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
