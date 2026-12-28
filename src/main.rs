use std::process::{self, Command};
use std::str::Split;

fn therm_col() -> process::Output { 
    
    // NOTE: absolute path for now develop only :3 
    let dump = "cat /home/archbtw/axtop/data | sed -n '/Current temperatures from HAL:/{n;N;p;}'";
    // Here the whole command is `sh -c"dumpsys thermalservice | sed -n '/Current temperatures from HAL:/{n;N;p;}'"`
    let cmd = Command::new("sh")
       .arg("-c")
        .arg(&dump)
         .output();
    // `process::Command` uses `posix_spawn` directly , so using sh -c for pipes
    match cmd {
        Ok(t) => return t,
        Err(e) => panic!("Error: {}", e), 
    }
}
    // We already have a snippet of which kind of output we will get : 
	// `Temperature{mValue=71.4, mType=0, mName=CPU, mStatus=0}`
	// `Temperature{mValue=71.4, mType=1, mName=GPU, mStatus=0}`

fn main() {
    // `data_bytes` is in pure ascii nums Vec<u8> , we will convert it with str::from_utf8 
    let data_bytes = therm_col().stdout;
    let data = std::str::from_utf8(&data_bytes);
    let  x = match data {
    //  Here `t.split()` returns parts and later gets collected 
        Ok(t) => t.split("{"),
        Err(e) => panic!("Error: {:?}", e),
    };

    let split_vec: Vec<_> = x.collect();
    // TODO: remove the duct tape of unwrap
    let cpu_therms: &str = split_vec[1].split(",").nth(0).unwrap().split("=").nth(1).unwrap();
    let gpu_therms: &str = split_vec[2].split(",").nth(0).unwrap().split("=").nth(1).unwrap();
    
    println!("Cpu: {}, Gpu: {}",cpu_therms, gpu_therms);

}
