use crate::therms::{Temps, therm_col};
use std::time::Duration;
use std::thread::sleep;
use crate::http::http_send;

mod therms;
mod http;

fn main() {

    let reset_time = Duration::new(5 , 0);

loop{
    let temp: Temps = therm_col();
    let exit = temp.exit_code;

    if exit == 0 {
        let exit_code = http_send(temp.cpu, temp.gpu);
  //      if exit_code == 0 {
            sleep(reset_time); 
    //            continue;
            //} else {
              //  panic!("Failed to send cpu temps to server");
            //} 
        } else if exit == 1 {
            // TODO: add proper err msgs 
            println!("Error occured while ");
            std::process::exit(1);
        } else if exit == 2 {
            println!("Error occured while ");
            std::process::exit(1);
        }
    }
}
