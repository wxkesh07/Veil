# Built-in LAN verification

Install the same Veil release on both Windows computers. Connect both computers to the same private Wi-Fi network.

1. Open Pair a device on each computer. Give each device a distinct name and select Load identity.
2. Check the suggested local IPv4 address. Change it if you use a different network adapter.
3. Copy each device's pairing code to the other device. Paste it into the pairing field.
4. Compare the displayed 64-character fingerprint with the fingerprint in the other device's code through a trusted channel. Confirm it on both computers.
5. Select Pair and start receiving on each computer. Wait for Ready to receive.
6. Open Settings on both computers. On the host, use its Wi-Fi IPv4 address and port 9101 (for example 192.168.1.101:9101). On the other computer, use the same host address.
7. Select Host test. When Veil reports Ready, select Join and run tests on the other computer.

The authenticated connection coordinates 13 checks. Both devices exchange messages and synthetic files of 0, 4 KiB and 64 MiB. Each receiver verifies the bytes and SHA-256. Each receiver returns the digest through the encrypted session.

In each direction, a separate connection tests rejection of an incorrect fingerprint. A second test sends one file chunk and closes the connection. The receiver checks that it received partial data and removed the temporary file. Both devices cancel an idle listener and bind its port again. Both peers exchange a completion receipt after all checks pass.

Reports save automatically in Veil's application data folder under LAN-Reports. Select Export verification report to obtain a copy. Send the reports with confirmation that you used two physical Windows computers. Failed and cancelled runs also save reports. Use Cancel to terminate a waiting or running verification.

Both reports contain the same session identifier and combined results for all 13 checks. Each report also contains both computer names and the observed connection addresses. Physical LAN verification requires physical device evidence. Windows Firewall and Wi-Fi client isolation can prevent connectivity.
