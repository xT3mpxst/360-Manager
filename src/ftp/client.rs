use std::net::TcpStream;
use super::response::FtpResponse;
use std::io::Error;
use std::io::{Read, Write};

pub struct FtpClient {
    stream: TcpStream,
}

impl FtpClient {

    // Connects to an FTP server at the specified IP address and port.
    pub fn connect(ip: &str, port: u16) -> Result<Self, Error> {
        let connection = TcpStream::connect((ip, port));
        match connection {
            Ok(connection) => {
                println!("Connected to FTP server at {}:{}", ip, port);
                Ok(FtpClient { stream: connection })
            }
            Err(e) => {
                println!("Failed to connect to FTP server at {}:{} - {}", ip, port, e);
                Err(e)
            }
        }
    }

    // Gets the response from the FTP server.
    pub fn get_response(&mut self) -> Result<FtpResponse, Error> {
        let mut buffer = [0; 1024];
        let bytes_read = self.stream.read(&mut buffer)?;
        let response = String::from_utf8_lossy(&buffer[..bytes_read]);
        
        FtpResponse::parse(&response)
    }

    // Sends a command to the FTP server.
    pub fn send_command(&mut self, message: &str) -> Result<(), Error> {
        let command = format!("{}\r\n", message);
        self.stream.write_all(command.as_bytes())?;
        Ok(())
    }
}