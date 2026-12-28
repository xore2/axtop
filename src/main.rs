use std::process::Command;

fn main() {
    // Here the whole command is `dumpsys thermalservice | sed -n '/Current temperatures from HAL:/{n;N;p;}'`
   let cmd = Command::new("dumpsys")
        .args(["thermalservice", "|", "sed", "-n", "'/Current temperatures from HAL:/{n;N;p;}'"]);

}
