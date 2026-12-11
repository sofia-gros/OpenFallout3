pub fn g00b392b0_m_SetEntry_0(env: &mut Env, this_: u32, iIndex: i32, fX: f32, fY: f32, fZ: f32, fAngleDifference: f32, fScale: f32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((fAngleDifference as f64)).sin() as f32);
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 20, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((fAngleDifference as f64)).cos() as f32);
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 16, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = fScale;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = fZ;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = fY;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = fX;
    env.set_fix::<f32>((env.fix::<u32>(this_ + 100) + ((iIndex as u32) * 32)) + 0, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
