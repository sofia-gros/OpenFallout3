pub fn g00513840_fn_0(env: &mut Env, unused: u32, object: u32, param: u32, out: u32) -> bool {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = 1.0f64;
    env.set_fix::<f64>(out, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if ((object != PTR_NULL) && (env.fix::<u32>((env.ptr_add((env.gptr(19) as u32), (1432 as i64)) as u32)) == object)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = 0.0f64;
    env.set_fix::<f64>(out, __t2);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
