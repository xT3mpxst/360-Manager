mod ftp;

use std::io::Error;
use std::io::Write;
use std::io::{stdin, stdout};

fn read_input() -> String {
    let mut input = String::new();
    stdout().flush().expect("Failed to flush stdout");
    stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn main() -> Result<(), Error> {

    //Establish a connection to the FTP server through TCP
    const FTP_SERVER_IP: &str = "127.0.0.1";
    const FTP_SERVER_PORT: u16 = 2121;

    let mut client = ftp::FtpClient::connect(FTP_SERVER_IP, FTP_SERVER_PORT)?;

    let r = client.get_response()?;
    match r.get_code() {
        220 => println!("Connected to FTP server successfully."),
        _ => {
            println!("Failed to connect to FTP server. Response: {}", r.get_message());
            return Err(Error::new(std::io::ErrorKind::Other, "Failed to connect to FTP server"));
        }
    }

    // Auth comunication
    print!("Enter username: ");
    let username = read_input();
    client.send_command(&format!("USER {}", username))?;
    let r = client.get_response()?;
    match r.get_code() {
        331 => println!("Username accepted. Please enter your password."),
        _ => {
            println!("Failed to authenticate username. Response: {}", r.get_message());
            return Err(Error::new(std::io::ErrorKind::Other, "Failed to authenticate username"));
        }
    }

    print!("Enter password: ");
    let password = read_input();
    client.send_command(&format!("PASS {}", password))?;
    let r = client.get_response()?;
    match r.get_code() {
        230 => println!("Authentication successful. You are now logged in."),
        _ => {
            println!("Failed to authenticate password. Response: {}", r.get_message());
            return Err(Error::new(std::io::ErrorKind::Other, "Failed to authenticate password"));
        }
    }

    Ok(())
}
