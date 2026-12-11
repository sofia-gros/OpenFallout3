pub fn g00cb9d50_fn_0(env: &mut Env, mut paiValues: u32, mut n: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((n as u32) > (0 as u32)) { 5 } else { 0 };
    }
    2 => {
    n = ((n) - 1);
    __pc = 1;
    }
    3 => {
    paiValues = env.ptr_add(paiValues, 4);
    __pc = 2;
    }
    4 => {
    let __t1 = 0;
    env.set_fix::<i32>(paiValues, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (paiValues != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}
