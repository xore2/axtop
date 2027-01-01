use std::io::Read;
use std::net::{TcpListener, TcpStream, SocketAddr};
use std::thread::sleep;
use std::time::Duration;

fn idk_some_fn() {

    let reset_time = Duration::new(2 , 0);
    // NOTE: `TcpListener` struct returns  2 elements , the ip itself passed and the `file descriptor` (the fd is mostly 3 here 0,1,2 are taken by stdout err and smth)
    let mut rscv = TcpStream::connect("127.0.0.1:8080").unwrap();
    
    let mut buf = &[0,0,0,0,0,0,0];
    loop{
    let ack = rscv.read(buf);
    
    let ip = match ack {
        Ok(t) => Some(t),
        Err(e) => 
            {
                eprint!("Unexpected error : {:?}" ,e);
                let x: usize = 100;
                Some(x)
            },
        };
    println!("{:?}", ip);
    }
}

fn main() {
    idk_some_fn();
}
