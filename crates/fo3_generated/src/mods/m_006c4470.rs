pub fn g006c4470_fn_0(env: &mut Env, i: u32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_cell::<i32>(1, ((i as u32) * 4) as usize, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
