# Sure-Gen

Decentralized insurance protocol for AI-generated content quality assurance.

## Overview

Sure-Gen provides a trustless insurance framework where users can claim refunds when verified prompt-output pairs fail quality standards. Each policy, inference, and claim is recorded on an immutable blockchain ledger.

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Insurance Flow                           │
└─────────────────────────────────────────────────────────────────┘

  User                Protocol                AI Model           Validators
   │                     │                      │                    │
   │  1. Submit Prompt   │                      │                    │
   │ ───────────────────>│                      │                    │
   │                     │                      │                    │
   │  2. Pay Premium     │                      │                    │
   │ ───────────────────>│                      │                    │
   │                     │  Create Policy       │                    │
   │                     │  Record on Chain     │                    │
   │                     │ ─────────────────────>                    │
   │                     │                      │                    │
   │                     │  3. Send Prompt      │                    │
   │                     │ ─────────────────────>                    │
   │                     │                      │                    │
   │                     │  4. Return Output    │                    │
   │                     │ <─────────────────────                    │
   │                     │                      │                    │
   │                     │  5. Validate Quality │                    │
   │                     │ ─────────────────────────────────────────>│
   │                     │                      │                    │
   │                     │  6. Confirm/Reject   │                    │
   │                     │ <─────────────────────────────────────────│
   │                     │                      │                    │
   │  7. Claim Payout    │                      │                    │
   │ <───────────────────│                      │                    │
   │  (if quality < 75)  │                      │                    │
   │                     │  Record Claim        │                    │
   │                     │  on Chain            │                    │
   └─────────────────────┴──────────────────────┴────────────────────┘
```

## Blockchain Structure

Each block contains:

```
Block {
    index: u64,
    timestamp: DateTime,
    prev_hash: String,
    hash: String (SHA-256),
    data: BlockData
}

BlockData variants:
  - PolicyCreated { policy_id, prompt_hash, premium }
  - InferenceCompleted { policy_id, output_hash, quality_score }
  - ClaimSubmitted { policy_id, payout_amount, reason }
```

Chain validation ensures:
- Each block's hash matches its computed SHA-256
- Each block references the previous block's hash
- No tampering with historical records

## Quality Assessment

Validators evaluate output quality based on:

| Criterion | Weight | Description |
|-----------|--------|-------------|
| Relevance | 30% | Prompt keywords appear in output |
| Length | 20% | Output falls within reasonable token range |
| Coherence | 20% | Contains complete sentences |
| Completeness | 30% | Addresses prompt intent |

Threshold: 75/100 (below this triggers claim eligibility)

## Quick Start

### Prerequisites

- Rust 1.70+
- Cargo

### Run Server

```bash
cd sure-gen
cargo run --bin server
```

Access the interface at http://localhost:8080

### Run CLI Demo

```bash
cargo run --example insurance_flow
```

## API Endpoints

### Create Policy

```
POST /api/policy
Body: { "prompt": "string", "premium": 100 }
Response: { "id": 1, "premium": 100, "status": "Active" }
```

### Submit Inference

```
POST /api/inference
Body: { "policy_id": 1, "output": "string", "token_count": 50 }
Response: { "valid": true, "message": "Quality validated" }
```

### View Blockchain

```
GET /api/chain
Response: {
  "length": 5,
  "valid": true,
  "blocks": [...]
}
```

## Project Structure

```
sure-gen/
├── Cargo.toml
├── README.md
├── static/
│   └── index.html          # Web interface
├── examples/
│   └── insurance_flow.rs   # CLI demo
└── src/
    ├── lib.rs              # Library exports
    ├── models.rs           # Data structures
    ├── blockchain.rs       # Chain implementation
    ├── contract.rs         # Policy management
    ├── validator.rs        # Quality scoring
    ├── insurance.rs        # Core engine
    └── bin/
        └── server.rs       # Web server
```

## Economic Model

### Premium Formula

```
Premium = BaseCost × RiskMultiplier

BaseCost = TokenCount × PerTokenPrice
RiskMultiplier = 1 + HistoricalClaimRate
```

### Solvency Condition

Protocol remains solvent when:
```
Total Premiums ≥ Total Payouts + OperatingCosts
```

Assumption: Valid claims < 15% of total invocations for production models.

## Implementation Details

### Hash Function

SHA-256 for all blockchain hashes:
- Prompt hashing
- Output fingerprinting
- Block chaining

### Data Immutability

Once recorded on chain:
- Policies cannot be modified
- Inference results are permanent
- Claims are auditable

### Validation Consensus

Current implementation: Single-validator quality scoring

Future: Multi-validator consensus with reputation weighting

## Development

### Build

```bash
cargo build --release
```

### Test

```bash
cargo test
```

### Lint

```bash
cargo clippy
cargo fmt
```

## Roadmap

- [ ] Multi-signature validation for high-value policies
- [ ] Reputation-weighted validator voting
- [ ] Cross-model insurance compatibility
- [ ] Automated secondary-AI quality scoring
- [ ] Smart contract integration (EVM/Solana)

## Research Paper

If you use this in academic work, please cite:

```bibtex
@software{suregen2024,
  title = {Sure-Gen: Decentralized Insurance Protocol for AI-Generated Content},
  author = {Your Name},
  year = {2024},
  url = {https://github.com/yourusername/sure-gen}
}
```

## License

MIT

## Contributing

Contributions welcome. Please open an issue or submit a pull request.
