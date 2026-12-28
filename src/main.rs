use std::process::{self, Command};

fn x() -> process::Output { 
    
    // absolute path for now develop only :3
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
    let y = x();
    println!("{:?}", y);
}
