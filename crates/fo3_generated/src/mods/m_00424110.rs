pub fn g00424110_fn_0(env: &mut Env, ecx: u32) -> i32 {
    let mut eax: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return eax;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.obj_base(25, 16) as i32);
    eax = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (!(eax != 0)) { 2 } else { 1 };
    }
    4 => {
    eax = env.fix::<i32>((env.ptr_add((ecx as u32), (32 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
