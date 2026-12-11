pub fn g00bb36b0_m_FUN_00bb36b0_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (128 as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
