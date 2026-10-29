use argument_parsers::RobotAddress;
use clap::Args;
use tokio::time::sleep;
use std::time::Duration;

use color_eyre::Result;
use std::io::prelude::*;
use std::io::stdin;
use crossterm::terminal::{enable_raw_mode, disable_raw_mode};
use ctrlc;
use std;

const INTERVAL: Duration = Duration::from_millis(100);

#[derive(Args)]
pub struct Arguments {
    /// The Robot to kill e.g. 20w or 10.1.24.22
    #[arg(required = true)]
    pub robot: RobotAddress,
}


async fn broadcast() {
    let mut x = 0;
    loop {
        println!("{}",x);
        sleep(INTERVAL).await;
        x = x+1;
    }
}



fn ctrlc_handler() {
    disable_raw_mode().expect("Failed to disable raw mode");
    // disable totmann
    std::process::exit(0);
}


pub async fn deadman(arguments: Arguments) -> Result<()> {
    // set handler to reset the terminal even on SIGTERM
    ctrlc::set_handler(ctrlc_handler)?;

    // start broadcasting
    tokio::spawn(broadcast());
    loop {
    enable_raw_mode()?;
    //let mut buffer = String::new();
    let mut buffer = [0; 1];
    //let mut buffer: u8 = 0
    let userinput = stdin().read(&mut buffer);
    let _ = disable_raw_mode()?;
    // println!("Typed: {}", buffer[0]);
    const NEW_LINE: u8 = 0x0D;
    const SPACE: u8 = 0x20;
    const CTRL_C: u8 = 0x03;
    match buffer[0] {
       NEW_LINE => println!("Pressed enter"),
       SPACE => println!("Pressed space"),
       CTRL_C => return Ok(()),
       x => println!("{x}"),
    }
    }
    //println!("{}", arguments.robot);
}
