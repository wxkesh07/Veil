# Internet connectivity with AWS

Veil 0.1.5 can try the existing authenticated TCP connection first. If TCP establishment fails, Veil uses WebRTC ICE. Handshake and authentication failures are reported without fallback. STUN gathers public address candidates. TURN relays the WebRTC data channel if direct ICE cannot connect. Veil's native authenticated protocol encrypts records before the data channel carries them. The signaling service exchanges session descriptions. It does not receive plaintext chat messages or files.

## 1. Create the AWS instance

1. Sign in to the AWS console. Open EC2 and select a region near both users.
2. Launch an Ubuntu Server 24.04 LTS x86-64 instance. A t3.micro is suitable for initial development tests. Select a public subnet and an SSH key pair. Save the private key on your computer.
3. Allocate an Elastic IP in the same region. Associate it with the instance. Record the public Elastic IP and the instance's private IPv4 address.
4. Configure the instance security group with these inbound rules. Keep the default outbound internet access.

| Protocol | Port | Source |
| --- | --- | --- |
| TCP | 22 | Your current public IP only |
| TCP | 80 | Anywhere IPv4 (certificate validation) |
| TCP | 443 | Anywhere IPv4 (HTTPS signaling) |
| TCP and UDP | 3478 | Anywhere IPv4 (STUN/TURN) |
| TCP | 5349 | Anywhere IPv4 (TURN over TLS) |
| UDP | 49160–49259 | Anywhere IPv4 (TURN relay allocations) |

5. Create a DNS A record for a domain you control, such as veil.example.com. Point it to the Elastic IP. Wait for DNS resolution to work.

AWS charges for the instance, public IPv4 address, and internet data transfer. Review the prices in your selected region and set a budget before you deploy.

## 2. Install the services

Connect to the instance as `ubuntu` with your SSH key. Copy `deploy/signaling.py` and `deploy/install-aws.sh` from this release to the same directory on the instance. You can also extract the deployment ZIP available with the release.

Run this command in the directory with both files. Substitute your four values.

```bash
sudo bash install-aws.sh veil.example.com 203.0.113.10 10.0.1.25 you@example.com
```

The script installs coturn, nginx, Certbot, and the signaling service. It generates separate random application and TURN secrets. It configures time-limited TURN credentials, HTTPS, and certificate renewal. It prints the HTTPS endpoint and the application access token. Keep that token private. Do not share the TURN shared secret with users.

Check the service status on the instance.

```bash
sudo systemctl status veil-signaling coturn nginx
```

## 3. Connect Veil devices

1. Install Veil 0.1.5 on both Windows devices. Connect them to their respective networks.
2. On both computers open Settings, then Internet connection. Enter the same HTTPS endpoint and application access token. Select Enable internet connection.
3. Open Pair a device on both computers. Exchange the current pairing codes and compare the fingerprints through a trusted channel. Select Pair and start receiving.
4. Wait for Internet signaling ready on both computers. Send a message and a file in each direction. Veil first tries TCP, then ICE if TCP establishment fails. The application reports Direct ICE or TURN relay after a successful internet transfer.
5. To test TURN explicitly, enable Force TURN relay for testing on both devices. Send a message and a file in each direction. Confirm the receiver displays the messages and the verified files.
6. Disable Force TURN relay after the test. This restores automatic path selection.

Keep both applications open. Connection codes and the access token remain in the current application session. The recipient must have paired its peer and have signaling enabled to receive an internet message. The service does not store messages for offline delivery.

## Verification scope

Local tests cover the authenticated stream bridge and signaling request delivery. A live AWS deployment and a cross-network test are still necessary to verify STUN/ICE and TURN in the target environment. The 32nd physical LAN release criterion remains pending until two physical devices supply the required report. Internet connectivity is an additional test.

References:

- [EC2 instance security groups](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/ec2-security-groups.html)
- [Elastic IP addresses](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/elastic-ip-addresses-eip.html)
- [coturn server configuration](https://github.com/coturn/coturn/blob/master/examples/etc/turnserver.conf)
