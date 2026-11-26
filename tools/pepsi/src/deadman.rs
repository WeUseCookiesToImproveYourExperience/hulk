use argument_parsers::RobotAddress;
use clap::Args;
use std::time::Duration;
use tokio::time;

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use std::os::fd::AsRawFd;
use tokio_util::sync::CancellationToken;
use std::net::TcpStream;
use std::io::Write;
use serde::{Serialize, Deserialize};

const SLEEP_DURATION: Duration = Duration::from_millis(100);
const PORT: u16 = 0xdead;

#[derive(Args)]
pub struct Arguments {
    /// The Robot to kill e.g. 20w or 10.1.24.22
    #[arg(required = true)]
    pub robot: RobotAddress,
}

#[derive(Debug, Serialize, Deserialize)]
enum Message {
    KeepAlive,
    //safe shutdown
    Defuse,
}

fn send_message(stream: &mut TcpStream, robot: RobotAddress, message: Message) {
    serde_json::to_writer(stream, &message).unwrap();
//    stream.write(message.to_writer).unwrap();
    println!("{:?} to robot {}", message, robot.ip);
}

async fn broadcast(cancellation_token: CancellationToken, robot: RobotAddress) {
    let mut stream = TcpStream::connect(("127.0.0.1", 443)).unwrap();
    let mut interval = time::interval(SLEEP_DURATION);

    loop {
        tokio::select! {
        _ = cancellation_token.cancelled() => break,
        _ = interval.tick() => send_message(&mut stream, robot, Message::KeepAlive)
        }
    }
}

fn ctrlc_handler(robot: RobotAddress, cancellation_token: CancellationToken) {
    terminate_deadman(robot, cancellation_token, false).expect("failed to terminate");
}

fn terminate_deadman(robot: RobotAddress, cancellation_token: CancellationToken, hard: bool) -> Result<()> {
    if !hard {
        let mut stream = TcpStream::connect(("127.0.0.1", 444)).unwrap();
        std::thread::sleep(Duration::from_millis(1000));
        send_message(&mut stream, robot, Message::Defuse);
    }
    cancellation_token.cancel();
    disable_mode()?;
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
    // a canncelation token to tell the other tokio task to stop sending
    let cancellation_token = CancellationToken::new();

    // set handler to reset the terminal even on SIGTERM
    ctrlc::set_handler({
        let cancellation_token = cancellation_token.clone();
        let robot = arguments.robot.clone();
        move || ctrlc_handler(robot.clone(), cancellation_token.clone())
    })?;

    // start broadcasting
    tokio::spawn(broadcast(cancellation_token.clone(), arguments.robot.clone()));

    enable_mode()?;

    loop {
        match crossterm::event::read()? {
            Event::Key(KeyEvent {
                code: KeyCode::Enter,
                ..
            }) => terminate_deadman(arguments.robot, cancellation_token.clone(), true)?,
            Event::Key(KeyEvent {
                code: KeyCode::Char(' '),
                ..
            }) => terminate_deadman(arguments.robot, cancellation_token.clone(), true)?,
            _ => {}
        }
    }
}
