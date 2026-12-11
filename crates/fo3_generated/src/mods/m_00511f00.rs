pub fn g00511f00_fn_0(env: &mut Env, a1: u32, a2: u32, a3: u32, result: u32) -> bool {
    let mut __pc: u32 = 5;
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
    env.print(Str::Lit("Amount stolen the player sold >> %0.2f"), env.fix::<f64>(result));
    __pc = 1;
    }
    3 => {
    __pc = if env.g::<bool>(368) { 2 } else { 1 };
    }
    4 => {
    let __t1 = (env.fix::<i32>((env.ptr_add((env.gptr(19) as u32), (1592 as i64)) as u32)) as f64);
    env.set_fix::<f64>(result, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (0 as f64);
    env.set_fix::<f64>(result, __t2);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
