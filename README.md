# Partyblox

Hi mom!

## Development

### Setup

#### Environment variables

Create a `.env` file in the root of the project accoring to the `.env.example` file.

#### Jwt keys

Generate a private and public key for JWT signing and verification.

```bash
openssl genkey -algorithm Ed25519 -out private_key.pem
```

```bash
openssl pkey -in private_key.pem -pubout -out public_key.pem
```
