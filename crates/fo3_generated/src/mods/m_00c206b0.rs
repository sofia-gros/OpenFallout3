pub fn g00c206b0_fn_0(env: &mut Env, fTime: f32, pkData: u32) -> () {
    let mut pfRotationAngles: u32 = 0;
    let mut pfRotationSpeeds: u32 = 0;
    let mut us: u16 = 0;
    let mut pfAngle: u32 = 0;
    let mut fMoveElapsedTime: f32 = 0.0;
    let mut fAngleDifference: f32 = 0.0;
    let mut fMaxAngle: f32 = 0.0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t4 = us;
    us = ((__t4) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((us as u16) < (env.fix::<u16>(pkData + 80) as u16)) { 11 } else { 0 };
    }
    3 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(pfAngle, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if ((env.fix::<f32>(pfAngle) as f64) > (env.g::<f32>(14) as f64)) { 5 } else { 1 };
    }
    5 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(pfAngle) as f64), (env.g::<f32>(14) as f64)) as f32);
    env.set_fix::<f32>(pfAngle, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if ((fAngleDifference as f64) > (fMaxAngle as f64)) { 3 } else { 4 };
    }
    7 => {
    fMaxAngle = (env.x87_mul((10.0f32 as f64), (env.g::<f32>(13) as f64)) as f32);
    __pc = 6;
    }
    8 => {
    let __t3 = fAngleDifference;
    env.set_fix::<f32>(pfAngle, __t3);
    __pc = 7;
    }
    9 => {
    fAngleDifference = (env.x87_add((env.fix::<f32>(pfAngle) as f64), env.x87_mul((fMoveElapsedTime as f64), (env.fix::<f32>(pfRotationSpeeds + ((us as u32) * 4)) as f64))) as f32);
    __pc = 8;
    }
    10 => {
    fMoveElapsedTime = (env.x87_sub((fTime as f64), (env.fix::<f32>((env.fix::<u32>(pkData + 112) + ((us as u32) * 28)) + 20) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    pfAngle = (pfRotationAngles + ((us as u32) * 4));
    __pc = 10;
    }
    12 => {
    us = (0 as u16);
    __pc = 2;
    }
    13 => {
    pfRotationSpeeds = env.fix::<u32>(pkData + 116);
    __pc = 12;
    }
    14 => {
    __pc = if (pfRotationAngles != PTR_NULL) { 13 } else { 0 };
    }
    15 => {
    pfRotationAngles = env.fix::<u32>(pkData + 92);
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
