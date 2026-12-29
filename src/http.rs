use ureq; 
use serde::{Serialize, Deserialize};
use crate::therms::Temps;

pub fn http_send()  {

    // NOTE: using `get()` for eazy testing on `python -m http.server` , it will later get replaced by `post()`
    let body: Result<String, _> = ureq::get("http://127.0.0.1:8080")
        .call()
        .unwrap()
        .body_mut()
        .read_to_string();

    println!("{:?}", body);
}


