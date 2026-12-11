pub fn g00575540_m_Clear_1(env: &mut Env, this_: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((({ let __v = env.fix::<i32>(((old + 4) as u32)) - 1; env.set_fix::<i32>(((old + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    old = (env.fix::<u32>(this_ + 0) as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00575540_m_FUN_00575540_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = true;
    env.set_fix::<bool>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00575540_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
