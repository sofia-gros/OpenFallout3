pub fn g0090ef10_fn_0(env: &mut Env, value: i32, src: u32, unused: i32) -> i32 {
    let c: u32 = env.alloc(788);
    let mut node: u32 = 0;
    let mut inner: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g0090ef10_vdisp_1(env, env.fix::<u32>(inner + 48), c);
    __pc = 0;
    }
    2 => {
    inner = (if (node != PTR_NULL) { env.fix::<u32>(node + 784) } else { (0 as u32) });
    __pc = 1;
    }
    3 => {
    node = env.fix::<u32>((env.ptr_add(env.ptr_add((src as u32), (8 as i64)), (env.fix::<i8>(src + 16) as i64)) as u32));
    __pc = 2;
    }
    4 => {
    let __t1 = src;
    env.set_fix::<u32>(c + 40, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = value;
    env.set_fix::<i32>(c + 32, __t2);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0090ef10_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
