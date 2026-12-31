use std::io::prelude::*;
use std::net::TcpListener;
use std::thread::sleep;
use std::time::Duration;

fn idk_some_fn() {

    let reset_time = Duration::new(2 , 0);
    // NOTE: `TcpListener` struct returns  2 elements , the ip itself passed and the `file descriptor` (the fd is mostly 3 here 0,1,2 are taken by stdout err and smth)
    let rscv = TcpListener::bind("127.0.0.1:8080").unwrap();

    let ack = rscv.accept();
    // So getting ```Ok((TcpStream { addr: 127.0.0.1:8080, peer: 127.0.0.1:35380, fd: 4 }, 127.0.0.1:35380))```  
    println!("{:?}", ack)
}

fn main() {
    idk_some_fn();
}
