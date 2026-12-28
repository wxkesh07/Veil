# NIST ACVP key generation vectors
Extracted first case of the respective ML-KEM-768 and ML-DSA-65 parameter groups from NIST ACVP Server public test data. Retrieved from master, observed HEAD 3adf0837732eab0f801b387692b2db2166687208.
- https://github.com/usnistgov/ACVP-Server/tree/3adf0837732eab0f801b387692b2db2166687208/gen-val/json-files/ML-KEM-keyGen-FIPS203
- https://github.com/usnistgov/ACVP-Server/tree/3adf0837732eab0f801b387692b2db2166687208/gen-val/json-files/ML-DSA-keyGen-FIPS204
These publicly distributed seeds are test fixtures only. Tests compare computed public keys with expected keys. This is limited known-answer evidence, not full ACVP validation or interoperability.

Additional vectors from the same NIST commit:
- ML-KEM-768 encapsulation group 2, case 26. Deterministic public test randomness and expected ciphertext/shared secret; expanded test key used only to verify decapsulation.
- ML-DSA-65 signature verification group 3, cases 32 (valid, explicit context) and 40 (invalid, empty context).
