pub fn g00c4f2d0_m_FUN_00c4f2d0_0(env: &mut Env, this_: u32) -> () {
    let mut item: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = item;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (144 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    item = env.fix::<i32>((env.ptr_add(env.ptr_add((this_ as u32), (148 as i64)), (((env.fix::<i32>((env.ptr_add((this_ as u32), (188 as i64)) as u32)) as i32) * (4 as i32)) as i64)) as u32));
    __pc = 1;
    }
    3 => {
    let __t2 = ((env.fix::<i32>((env.ptr_add((this_ as u32), (188 as i64)) as u32)) as i32) - (1 as i32));
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (188 as i64)) as u32), __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
