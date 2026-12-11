pub fn g00a6e1f0_m_SetFromEulerAngles_0(env: &mut Env, this_: u32, mut afXAngle: f32, mut afYAngle: f32, mut afZAngle: f32) -> () {
    let mut cx: f32 = 0.0;
    let mut cy: f32 = 0.0;
    let mut cz: f32 = 0.0;
    let mut sx: f32 = 0.0;
    let mut sy: f32 = 0.0;
    let mut sz: f32 = 0.0;
    let mut cycz: f32 = 0.0;
    let mut sysz: f32 = 0.0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub(env.x87_mul(env.x87_mul((cx as f64), (cy as f64)), (sz as f64)), env.x87_mul(env.x87_mul((sx as f64), (sy as f64)), (cz as f64))) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_mul(env.x87_mul((cx as f64), (sy as f64)), (cz as f64)), env.x87_mul(env.x87_mul((sx as f64), (cy as f64)), (sz as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub(env.x87_mul((sx as f64), (cycz as f64)), env.x87_mul((cx as f64), (sysz as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_mul((cx as f64), (cycz as f64)), env.x87_mul((sx as f64), (sysz as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    sysz = (env.x87_mul((sy as f64), (sz as f64)) as f32);
    __pc = 4;
    }
    6 => {
    cycz = (env.x87_mul((cy as f64), (cz as f64)) as f32);
    __pc = 5;
    }
    7 => {
    sz = (((afZAngle as f64)).sin() as f32);
    __pc = 6;
    }
    8 => {
    sy = (((afYAngle as f64)).sin() as f32);
    __pc = 7;
    }
    9 => {
    sx = (((afXAngle as f64)).sin() as f32);
    __pc = 8;
    }
    10 => {
    cz = (((afZAngle as f64)).cos() as f32);
    __pc = 9;
    }
    11 => {
    let __t5 = ((((-(afZAngle as f64)) as f64) * (0.5f64 as f64)) as f32);
    afZAngle = __t5;
    __pc = 10;
    }
    12 => {
    cy = (((afYAngle as f64)).cos() as f32);
    __pc = 11;
    }
    13 => {
    let __t6 = (((afYAngle as f64) * (0.5f64 as f64)) as f32);
    afYAngle = __t6;
    __pc = 12;
    }
    14 => {
    cx = (((afXAngle as f64)).cos() as f32);
    __pc = 13;
    }
    15 => {
    let __t7 = ((((-(afXAngle as f64)) as f64) * (0.5f64 as f64)) as f32);
    afXAngle = __t7;
    __pc = 14;
    }
    _ => { break; }
    }
    }
}
