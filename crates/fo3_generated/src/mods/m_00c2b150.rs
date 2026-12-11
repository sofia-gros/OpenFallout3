pub fn g00c2b150_m_FUN_00c2b150_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(((env.fix::<i32>((env.ptr_add((this_ as u32), (60 as i64)) as u32)) as u32) + ((7 as u32) * 4)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
