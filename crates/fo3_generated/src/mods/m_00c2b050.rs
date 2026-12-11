pub fn g00c2b050_m_FUN_00c2b050_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((fValue as f64), (fValue as f64)) as f32);
    env.set_fix::<f32>((p + ((11 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = fValue;
    env.set_fix::<f32>((p + ((10 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    p = env.fix::<u32>((env.ptr_add(this_, (60 as i64)) as u32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
