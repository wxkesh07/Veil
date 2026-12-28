# Built-in LAN verification

Install v0.1.2 on both Windows devices. Load distinct identity profiles under Identity. Copy and independently confirm the other device's fingerprint in Peers, then tick the confirmation checkbox on each.

Open LAN Verification. On the host, enter its Wi-Fi IPv4 address and port (for example 192.168.1.101:9100) and click Host verification. Once Ready appears, enter that same address on the other computer and click Join and run tests.

The authenticated connection automatically coordinates empty, 4 KiB and 8 MiB synthetic files in both directions. Each receiver independently generates the expected content, checks received bytes and SHA-256, and returns the digest through the encrypted session. Both peers exchange a completion receipt. Each report contains the same session identifier and combined six hash results.

Reports save automatically in Veil's application data folder under LAN-Reports. Export verification report downloads a copy from the result screen. Send either successful report with confirmation of the two physical Windows devices; the matching peer report provides corroboration. Failed and cancelled runs also save reports. Use Cancel to terminate a waiting or running verification.

The built-in suite verifies authenticated exchange and file integrity. The PowerShell kit additionally probes incorrect pins and interrupted transfer cleanup. Running this feature alone does not complete every release criterion. The physical LAN gate remains pending until actual device evidence is reviewed. Firewall and Wi-Fi client isolation may prevent connectivity.
