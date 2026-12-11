pub fn g00c29d50_m_FUN_00c29d50_0(env: &mut Env, this_: u32, pOut: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i8>((((env.fix::<i32>((env.ptr_add((this_ as u32), (60 as i64)) as u32)) as i32) + (20 as i32)) as u32));
    env.set_fix::<i8>(pOut, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
