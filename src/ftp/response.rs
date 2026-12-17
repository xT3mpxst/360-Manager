use std::io::{BufRead, Error, ErrorKind};

pub struct FtpResponse {
    code: u16,
    message: String,
}

pub enum ResponseKind {
    SingleLine,
    MultiLine,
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

    // Parse the first line of FTP response to determine what kind it is (Multi-line or Single-line). 
    // Regardless of the kind, it will return the response code as well.
    fn parse_header(response: &str) -> Option<(ResponseKind, u16)> {
        let code = response.get(..3)?;

        if !Self::is_code_valid(code) {
            return None;
        }

        let kind = match response.as_bytes().get(3) {
            Some(b'-') => ResponseKind::MultiLine,
            Some(b' ') => ResponseKind::SingleLine,
            _ => return None,
        };

        let code = code.parse::<u16>().ok()?;

        Some((kind, code))
    }

    // This is the condition to check if a line is the final line of a multi-line response. 
    // The final line of a multi-line response has the same code as the first line, but it does not have the '-' delimiter
    fn is_final_line(line: &str, code: u16) -> bool {
        let parts = line.split_once(" ");
        parts.is_some_and(|parts| parts.0 == code.to_string())
    }

    fn read_response_line<R: BufRead>(reader: &mut R) -> Result<String, Error> {
        let mut line = String::new();
        let bytes_read = reader.read_line(&mut line)?;

        if bytes_read == 0 {
            return Err(Error::new(ErrorKind::UnexpectedEof, "End of stream reached while reading response"));
        }
        
        if !line.ends_with("\r\n") {
            return Err(Error::new(ErrorKind::InvalidData, "Missing CLRF at the end of the FTP response"));
        }

        Ok(line.trim_end_matches("\r\n").to_string())
    } 

    // Parses an FTP response string into an FtpResponse struct.
    pub fn parse<R: BufRead>(reader: &mut R) -> Result<Self, Error> {
        //Read the first line (header)
        let first_line = Self::read_response_line(reader)?;

        let (kind, code) = match Self::parse_header(&first_line) {
            Some(header) => header,
            None => {
                return Err(Error::new(ErrorKind::InvalidData, "Invalid FTP response header"));
            }
        };

        //Extract the initial message
        let mut message = first_line[4..].to_string();

        match kind {
            ResponseKind::SingleLine => {
                Ok(Self::new(code, message))
            }

            ResponseKind::MultiLine => {
                loop {
                    let line = Self::read_response_line(reader)?;

                    if Self::is_final_line(&line, code) {
                        message.push('\n');
                        message.push_str(&line[4..]); //Push the content after the whitespace as message 
                        break;
                    }

                    message.push('\n');
                    message.push_str(&line);
                }
                Ok(Self::new(code, message))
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

