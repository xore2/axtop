// NOTE: In phones we cant use main fn, so using lib.rs  

use std::process::{self, Command};

pub struct Temps {
    pub cpu: f32,
    pub gpu: f32,
    pub exit_code: u8,
}


pub fn therm_col() -> Temps { 
    
    // NOTE: absolute path for now develop only :3 
    let dump = "cat /home/archbtw/axtop/data | sed -n '/Current temperatures from HAL:/{n;N;p;}'";
    // Here the whole command is `sh -c"dumpsys thermalservice | sed -n '/Current temperatures from HAL:/{n;N;p;}'"`
    
    let cmd = Command::new("sh")
       .arg("-c")
        .arg(&dump)
         .output();
    // `process::Command` uses `posix_spawn` directly , so using sh -c for pipes

    let cmd = match cmd {
        Ok(t) => t,
        // NOTE: returns 0.0 fp  on Err
        Err(_) => 
        return Temps {

            cpu: 0.0,
            gpu: 0.0,
            exit_code: 1,
       // NOTE: exit code 1 , when the command returned an error instead of the `Output`  
        },
    };
    // We already have a snippet of which kind of output we will get : 
	// `Temperature{mValue=71.4, mType=0, mName=CPU, mStatus=0}`
	// `Temperature{mValue=71.4, mType=1, mName=GPU, mStatus=0}`

    // `&cmd.stdout` is in pure ascii nums Vec<u8> , we will convert it with str::from_utf8 
    let data = std::str::from_utf8(&cmd.stdout);
    let  x = match data {
    //  Here `t.split()` returns parts and later gets collected 
        Ok(t) => t.split("{"),
        Err(_) => 
        return Temps {
            cpu: 0.0 , 
            gpu: 0.0, 
            exit_code: 2,
    // NOTE: exit code 2 when failed on extracting data correctly but the command ran and returned sucessfully 
        }, 

    };

    let split_vec: Vec<_> = x.collect();
    // TODO: remove the duct tape of unwrap
    let cpu_therms: &str = split_vec[1].split(",").nth(0).unwrap().split("=").nth(1).unwrap();
    let gpu_therms: &str = split_vec[2].split(",").nth(0).unwrap().split("=").nth(1).unwrap();


    // NOTE: It takes f32 i hallucinated over it
    let temps: Temps = Temps{
        cpu: cpu_therms.trim().parse().unwrap(),
        gpu: gpu_therms.trim().parse().unwrap(),
        exit_code: 0,
};

temps
}
