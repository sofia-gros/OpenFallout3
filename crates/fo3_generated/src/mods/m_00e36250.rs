pub fn g00e36250_m_FUN_00e36250_0(env: &mut Env, this_: u32, iWheel: i32, pHits: u32) -> u32 {
    let mut numHits: i32 = 0;
    let mut nearest: u32 = 0;
    let mut i: i32 = 0;
    let mut rHit: u32 = 0;
    let mut pHitObj: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return nearest;
    __pc = 0;
    }
    2 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (numHits as i32)) { 8 } else { 1 };
    }
    4 => {
    let __t1 = pHitObj;
    nearest = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if ((!(nearest != PTR_NULL)) || ((env.fix::<f32>(pHitObj + 28) as f64) < (env.fix::<f32>(nearest + 28) as f64))) { 4 } else { 2 };
    }
    6 => {
    pHitObj = env.fix::<u32>(rHit + 40);
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<i32>(rHit + 48) != 0) { 6 } else { 2 };
    }
    8 => {
    rHit = (pHits + ((i as u32) * 64));
    __pc = 7;
    }
    9 => {
    i = 0;
    __pc = 3;
    }
    10 => {
    nearest = (0 as u32);
    __pc = 9;
    }
    11 => {
    numHits = g00e36250_vdisp_1(env, this_, iWheel);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00e36250_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
