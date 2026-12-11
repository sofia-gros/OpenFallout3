pub fn g00cde9f0_fn_0(env: &mut Env, self_: u32, arg1: i32, v: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<f32>((env.ptr_add((self_ as u32), (248 as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
