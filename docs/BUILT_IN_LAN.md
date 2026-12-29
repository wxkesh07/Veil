# Built-in LAN verification

Install v0.1.3 on both Windows devices. Load distinct identity profiles under Identity. Copy and independently confirm the other device's fingerprint in Peers. Select the confirmation checkbox on each device.

Open LAN Verification. On the host, enter its Wi-Fi IPv4 address and port (for example 192.168.1.101:9100) and click Host verification. Once Ready appears, enter that same address on the other computer and click Join and run tests.

The authenticated connection coordinates 13 checks. These include messages and empty, 4 KiB and 64 MiB synthetic files in both directions. Each receiver independently checks the received bytes and SHA-256. The receiver returns the digest through the encrypted session.

In each direction, a separate connection tests rejection of an incorrect fingerprint. A second test sends one file chunk and closes the connection. The receiver checks that it received partial data and removed the temporary file. Both devices also cancel an idle listener and bind its port again. Both peers exchange a completion receipt after all checks pass.

Reports save automatically in Veil's application data folder under LAN-Reports. Export verification report downloads a copy from the result screen. Send either successful report with confirmation of the two physical Windows devices; the matching peer report provides corroboration. Failed and cancelled runs also save reports. Use Cancel to terminate a waiting or running verification.

Each report contains the same session identifier and combined results for all 13 checks. The report includes both computer names and observed connection addresses. The physical LAN gate remains pending until actual device evidence is reviewed. Firewall and Wi-Fi client isolation may prevent connectivity.
