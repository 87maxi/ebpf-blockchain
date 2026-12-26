# eBPF Blockchain - API Documentation (Complete)

**Version:** 1.0.0  
**Last Updated:** 2026-12-26  
**Status:** Production Ready  

---

## Table of Contents

1. [Overview](#overview)
2. [Authentication](#authentication)
3. [Error Codes](#error-codes)
4. [Node API](#node-api)
5. [Block API](#block-api)
6. [Transaction API](#transaction-api)
7. [Network API](#network-api)
8. [Consensus API](#consensus-api)
9. [Security API](#security-api)
10. [Monitoring API](#monitoring-api)
11. [WebSocket API](#websocket-api)

---

## Overview

The eBPF Blockchain API provides a comprehensive REST interface for node interaction, block management, transaction processing, and network monitoring.

**Base URL:** `http://<node-host>:9091/api/v1`  
**Default Port:** 9091 (can be configured via `DEFAULT_RPC_PORT`)  
**Content-Type:** `application/json`

---

## Authentication

### Development Mode

No authentication required.

### Production Mode

Configure API key authentication:

```bash
export API_AUTH_KEY="your-production-secret-key"
```

Include in requests:

```bash
curl -H "X-API-Key: $API_AUTH_KEY" http://localhost:9091/api/v1/node/info
```

### JWT Authentication (Future)

```bash
curl -H "Authorization: Bearer <jwt-token>" http://localhost:9091/api/v1/node/info
```

---

## Error Codes

### HTTP Status Codes

| Code | Name | Description |
|------|------|-------------|
| 200 | OK | Request successful |
| 201 | Created | Resource created successfully |
| 202 | Accepted | Request accepted for processing |
| 204 | No Content | Request successful, no content returned |
| 400 | Bad Request | Invalid request format or parameters |
| 401 | Unauthorized | Authentication required |
| 403 | Forbidden | Insufficient permissions |
| 404 | Not Found | Resource not found |
| 409 | Conflict | Resource conflict (e.g., duplicate transaction) |
| 422 | Unprocessable Entity | Valid request, cannot process (e.g., invalid signature) |
| 429 | Too Many Requests | Rate limit exceeded |
| 500 | Internal Server Error | Server-side error |
| 503 | Service Unavailable | Service temporarily unavailable |

### API Error Response Format

```json
{
  "error": {
    "code": "INVALID_TRANSACTION",
    "message": "Transaction signature verification failed",
    "details": {
      "transaction_id": "tx_123456",
      "validator_id": "validator_789",
      "reason": "Signature does not match public key"
    },
    "timestamp": "2026-12-26T10:30:00Z",
    "request_id": "req_abc123"
  }
}
```

### Error Codes Reference

| Code | Category | Description |
|------|----------|-------------|
| `INVALID_REQUEST` | Client | Malformed request body or query parameters |
| `UNAUTHORIZED` | Auth | Missing or invalid authentication |
| `FORBIDDEN` | Auth | User lacks required permissions |
| `NOT_FOUND` | Resource | Specified resource does not exist |
| `DUPLICATE_RESOURCE` | Conflict | Resource already exists |
| `INVALID_TRANSACTION` | Transaction | Transaction validation failed |
| `INVALID_SIGNATURE` | Security | Cryptographic signature invalid |
| `INVALID_BLOCK` | Block | Block structure or validation failed |
| `QUORUM_UNREACHABLE` | Consensus | Cannot reach consensus quorum |
| `TIMEOUT_EXPIRED` | Timeout | Operation timeout exceeded |
| `MEMPOOL_FULL` | Resource | Transaction pool is full |
| `DUPLICATE_NONCE` | Transaction | Transaction nonce already used |
| `INSUFFICIENT_STAKE` | Validator | Insufficient stake for validator |
| `SLASHING_ACTIVE` | Security | Validator under slashing penalty |
| `CHAIN forks` | Consensus | Multiple conflicting chains detected |
| `SYNC_IN_PROGRESS` | Network | Node currently syncing |
| `INVALID_CONFIG` | Configuration | Invalid node configuration |
| `MEMORY_LIMIT` | Resource | Memory limit exceeded |
| `RATE_LIMIT_EXCEEDED` | Rate Limit | Too many requests in time window |
| `SERVICE_UNAVAILABLE` | Service | Service temporarily unavailable |

---

## Node API

### GET /api/v1/node/info

Get comprehensive node information.

**Response:**
```json
{
  "node_id": "12D3KooW...",
  "version": "1.0.0",
  "build_timestamp": "2026-12-26T00:00:00Z",
  "uptime_seconds": 3600,
  "peers_connected": 5,
  "blocks_proposed": 42,
  "blocks_validated": 128,
  "transactions_processed": 256,
  "current_height": 42,
  "is_validator": true,
  "stake": 10000,
  "reputation_score": 0.95,
  "consensus_state": "commit",
  "last_block_time": "2026-12-26T10:00:00Z",
  "network": "mainnet"
}
```

**Error Codes:** None (always succeeds)

### GET /api/v1/node/health

Node health check endpoint.

**Response:**
```json
{
  "status": "healthy",
  "uptime_seconds": 3600,
  "memory_usage_mb": 256,
  "cpu_usage_percent": 15.5,
  "disk_usage_mb": 1024,
  "peer_count": 5,
  "sync_progress": 100.0,
  "consensus_active": true
}
```

**Status Values:**
- `healthy`: All systems operational
- `degraded`: Some non-critical issues
- `unhealthy`: Critical issues detected
- `syncing`: Node is currently syncing

### POST /api/v1/node/restart

Restart the node gracefully.

**Request:**
```json
{
  "graceful": true,
  "timeout_seconds": 30
}
```

**Error Codes:**
- `SERVICE_UNAVAILABLE`: Node cannot be restarted

---

## Block API

### GET /api/v1/blocks/latest

Get the latest block.

**Response:**
```json
{
  "block": {
    "height": 42,
    "hash": "abc123...",
    "parent_hash": "def456...",
    "timestamp": 1735176000,
    "proposer": "validator_123",
    "transactions": [
      {
        "id": "tx_abc123",
        "type": "transfer",
        "amount": 100
      }
    ],
    "signatures": [
      {
        "validator": "validator_123",
        "signature": "sig_xyz789"
      }
    ],
    "total_validators": 10,
    "quorum_votes": 7
  }
}
```

### GET /api/v1/blocks/{height}

Get block by height.

**Path Parameters:**
- `height`: Block height (u64)

**Error Codes:**
- `NOT_FOUND`: Block does not exist
- `INVALID_BLOCK`: Block corrupted

### GET /api/v1/blocks/{hash}

Get block by hash.

**Path Parameters:**
- `hash`: Block hash (hex string)

### POST /api/v1/blocks/propose

Propose a new block (validator only).

**Request:**
```json
{
  "height": 43,
  "transactions": ["tx_abc123", "tx_def456"],
  "proposer": "validator_123"
}
```

**Error Codes:**
- `NOT_VALIDATOR`: Caller is not a validator
- `INVALID_BLOCK`: Block structure invalid
- `QUORUM_UNREACHABLE`: Cannot form quorum

### GET /api/v1/blocks/{height}/signatures

Get signatures for a block.

**Error Codes:**
- `NOT_FOUND`: Block does not exist
- `INVALID_BLOCK`: Block has no signatures

---

## Transaction API

### POST /api/v1/transactions

Submit a new transaction.

**Request:**
```json
{
  "type": "transfer",
  "from": "addr_abc123",
  "to": "addr_def456",
  "amount": 100,
  "nonce": 42,
  "signature": "sig_xyz789",
  "fee": 1
}
```

**Response:**
```json
{
  "transaction_id": "tx_abc123",
  "status": "pending",
  "mempool_position": 5,
  "estimated_confirmation_time": "30s"
}
```

**Error Codes:**
- `INVALID_TRANSACTION`: Transaction format invalid
- `INVALID_SIGNATURE`: Signature verification failed
- `DUPLICATE_NONCE`: Nonce already used
- `INSUFFICIENT_FEE`: Transaction fee too low
- `MEMPOOL_FULL`: Transaction pool full
- `RATE_LIMIT_EXCEEDED`: Too many transactions

### GET /api/v1/transactions/{id}

Get transaction by ID.

**Path Parameters:**
- `id`: Transaction ID

**Response:**
```json
{
  "id": "tx_abc123",
  "type": "transfer",
  "from": "addr_abc123",
  "to": "addr_def456",
  "amount": 100,
  "nonce": 42,
  "status": "confirmed",
  "block_height": 42,
  "timestamp": "2026-12-26T10:00:00Z",
  "fee": 1,
  "confirmations": 5
}
```

**Status Values:**
- `pending`: Transaction in mempool
- `confirmed`: Transaction included in block
- `failed`: Transaction rejected
- `expired`: Transaction nonce expired

**Error Codes:**
- `NOT_FOUND`: Transaction does not exist

### DELETE /api/v1/transactions/{id}/cancel

Cancel a pending transaction.

**Error Codes:**
- `NOT_FOUND`: Transaction not found or already confirmed
- `CANNOT_CANCEL`: Transaction cannot be cancelled

---

## Network API

### GET /api/v1/network/peers

Get connected peers.

**Query Parameters:**
- `transport`: Filter by transport (QUIC, TCP)
- `validator`: Filter by validator status (true/false)

**Response:**
```json
{
  "peers": [
    {
      "peer_id": "12D3KooW...",
      "address": "/ip4/192.168.1.100/tcp/9000",
      "transport": "QUIC",
      "latency_ms": 5.2,
      "is_validator": true,
      "blocks_proposed": 42,
      "blocks_validated": 128,
      "reputation_score": 0.95
    }
  ],
  "total": 5,
  "validators": 3,
  "normal_nodes": 2
}
```

### GET /api/v1/network/connections

Get active connections.

**Response:**
```json
{
  "connections": [
    {
      "peer_id": "12D3KooW...",
      "direction": "inbound",
      "established_at": "2026-12-26T09:00:00Z",
      "bytes_sent": 1024,
      "bytes_received": 2048,
      "status": "active"
    }
  ]
}
```

### POST /api/v1/network/blacklist

Blacklist a peer.

**Request:**
```json
{
  "peer_id": "12D3KooW...",
  "reason": "malicious_behavior",
  "duration_seconds": 3600
}
```

**Error Codes:**
- `NOT_FOUND`: Peer not connected
- `INVALID_REASON`: Invalid blacklist reason

### POST /api/v1/network/unblacklist

Remove peer from blacklist.

---

## Consensus API

### GET /api/v1/consensus/state

Get current consensus state.

**Response:**
```json
{
  "current_state": "precommit",
  "height": 42,
  "round": 0,
  "proposal": {
    "block_hash": "abc123...",
    "proposer": "validator_123",
    "proposed_at": "2026-12-26T10:00:00Z"
  },
  "votes": {
    "prevotes": 7,
    "precommits": 5,
    "required": 7
  },
  "timeout_remaining_ms": 2500
}
```

**State Values:**
- `propose`: Block proposal phase
- `prevote`: Pre-vote phase
- `precommit`: Pre-commit phase
- `commit`: Commit phase
- `timeout`: Timeout occurred
- `viewchange`: View change in progress

### GET /api/v1/consensus/votes/{height}

Get votes for a specific height.

**Error Codes:**
- `NOT_FOUND`: Height does not exist

### GET /api/v1/consensus/quorum

Get quorum status.

**Response:**
```json
{
  "height": 42,
  "total_validators": 10,
  "required_quorum": 7,
  "current_votes": 5,
  "quorum_percentage": 71.4,
  "validators_voting": ["validator_1", "validator_2", ...],
  "quorum_reached": false
}
```

### POST /api/v1/consensus/prevote

Submit a pre-vote (validator only).

**Request:**
```json
{
  "height": 42,
  "block_hash": "abc123...",
  "vote": true,
  "validator_id": "validator_123",
  "signature": "sig_xyz789"
}
```

**Error Codes:**
- `NOT_VALIDATOR`: Caller not a validator
- `INVALID_SIGNATURE`: Vote signature invalid
- `HEIGHT_MISMATCH`: Height does not match current round

### POST /api/v1/consensus/precommit

Submit a pre-commit (validator only).

**Request:**
```json
{
  "height": 42,
  "block_hash": "abc123...",
  "validator_id": "validator_123",
  "signature": "sig_xyz789"
}
```

---

## Security API

### GET /api/v1/security/status

Get security status.

**Response:**
```json
{
  "security_level": "high",
  "constant_time_operations": true,
  "secure_rng_enabled": true,
  "memory_sanitization": true,
  "timing_protection": "high",
  "auditor": {
    "total_operations": 100000,
    "operations_since_rotation": 5000,
    "leakage_attempts": 0,
    "timing_anomalies": 0,
    "invalid_params_attempts": 0
  },
  "compliance_status": "compliant"
}
```

**Error Codes:** None

### POST /api/v1/security/rotate-keys

Rotate encryption keys (admin only).

**Request:**
```json
{
  "force": false,
  "backup": true
}
```

**Error Codes:**
- `FORBIDDEN`: Admin privileges required
- `INSUFFICIENT_OPERATIONS`: Not enough operations to rotate

### GET /api/v1/security/audit

Get security audit log.

**Query Parameters:**
- `limit`: Maximum entries (default: 100)
- `offset`: Pagination offset

**Response:**
```json
{
  "entries": [
    {
      "timestamp": "2026-12-26T10:00:00Z",
      "event": "key_rotation",
      "level": "info",
      "details": {
        "key_id": "key_abc123"
      }
    }
  ],
  "total": 1000,
  "limit": 100,
  "offset": 0
}
```

### GET /api/v1/security/threats

Get detected threats.

**Response:**
```json
{
  "threats": [
    {
      "id": "threat_123",
      "type": "timing_attack",
      "severity": "high",
      "detected_at": "2026-12-26T10:00:00Z",
      "source_ip": "192.168.1.100",
      "description": "Potential timing attack detected",
      "status": "investigating"
    }
  ],
  "total": 1
}
```

**Severity Levels:**
- `low`: Minor security concern
- `medium`: Moderate security concern
- `high`: Critical security concern
- `critical`: Immediate action required

---

## Monitoring API

### GET /api/v1/metrics/prometheus

Prometheus metrics endpoint.

**Response:** Prometheus-formatted metrics

### GET /api/v1/metrics/summary

Get metrics summary.

**Response:**
```json
{
  "blocks_per_second": 1.5,
  "transactions_per_second": 10.2,
  "average_block_time_ms": 666,
  "average_confirmation_time_ms": 2000,
  "mempool_size": 100,
  "peer_count": 5,
  "validator_count": 3,
  "consensus_participation": 0.95
}
```

### GET /api/v1/metrics/histograms

Get metric histograms.

**Response:**
```json
{
  "block_time": {
    "min_ms": 500,
    "max_ms": 2000,
    "p50_ms": 600,
    "p90_ms": 800,
    "p99_ms": 1500
  },
  "transaction_confirmation": {
    "min_ms": 1000,
    "max_ms": 5000,
    "p50_ms": 2000,
    "p90_ms": 3000,
    "p99_ms": 4500
  }
}
```

---

## WebSocket API

### WSS /api/v1/ws

WebSocket endpoint for real-time updates.

### Connection

```bash
wss://localhost:9092/api/v1/ws?token=<jwt-token>
```

### Subscriptions

#### subscribe blocks

Subscribe to new block notifications.

```json
{
  "action": "subscribe",
  "channel": "blocks"
}
```

#### subscribe transactions

Subscribe to transaction events.

```json
{
  "action": "subscribe",
  "channel": "transactions",
  "filters": {
    "from": "addr_abc123"
  }
}
```

#### subscribe consensus

Subscribe to consensus state changes.

```json
{
  "action": "subscribe",
  "channel": "consensus"
}
```

### Responses

#### Block notification

```json
{
  "type": "block",
  "data": {
    "height": 42,
    "hash": "abc123...",
    "timestamp": "2026-12-26T10:00:00Z"
  }
}
```

#### Transaction notification

```json
{
  "type": "transaction",
  "data": {
    "id": "tx_abc123",
    "status": "confirmed",
    "block_height": 42
  }
}
```

#### Consensus notification

```json
{
  "type": "consensus",
  "data": {
    "state": "commit",
    "height": 42,
    "round": 0
  }
}
```

---

## Rate Limiting

### Default Limits

| Endpoint | Requests/minute | Requests/hour |
|----------|-----------------|---------------|
| All endpoints | 60 | 1000 |
| /api/v1/transactions | 30 | 500 |
| /api/v1/consensus | 120 | 2000 |
| WebSocket | Unlimited | Unlimited |

### Rate Limit Headers

```bash
X-RateLimit-Limit: 60
X-RateLimit-Remaining: 45
X-RateLimit-Reset: 1735176060
```

### Rate Limit Response

```json
{
  "error": {
    "code": "RATE_LIMIT_EXCEEDED",
    "message": "Rate limit exceeded. Try again in 30 seconds.",
    "retry_after": 30
  }
}
```

---

## Versioning

### API Versions

| Version | Status | Endpoints |
|---------|--------|-----------|
| v1 | Current | /api/v1/* |
| v2 | Planned | /api/v2/* |

### Deprecation Policy

- API versions deprecated 6 months before removal
- Deprecation announced 3 months in advance
- Migration guide provided

---

## Security Considerations

### Input Validation

All API inputs are validated for:
- Type correctness
- Length limits
- Format compliance
- XSS prevention
- SQL injection prevention

### Output Sanitization

All API outputs are:
- JSON-encoded
- Escaped for XSS
- Sanitized for special characters
- Limited in size

### CORS Configuration

Default CORS settings:
```json
{
  "allowed_origins": ["*"],
  "allowed_methods": ["GET", "POST", "DELETE"],
  "allowed_headers": ["Content-Type", "X-API-Key"],
  "max_age": 86400
}
```

---

## Changelog

### v1.0.0 (2026-12-26)
- Initial API specification
- All endpoints documented
- Error codes defined
- WebSocket API added
- Security API added

---

**Author:** eBPF Blockchain Laboratory  
**License:** Apache-2.0 OR GPL-2.0
