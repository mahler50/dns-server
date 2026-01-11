# DNS Server
A simple dns server demo.

## How to run

Execute `tcpdump` to detect what's going on with socket:

```sh
sudo tcpdump -ni any port 53
```

Then running `cargo run`, something will be printed in your terminal:

```txt
21:46:21.196782 ens33 Out IP 192.168.237.129.51430 > 8.8.8.8.53: 4881+ A? www.example.com. (33)
21:46:21.203840 ens33 In  IP 8.8.8.8.53 > 192.168.237.129.51430: 4881 2/0/0 A 104.18.27.120, A 104.18.26.120 (65)
21:46:21.203841 ens33 In  IP 8.8.8.8.53 > 192.168.237.129.51430: 4881 2/0/0 A 104.18.27.120, A 104.18.26.120 (65)
```