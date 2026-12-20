use crate::Hasher;
use std::net::TcpStream;
use std::net::SocketAddr;

#[derive(Debug)]
pub struct MachineInfo {
	pub name: String,
	pub id: u32,
	pub time: u128,
	pub hasher: Hasher,
	pub stream: TcpStream
}

pub enum SocketStatus {
	Connected,
	Disconnected
}

#[derive(Debug)]
pub struct Machine {
	// host name of the machine
    pub name: String,
    // machine address can change frequently
    pub address: SocketAddr,
    pub id: u32
}

#[derive(Debug)]
pub struct Connection {
    pub machine: Machine,
    pub hasher: Hasher,
    pub stream: TcpStream,
    pub is_client: bool
}
