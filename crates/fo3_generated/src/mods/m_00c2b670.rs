pub fn g00c2b670_m_FUN_00c2b670_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut p: u32 = 0;
    let mut f: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>(f, __t1);
    __pc = 0;
    }
    2 => {
    f = (env.ptr_add((p as u32), (72 as i64)) as u32);
    __pc = 1;
    }
    3 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (60 as i64)) as u32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
