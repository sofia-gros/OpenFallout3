pub fn g0085b630_fn_0(env: &mut Env) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.g::<i8>(7) != 0) { (env.obj_base(7, 1) as i32) } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
