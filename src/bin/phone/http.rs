use std::net::TcpStream;
use std::io::Write;
use std::time::Duration;
use std::thread::sleep;

pub fn tcp_send(cpu: f32, gpu: f32) {

    // WARN: using raw binary stream instead of json :3 
   let two_seconds = Duration::new(2, 0);
    // NOTE: server and the client must match the url endpoint `http://127.0.0.1:8000/api/heat`
    let url: &str = "127.0.0.1:8080";
  
    // NOTE: 2 f32 dts , 1 for `cpu_therm` and another for `gpu_therm` , so total 4+4 = 8 bytes
    
    let mut data: Vec<u8> = Vec::with_capacity(8);

    // NOTE: `to_le_bytes()` uses lil endian so the memory adress are stored as decending order in the stream 

    let mut cont = TcpStream::connect(url).unwrap(); 

    loop{
        data.extend_from_slice(&cpu.to_le_bytes()); 
        data.extend_from_slice(&gpu.to_le_bytes());
        
        let data_recv = cont.write_all(&data);
        println!("{:?}", data_recv);
        sleep(two_seconds);    
    }
    //match result {
      //  Ok(_) => {},
        // NOTE: `eprintln` prints the output to `stderr`
       // Err(e) => eprintln!("Unexpected error occured : {e}"),
        //} 
}


