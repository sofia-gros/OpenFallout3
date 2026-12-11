pub fn g006bd350_fn_0(env: &mut Env, object: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((({ let __p = object; if __p == PTR_NULL { PTR_NULL } else { let __v = env.fix::<u32>(__p); if __v == 0x00e143e8 { (__p - 140) } else { PTR_NULL } } }) != 0)) as i32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
