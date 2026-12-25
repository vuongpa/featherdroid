use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use crate::failure::Failure;

const PATIENCE: Duration = Duration::from_secs(2);

pub struct ConsoleClient {
    address: SocketAddr,
    token_file: PathBuf,
    connection: Option<BufReader<TcpStream>>,
}

impl ConsoleClient {
    pub fn new(address: SocketAddr, token_file: PathBuf) -> ConsoleClient {
        ConsoleClient {
            address,
            token_file,
            connection: None,
        }
    }

    pub fn fresh(&self) -> ConsoleClient {
        ConsoleClient::new(self.address, self.token_file.clone())
    }

    pub fn send(&mut self, command: &str) -> Result<(), Failure> {
        let failed = |error: io::Error| Failure(format!("Emulator console: {error}"));
        let mut connection = match self.connection.take() {
            Some(connection) => connection,
            None => self.connect().map_err(failed)?,
        };
        exchange(&mut connection, command).map_err(failed)?;
        self.connection = Some(connection);
        Ok(())
    }

    fn connect(&self) -> io::Result<BufReader<TcpStream>> {
        let stream = TcpStream::connect_timeout(&self.address, PATIENCE)?;
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_nodelay(true)?;
        let mut connection = BufReader::new(stream);
        read_reply(&mut connection)?;
        let token = fs::read_to_string(&self.token_file).unwrap_or_default();
        if !token.trim().is_empty() {
            exchange(&mut connection, &format!("auth {}", token.trim()))?;
        }
        Ok(connection)
    }
}

fn exchange(connection: &mut BufReader<TcpStream>, command: &str) -> io::Result<()> {
    connection
        .get_mut()
        .write_all(format!("{command}\n").as_bytes())?;
    read_reply(connection)
}

fn read_reply(connection: &mut BufReader<TcpStream>) -> io::Result<()> {
    let mut line = String::new();
    loop {
        line.clear();
        if connection.read_line(&mut line)? == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        if line.trim_end() == "OK" {
            return Ok(());
        }
        if line.starts_with("KO") {
            return Err(io::Error::other(line.trim_end().to_string()));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::{FakeConsole, FakeRoot};

    #[test]
    fn it_authenticates_once_with_the_token_and_then_sends_commands() {
        let console = FakeConsole::start();
        let root = FakeRoot::new();
        root.file("token", "secret\n");
        let mut client = console.client(root.path().join("token"));

        client.send("event text a").unwrap();
        client.send("event text b").unwrap();

        assert_eq!(
            console.received(),
            ["auth secret", "event text a", "event text b"]
        );
    }

    #[test]
    fn a_refused_command_is_reported_and_the_next_one_still_goes_through() {
        let console = FakeConsole::start();
        let mut client = console.client("/nonexistent".into());

        let failure = client.send("refused").unwrap_err();
        client.send("event text a").unwrap();

        assert!(failure.0.contains("KO: no"), "{failure}");
        assert_eq!(console.received(), ["refused", "event text a"]);
    }
}
