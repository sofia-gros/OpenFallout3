pub fn g009527b0_m_Get_2(env: &mut Env, this_: u32, i: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 8) != PTR_NULL) { env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 8) + 68) + ((i as u32) * 4)) } else { (0 as u32) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g009527b0_m_FUN_009527b0_0(env: &mut Env, this_: u32) -> () {
    let mut h: u32 = 0;
    let mut count: u32 = 0;
    let mut node: u32 = 0;
    let mut object: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (count != 0) { 7 } else { 0 };
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((object != PTR_NULL) && (!(({ let __v = env.fix::<i32>(((object + 4) as u32)) - 1; env.set_fix::<i32>(((object + 4) as u32), __v); __v }) != 0))) { 2 } else { 1 };
    }
    4 => {
    object = env.fix::<u32>(node + 8);
    __pc = 3;
    }
    5 => {
    __pc = if (node != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    node = g009527b0_m_Get_2(env, this_, count);
    __pc = 5;
    }
    7 => {
    count = ((count) - 1);
    __pc = 6;
    }
    8 => {
    count = g009527b0_vdisp_3(env, (h + 20));
    __pc = 1;
    }
    9 => {
    __pc = if (h != PTR_NULL) { 8 } else { 0 };
    }
    10 => {
    h = env.fix::<u32>(this_ + 8);
    __pc = 9;
    }
    11 => {
    return;
    __pc = 10;
    }
    12 => {
    __pc = if (!(this_ != PTR_NULL)) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
}

pub fn g009527b0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g009527b0_vdisp_3(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
