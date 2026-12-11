pub fn g00575370_m_INISettingCollection_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 272, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 268, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as i8);
    env.set_fix::<i8>(((this_ + 4) + ((0 as u32) * 1)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 264, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00575370_m_Setting_3(env: &mut Env, this_: u32, n: u32, v: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64((v as f64)) as u32);
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = n;
    env.set_fix::<u32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00575370_m_FUN_00575370_0(env: &mut Env, this_: u32, name: u32, value: f32) -> () {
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
    let __t1: u32 = env.alloc(276);
    g00575370_m_INISettingCollection_2(env, __t1);
    let __t2 = __t1;
    env.set_gptr(115, __t2);
    __pc = 1;
    }
    3 => {
    g00575370_m_Setting_3(env, this_, name, value);
    __pc = if (!(env.gptr(115) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g00575370_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
