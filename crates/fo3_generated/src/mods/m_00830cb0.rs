pub fn g00830cb0_fn_0(env: &mut Env, pfA: u32, pfB: u32, auiCount: u32) -> i32 {
    let mut i: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (auiCount as u32)) { 7 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<f32>(pfA + ((i as u32) * 4)) as f64) > (env.fix::<f32>(pfB + ((i as u32) * 4)) as f64)) { 4 } else { 2 };
    }
    6 => {
    return (-1);
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>(pfA + ((i as u32) * 4)) as f64) < (env.fix::<f32>(pfB + ((i as u32) * 4)) as f64)) { 6 } else { 5 };
    }
    8 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
