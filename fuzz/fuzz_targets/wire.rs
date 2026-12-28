#![no_main]
use libfuzzer_sys::fuzz_target;
use veil_protocol::{Hello,Reply};
use veil_transfer::{Packet,validate_name};
fuzz_target!(|data:&[u8]|{
    if data.len()>262144{return;}
    let _=serde_json::from_slice::<Hello>(data);
    let _=serde_json::from_slice::<Reply>(data);
    let _=serde_json::from_slice::<Packet>(data);
    if let Ok(name)=std::str::from_utf8(data){let _=validate_name(name);}
});
