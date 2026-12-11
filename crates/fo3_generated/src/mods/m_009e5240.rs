pub fn g009e5240_fn_0(env: &mut Env, self_: u32, arg1: i32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>((env.ptr_add(self_, (20 as i64)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
