use tiny_http::{self, Server};


fn main() {
    let server = Server::http("127.0.0.1:8080").unwrap();

    loop {
    let vec = server.incoming_requests();
    let recieve = server.recv();

    let result = match recieve {
        Ok(t) => t,
        Err(e) => { eprint!("Error : {}", e); return; }, 
    };
    println!("{:?}", result);
    }
}
