use ureq; 

pub fn http_send(cpu: f32, gpu: f32) {

    // NOTE: using raw binary stream instead of json :3 
   
    // NOTE: server and the client must match the url endpoint `http://127.0.0.1:8000/api/heat`
    let url: &str = "http://127.0.0.1:8080/api/heat";
  
    // NOTE: 2 f32 dts , 1 for `cpu_therm` and another for `gpu_therm` , so total 4+4 = 8 bytes
    
    let mut data: Vec<u8> = Vec::with_capacity(8);

    // NOTE: `to_le_bytes()` uses lil endian so the memory adress are stored as decending order in the stream 
    data.extend_from_slice(&cpu.to_le_bytes()); 
    data.extend_from_slice(&gpu.to_le_bytes());

    let agent = ureq::agent();

    let result = agent.post(url).send(&data);

    match result {
        Ok(_) => {},
        // NOTE: `eprintln` prints the output to `stderr`
        Err(e) => eprintln!("Unexpected error occured : {e}"),
        } 
}


