pub fn g00c2b470_m_FUN_00c2b470_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fValue;
    env.set_fix::<f32>((((env.fix::<i32>((env.ptr_add(this_, (((60 as i64)) * 64)) as u32)) as i32) + (44 as i32)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
