use crate::therms::{Temps, therm_col};
use std::time::Duration;
use std::thread::sleep;

mod therms;

fn main() {

    let reset_time = Duration::new(5 , 0);
    loop {

    let temp: Temps = therm_col();
        if temp.exit_code != 0 {
            println!("Error occured");
            std::process::exit(1);
        }

    println!("Cpu: {}, Gpu: {}", temp.cpu, temp.gpu);
    sleep(reset_time); 

    }
}
