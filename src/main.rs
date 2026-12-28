use std::process::Command;

fn main() {
    // Here the whole command is `dumpsys thermalservice | sed -n '/Current temperatures from HAL:/{n;N;p;}'`
   let cmd = Command::new("cat")
        .args(["/home/archbtw/axtop/data", "|", "sed", "-n", "'/Current temperatures from HAL:/{n;N;p;}'"])
                .output();

    // We already have a snippet of which kind of output we will get : 
	// `Temperature{mValue=71.4, mType=0, mName=CPU, mStatus=0}`
	// `Temperature{mValue=71.4, mType=1, mName=GPU, mStatus=0}`
   
    println!("{:?}", cmd);


}
