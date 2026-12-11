pub fn g008d3f20_m_FUN_008d3f20_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut i: i32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 116) as i32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((item != 0) && ((value as f64) != (0.0f32 as f64))) { 3 } else { 1 };
    }
    5 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 112) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(this_ + 8) == 0) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g008d3f20_vdisp_1(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
