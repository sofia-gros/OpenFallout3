pub fn g00b8cad0_m_SetValue_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut old: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = old;
    env.set_g::<i32>(116, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = value;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (172 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    old = env.g::<i32>(116);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
