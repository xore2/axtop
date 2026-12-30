use tiny_http::{self, Server};


fn main() {
    loop {
    let server = Server::http("127.0.0.1:8080").unwrap().recv();
    let result = match server {
        Ok(t) => t,
        Err(e) => { eprint!("Error : {}", e); return; }, 
    };
    println!("{:?}", result);
    }
}
