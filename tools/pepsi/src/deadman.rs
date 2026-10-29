use argument_parsers::RobotAddress;
use clap::Args;
use tokio::time::sleep;
use std::time::Duration;

use color_eyre::Result;
use std::io::prelude::*;
use std::io::stdin;
use std::{io::Read, os::fd::AsRawFd};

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
    disable_mode()?;
    // disable totmann
    std::process::exit(0);
}


fn enable_mode() -> Result<()> {
    let fd = std::io::stdin().as_raw_fd();
    let mut term = termios::Termios::from_fd(fd)?;
    term.c_lflag &= !termios::ICANON;
    termios::tcsetattr(fd, termios::TCSANOW, &term)?;
    Ok(())
}

fn disable_mode() -> Result<()> {
    let fd = std::io::stdin().as_raw_fd();
    let mut term = termios::Termios::from_fd(fd)?;
    term.c_lflag |= termios::ICANON;
    termios::tcsetattr(fd, termios::TCSANOW, &term)?;
    Ok(())
}


pub async fn deadman(arguments: Arguments) -> Result<()> {
    // set handler to reset the terminal even on SIGTERM
    ctrlc::set_handler(ctrlc_handler)?;

    // start broadcasting
    tokio::spawn(broadcast());
    loop {
        enable_mode()?;
    //let mut buffer = String::new();
    let mut buffer = [0; 1];
    //let mut buffer: u8 = 0
    let _ = stdin().read(&mut buffer);
    // println!("Typed: {}", buffer[0]);
    disable_mode()?;
    const NEW_LINE: u8 = 0x0A;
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
