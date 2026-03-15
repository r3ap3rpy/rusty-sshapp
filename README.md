### Welcome

This is a small app I coded in rust that allows you to execute commands over ssh on a remote machine.

> [!TIP]
> Make sure you have key based authentication setup on the remote machine.

Example usage.

``` bash
┬─[r3ap3rpy@Szabos-MacBook-Pro:~/D/C/sshapp]─[18:49:02]─[G:master]
╰─>$ cargo run rpi 192.168.50.79 r3ap3rpy uptime
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.00s
     Running `target/debug/sshapp rpi 192.168.50.79 r3ap3rpy uptime`
#########
Host details:
	Hostname: rpi
	Ipv4: 192.168.50.79
	Username: r3ap3rpy
#########
#########
STATUS: The device is ONLINE!
#########
The .available field's value: true
#########
The output of the command:
18:49:12 up 11 days, 21:43,  2 users,  load average: 0.23, 0.22, 0.18
#########

```
