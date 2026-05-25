# SolFortune Program

Solana on-chain program for processing platform payments. This program provides a standardized payment interface for the SolFortune ecosystem.

## Program ID

```
C1xK6TNwvjfKhDR2CySc5riFxP5VL6WKCVxAiztVPd8c
```

## Overview

The `process_payment` instruction enables secure SOL transfers between users and platform accounts. Built with Anchor framework for reliability and security.

## Instructions

### `process_payment`

Transfers SOL from payer to recipient.

**Accounts:**
| Account | Type | Writable | Signer | Description |
|---------|------|----------|--------|-------------|
| `payer` | Signer | Yes | Yes | User initiating the payment |
| `recipient` | SystemAccount | Yes | No | Platform revenue account |
| `system_program` | Program | No | No | Solana System Program |

**Arguments:**
| Arg | Type | Description |
|-----|------|-------------|
| `amount` | u64 | Payment amount in lamports |

**Events:**
| Event | Fields | Description |
|-------|--------|-------------|
| `PaymentSettled` | payer, recipient, amount, timestamp | Emitted on successful payment |

**Errors:**
| Code | Name | Message |
|------|------|---------|
| 6000 | InvalidAmount | Payment amount must be greater than zero |

## Build

```bash
# Using Anchor CLI
anchor build

# Using Docker
docker build -t solfortune-program .
docker run --rm -v $(pwd)/dist:/out solfortune-program sh -c "cp /solfortune.so /out/"
```

## Deploy

```bash
# Deploy to devnet
solana program deploy dist/solfortune.so --program-id target/deploy/solfortune-keypair.json --url devnet

# Deploy to mainnet
solana program deploy dist/solfortune.so --program-id target/deploy/solfortune-keypair.json --url mainnet-beta
```

## Security

- **Security.txt**: Included with contact information
- **Minimal design**: Single instruction, no complex logic
- **No admin functions**: No privilege escalation vectors
- **No state storage**: No user data stored on-chain
- **Open source**: Fully auditable code

## Contact

- **Email**: solfortunesolana@gmail.com
- **Website**: https://solfortune.app
- **Policy**: https://solfortune.app/privacy

## License

MIT License
