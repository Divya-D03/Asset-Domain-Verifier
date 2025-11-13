# Asset Domain Verifier

## Project Title
**Asset Domain Verifier** - A Soroban Smart Contract for Stellar Asset TOML Verification

## Project Description
The Asset Domain Verifier is a decentralized smart contract built on the Stellar blockchain using Soroban SDK. This tool provides a secure and transparent way to verify and display TOML file information for Stellar assets. It enables asset issuers to register their assets with domain information, allowing users and applications to verify the authenticity and legitimacy of assets on the Stellar network.

The smart contract maintains a registry of verified assets, storing critical information such as asset codes, issuer addresses, domain names, and verification timestamps. This creates an immutable record of asset verification that can be queried by any participant in the network.

## Project Vision
Our vision is to enhance trust and transparency in the Stellar ecosystem by providing a reliable, decentralized mechanism for asset verification. By creating an on-chain registry of verified assets with their TOML domain information, we aim to:

- **Reduce fraud** by providing verifiable proof of asset legitimacy
- **Increase user confidence** in trading and holding Stellar assets
- **Streamline compliance** for asset issuers and exchanges
- **Create transparency** through publicly accessible verification records
- **Foster ecosystem growth** by making it easier to distinguish legitimate assets from potentially fraudulent ones

We believe that asset verification should be accessible, transparent, and immutable - principles that align perfectly with blockchain technology.

## Key Features

### 1. **Asset Verification**
- Register and verify assets with their domain TOML information
- Store asset code, issuer address, and domain in an immutable ledger
- Timestamp verification for audit trails

### 2. **Asset Information Retrieval**
- Query asset information by asset code
- Retrieve verification status, issuer details, and domain information
- Access verification timestamps for compliance purposes

### 3. **Verification Status Checker**
- Quick verification check for any asset code
- Boolean response for easy integration with applications
- Logged verification results for transparency

### 4. **Statistics Tracking**
- Monitor total number of verified assets
- Track verification trends over time
- Provide network-wide verification metrics

### 5. **Data Persistence**
- Extended TTL (Time To Live) for data longevity
- Reliable storage using Soroban's instance storage
- Protection against data loss

### 6. **Security Features**
- Prevents duplicate asset verification
- Immutable verification records
- Address-based issuer authentication

## Future Scope

### Short-term Enhancements
1. **Multi-signature Verification**
   - Implement multi-signature requirements for high-value asset verification
   - Add role-based access control for verifiers

2. **Verification Expiry**
   - Add time-bound verification with renewal mechanisms
   - Implement automated expiry notifications

3. **Batch Verification**
   - Enable bulk asset verification for asset issuers with multiple assets
   - Optimize gas costs for large-scale operations

### Medium-term Developments
4. **Integration with TOML Parsers**
   - Direct on-chain TOML parsing capabilities
   - Automated verification against actual stellar.toml files

5. **Verification Levels**
   - Introduce tiered verification (basic, standard, premium)
   - Different verification requirements for each tier

6. **Dispute Resolution**
   - Add mechanisms to challenge and resolve verification disputes
   - Implement a governance model for verification standards

### Long-term Vision
7. **Cross-chain Verification**
   - Extend verification to assets bridged from other blockchains
   - Interoperability with other asset verification systems

8. **Decentralized Verifier Network**
   - Create a network of trusted verifiers
   - Implement stake-based verification incentives

9. **API and Oracle Integration**
   - Build off-chain oracle services for real-time TOML validation
   - RESTful API for easy integration with wallets and exchanges

10. **Regulatory Compliance Features**
    - KYC/AML integration for asset issuers
    - Automated compliance reporting
    - Jurisdiction-based verification rules

11. **Analytics Dashboard**
    - Comprehensive verification analytics
    - Fraud detection algorithms
    - Network health monitoring

12. **Community Governance**
    - DAO-based governance for verification standards
    - Community voting on disputed verifications
    - Transparent decision-making processes

---

## Installation & Deployment

### Prerequisites
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Soroban CLI
cargo install --locked soroban-cli
```

### Build the Contract
```bash
soroban contract build
```

### Deploy to Testnet
```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/asset_domain_verifier.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet
```

## Usage Examples

### Verify an Asset
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --network testnet \
  -- verify_asset \
  --asset_code "USDC" \
  --issuer "<ISSUER_ADDRESS>" \
  --domain "example.com"
```

### Check Asset Information
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_asset_info \
  --asset_code "USDC"
```

### Check Verification Status
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- is_asset_verified \
  --asset_code "USDC"
```

---

## Contributing
We welcome contributions from the community! Please feel free to submit pull requests, report issues, or suggest new features.

## License
This project is licensed under the MIT License.

## Contact
For questions or support, please open an issue on our GitHub repository.

---

## Contract Details 
CAGEGIQRAL66GQTCESBBAPNKDKDUFHILA7J3E6JWQZ5ZN2NRX4743F7G
![alt text](image.png)