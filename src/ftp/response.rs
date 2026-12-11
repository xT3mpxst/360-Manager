use std::io::Error;

pub struct FtpResponse {
    code: u16,
    message: String,
}

impl FtpResponse {
    pub fn new(code: u16, message: String) -> Self {
        FtpResponse { code, message }
    }

    // Parses an FTP response string into an FtpResponse struct.
    pub fn parse(response: &str) -> Result<Self, Error> {
        let parts = response.split_once(" ");
        match parts {
            Some((code, message)) => {
                match code.parse::<u16>() {
                    Ok(code) => Ok(FtpResponse::new(code, message.to_string())),
                    Err(e) => Err(Error::new(std::io::ErrorKind::InvalidData, format!("Failed to parse response code: {}", e))),
                }
            } None => {
                Err(Error::new(std::io::ErrorKind::InvalidData, "Invalid FTP response format"))
            }
        }
    }

    pub fn get_code(&self) -> u16 {
        self.code
    }

    pub fn get_message(&self) -> &str {
        &self.message
    }
}

