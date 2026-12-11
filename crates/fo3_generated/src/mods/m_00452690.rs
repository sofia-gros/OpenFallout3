pub fn g00452690_fn_0(env: &mut Env, type_: u8) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((24 as i64) as i64) { 2 } else if __sw == ((25 as i64) as i64) { 2 } else if __sw == ((26 as i64) as i64) { 2 } else if __sw == ((29 as i64) as i64) { 2 } else if __sw == ((30 as i64) as i64) { 2 } else if __sw == ((1 as i64) as i64) { 2 } else if __sw == ((40 as i64) as i64) { 2 } else if __sw == ((41 as i64) as i64) { 2 } else if __sw == ((46 as i64) as i64) { 2 } else if __sw == ((2 as i64) as i64) { 2 } else if __sw == ((49 as i64) as i64) { 2 } else if __sw == ((50 as i64) as i64) { 2 } else if __sw == ((52 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
