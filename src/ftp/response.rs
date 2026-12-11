use std::io::Error;
pub struct FtpResponse {
    code: u16,
    message: String,
}

impl FtpResponse {
    pub fn new(code: u16, message: String) -> Self {
        FtpResponse { code, message }
    }

    fn is_code_valid(s: &str) -> bool {
        s.len() == 3 &&
        s.chars().all(|c| c.is_ascii_digit()) &&
        s.starts_with(&['1', '2', '3', '4', '5'])
    }

    // Parses an FTP response string into an FtpResponse struct.
    pub fn parse(response: &str) -> Result<Self, Error> {
        let parts = response.split_once(" ");
        match parts {
            Some((code, message)) => {
                if !Self::is_code_valid(code) {
                    return Err(Error::new(std::io::ErrorKind::InvalidData, "Response code is invalid"));
                }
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

