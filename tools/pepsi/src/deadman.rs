use argument_parsers::RobotAddress;
use clap::Args;
use std::time::Duration;
use tokio::time;

use color_eyre::Result;
use crossterm::event::{Event, KeyCode, KeyEvent};
use serde::{Deserialize, Serialize};
use std::net::TcpStream;
use std::os::fd::AsRawFd;
use tokio::sync::mpsc;

const SLEEP_DURATION: Duration = Duration::from_millis(100);
const PORT: u16 = 0xdead;

#[derive(Args)]
pub struct Arguments {
    /// The Robot to kill e.g. 20w or 10.1.24.22
    #[arg(required = true)]
    pub robot: RobotAddress,
}

#[derive(Debug, Serialize, Deserialize)]
enum TcpMessage {
    KeepAlive,
    //safe shutdown
    Defuse,
}

enum ShutdownCommand {
    Hard,
    Soft,
}

fn send_message(stream: &mut TcpStream, robot: RobotAddress, message: TcpMessage) {
    serde_json::to_writer(stream, &message).unwrap();
    println!("{:?} to robot {}", message, robot.ip);
}

async fn broadcast(
    mut receiver: mpsc::Receiver<ShutdownCommand>,
    robot: RobotAddress,
) -> Result<()> {
    let mut stream = TcpStream::connect(("127.0.0.1", 443))?;
    let mut interval = time::interval(SLEEP_DURATION);

    loop {
        tokio::select! {
            Some(command) = receiver.recv() => match command {
                ShutdownCommand::Soft => {send_message(&mut stream, robot, TcpMessage::Defuse); break;},
                ShutdownCommand::Hard => break,
            },
            _ = interval.tick() => send_message(&mut stream, robot, TcpMessage::KeepAlive)
        }
    }
    Ok(())
}

fn ctrlc_handler(transmitter: mpsc::Sender<ShutdownCommand>) {
    terminate_deadman(transmitter, ShutdownCommand::Soft).expect("failed to terminate");
}

fn terminate_deadman(
    transmitter: mpsc::Sender<ShutdownCommand>,
    shutdown_command: ShutdownCommand,
) -> Result<()> {
    //let handle = tokio::runtime::Handle::current();
    //handle.block_on(transmitter.send(shutdown_command)).unwrap();

    transmitter.blocking_send(shutdown_command)?;
    disable_mode()?;
    Ok(())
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

fn keybaord_listener(transmitter: mpsc::Sender<ShutdownCommand>) -> Result<()> {
    loop {
        match crossterm::event::read()? {
            Event::Key(KeyEvent {
                code: KeyCode::Enter | KeyCode::Char(' '),
                ..
            }) => return terminate_deadman(transmitter, ShutdownCommand::Hard),
            _ => {}
        }
    }
}

pub async fn deadman(arguments: Arguments) -> Result<()> {
    let (transmitter, receiver) = mpsc::channel(10);

    // set handler to reset the terminal even on SIGTERM
    ctrlc::set_handler({
        let transmitter = transmitter.clone();
        move || ctrlc_handler(transmitter.clone())
    })?;

    enable_mode()?;

    // start broadcasting
    let broadcast_task = tokio::spawn(broadcast(receiver, arguments.robot.clone()));

    let keybard_listener_task = tokio::task::spawn_blocking(move || keybaord_listener(transmitter));

    let (broadcast_task_result, keybard_listener_task_result) =
        tokio::try_join!(broadcast_task, keybard_listener_task)?;

    broadcast_task_result?;
    keybard_listener_task_result?;

    Ok(())
}
