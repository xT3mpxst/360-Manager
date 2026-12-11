use std::net::TcpStream;
use super::response::FtpResponse;
use std::io::{BufRead, BufReader};
use std::io::Error;
use std::io::Write;

pub struct FtpClient {
    stream: BufReader<TcpStream>,
}

impl FtpClient {

    // Connects to an FTP server at the specified IP address and port.
    pub fn connect(ip: &str, port: u16) -> Result<Self, Error> {
        let connection = TcpStream::connect((ip, port));
        match connection {
            Ok(connection) => {
                println!("Connected to FTP server at {}:{}", ip, port);
                Ok(FtpClient { stream: BufReader::new(connection) })
            }
            Err(e) => {
                println!("Failed to connect to FTP server at {}:{} - {}", ip, port, e);
                Err(e)
            }
        }
    }

    // Gets the response from the FTP server.
    pub fn get_response(&mut self) -> Result<FtpResponse, Error> {
        let mut response = String::new();
        let bytes_read= self.stream.read_line(&mut response)?; //Reads until '/n' or EOF is encountered
        if bytes_read == 0 {
            return Err(Error::new(std::io::ErrorKind::UnexpectedEof, "End of stream reached while reading response"));
        } 
        if !response.ends_with("\r\n") {
            return Err(Error::new(std::io::ErrorKind::InvalidData, "Missing CLRF at the end of the FTP response"));
        }
        FtpResponse::parse(response.trim_end_matches("\r\n"))
    }

    // Sends a command to the FTP server.
    pub fn send_command(&mut self, message: &str) -> Result<(), Error> {
        let command = format!("{}\r\n", message);
        self.stream.get_mut().write_all(command.as_bytes())?;
        Ok(())
    }
}