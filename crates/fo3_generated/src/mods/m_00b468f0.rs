pub fn g00b468f0_m_FUN_00b468f0_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<i32>((env.ptr_add(env.fix::<u32>(this_ + 44), (228 as i64)) as u32)) as f32);
    env.set_fix::<f32>(out, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
