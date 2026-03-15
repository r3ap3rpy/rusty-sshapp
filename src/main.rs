#[derive(Debug)]
struct Server {
    hostname: String,
    ipv4: String,
    username: String,
    available: Option<bool>,
}

impl Server {
    fn new(name: String, ip: String, user: String) -> Self {
        Self {
            hostname: name,
            ipv4: ip,
            username: user,
            available: Some(false),
        }
    }
    fn online(&mut self) -> std::io::Result<bool> {
        let status = std::process::Command::new("ping").arg("-c").arg("3").arg(&self.ipv4).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status()?;
        self.available = Some(true);
        Ok(status.success())
    }
    fn execute_ssh(&self, command: String) -> std::io::Result<String> {
        let output = std::process::Command::new("ssh").arg(format!("{}@{}",self.username, &self.hostname)).arg(command).output()?;
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        Ok(stdout.trim().to_string())
    }
}

fn main() -> Result<(), String>{
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        return Err("You need to specify the hostname, ipv4, username and command arguments".to_string());
    }
    let [_, hostname, ipv4, username, command]: [String;5] = args.try_into().unwrap();
    let mut rpi = Server::new(hostname, ipv4, username);
    println!("#########\nHost details:\n\tHostname: {}\n\tIpv4: {}\n\tUsername: {}\n#########",rpi.hostname,rpi.ipv4,rpi.username);
    if rpi.online().unwrap() {
        println!("#########\nSTATUS: The device is ONLINE!\n#########");
    } else {
        println!("#########\nSTATUS: The device is OFFLINE!\n#########");
    }
    println!("The .available field's value: {}",rpi.available.unwrap());
    match rpi.execute_ssh(command) {
        Ok(result) => println!("#########\nThe output of the command:\n{}\n#########",result),
        Err(err) => eprintln!("#########The error was:\n{}\n#########",err),
    }
    Ok(())













}
