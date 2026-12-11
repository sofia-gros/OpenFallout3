pub fn g00cad480_m_FUN_00cad480_0(env: &mut Env, this_: u32, arg: u32) -> () {
    let mut count: i32 = 0;
    let mut proxy: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    count = ((count) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((count as i32) >= (0 as i32)) { 4 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    proxy = env.fix::<u32>((env.ptr_add((env.fix::<u32>((env.ptr_add((this_ as u32), (128 as i64)) as u32)) as u32), (((count as i32) * (4 as i32)) as i64)) as u32));
    __pc = 3;
    }
    5 => {
    count = ((count) - 1);
    __pc = 2;
    }
    6 => {
    count = env.fix::<i32>((env.ptr_add((this_ as u32), (132 as i64)) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00cad480_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
