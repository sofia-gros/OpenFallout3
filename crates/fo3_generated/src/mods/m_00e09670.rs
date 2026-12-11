pub fn g00e09670_m_FUN_00e09670_0(env: &mut Env, this_: u32, apItem: u32) -> () {
    let mut fPriority: f32 = 0.0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(this_ + 0);
    env.set_fix::<i32>(this_ + 0, ((__t1) + 1));
    __pc = 0;
    }
    2 => {
    let __t2 = apItem;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((((i as i32) + (1 as i32)) as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t4 = i;
    i = ((__t4) - 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) >= (0 as i32)) { 7 } else { 2 };
    }
    5 => {
    let __t3 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    env.set_fix::<u32>((env.fix::<u32>(this_ + 8) + ((((i as i32) + (1 as i32)) as u32) * 4)), __t3);
    __pc = 3;
    }
    6 => {
    __pc = 2;
    }
    7 => {
    __pc = if ((!(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4)) != PTR_NULL)) || (!((env.fix::<f32>(env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4)) + 12) as f64) < (fPriority as f64)))) { 6 } else { 5 };
    }
    8 => {
    let __t5 = ((env.fix::<i32>(this_ + 0) as i32) - (1 as i32));
    i = __t5;
    __pc = 4;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    fPriority = env.fix::<f32>(apItem + 12);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
