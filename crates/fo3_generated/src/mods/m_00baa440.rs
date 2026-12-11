pub fn g00baa440_fn_0(env: &mut Env, _First: u32, _Mid: u32, _Last: u32) -> () {
    let mut _Shift: i32 = 0;
    let mut _Count: i32 = 0;
    let mut _Factor: i32 = 0;
    let mut _Tmp: i32 = 0;
    let mut _Hole: u32 = 0;
    let mut _Next: u32 = 0;
    let mut _Holeval: i32 = 0;
    let mut _Next1: u32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    _Count = ((_Count) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((0 as i32) < (_Count as i32)) { 11 } else { 0 };
    }
    3 => {
    let __t1 = _Holeval;
    env.set_fix::<i32>(_Next, __t1);
    __pc = 1;
    }
    4 => {
    __pc = if (_Next1 != _Hole) { 7 } else { 3 };
    }
    5 => {
    let __t2 = (if ((_Shift as i32) < ((((env.ptr_key(_Last) - env.ptr_key(_Next1)) / 4) as i32) as i32)) { env.ptr_add(_Next1, (((_Shift as i64)) * 4)) } else { env.ptr_add(_First, (((((_Shift as i32) - ((((env.ptr_key(_Last) - env.ptr_key(_Next1)) / 4) as i32) as i32)) as i64)) * 4)) });
    _Next1 = __t2;
    __pc = 4;
    }
    6 => {
    let __t3 = _Next1;
    _Next = __t3;
    __pc = 5;
    }
    7 => {
    let __t4 = env.fix::<i32>(_Next1);
    env.set_fix::<i32>(_Next, __t4);
    __pc = 6;
    }
    8 => {
    _Next1 = (if (env.ptr_add(_Next, (((_Shift as i64)) * 4)) == _Last) { _First } else { env.ptr_add(_Next, (((_Shift as i64)) * 4)) });
    __pc = 4;
    }
    9 => {
    _Holeval = env.fix::<i32>(_Hole);
    __pc = 8;
    }
    10 => {
    _Next = _Hole;
    __pc = 9;
    }
    11 => {
    _Hole = env.ptr_add(_First, (((_Count as i64)) * 4));
    __pc = 10;
    }
    12 => {
    __pc = if ((_Count as i32) < ((((env.ptr_key(_Last) - env.ptr_key(_First)) / 4) as i32) as i32)) { 2 } else { 0 };
    }
    13 => {
    __pc = 14;
    }
    14 => {
    __pc = if ((_Factor as i32) != (0 as i32)) { 16 } else { 12 };
    }
    15 => {
    let __t5 = _Factor;
    _Count = __t5;
    let __t6 = _Tmp;
    _Factor = __t6;
    let _ = __t6;
    __pc = 13;
    }
    16 => {
    _Tmp = ((_Count as i32) % (_Factor as i32));
    __pc = 15;
    }
    17 => {
    _Factor = _Shift;
    __pc = 14;
    }
    18 => {
    _Count = (((env.ptr_key(_Last) - env.ptr_key(_First)) / 4) as i32);
    __pc = 17;
    }
    19 => {
    _Shift = (((env.ptr_key(_Mid) - env.ptr_key(_First)) / 4) as i32);
    __pc = 18;
    }
    _ => { break; }
    }
    }
}
