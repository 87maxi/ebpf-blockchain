# eBPF Blockchain - Architecture Decision Records

This directory contains Architecture Decision Records (ADRs) that document significant architectural decisions in the eBPF Blockchain project.

## 📋 Overview

ADR (Architecture Decision Record) is a text file which contains a concise description of a significant architectural decision, the context for that decision, and its consequences. This practice helps track important design choices and the reasoning behind them.

## 📁 Available Records

| ID | Topic | Decision | Status |
|----|-------|----------|--------|
| ADR-001 | eBPF Framework | Aya framework selection | ✅ Accepted |
| ADR-002 | Logging | Structured JSON logging | ✅ Accepted |
| ADR-003 | Database | RocksDB for persistence | ✅ Accepted |

## 🔗 References

- [adr/001-ebpf-framework.md](./001-ebpf-framework.md) - eBPF framework selection
- [adr/002-logging.md](./002-logging.md) - Structured logging approach
- [adr/003-database.md](./003-database.md) - Database technology choice

## 📝 Writing ADRs

### When to Create an ADR

- **Significant Architectural Change** - When making decisions that affect system architecture
- **Technology Selection** - When choosing between multiple technology options
- **Design Pattern** - When implementing a specific design pattern with long-term impact

### ADR Structure

Each ADR should contain:

1. **Title** - Clear, descriptive title
2. **Status** - Proposed, Accepted, Deprecated, Superseded
3. **Context** - Background and situation
4. **Decision** - The actual decision made
5. **Consequences** - Positive and negative outcomes
6. **References** - Related documents and resources

### ADR Template

```markdown
# ADR-XXX: <Title>

## Status

[Proposed | Accepted | Deprecated | Superseded]

## Context

<Description of the problem and context>

## Decision

<Description of the decision made>

## Consequences

### Positive
- <Positive outcome 1>
- <Positive outcome 2>

### Negative
- <Negative outcome 1>
- <Negative outcome 2>

## References

- [Related document 1](link)
- [Related document 2](link)
```

## 🔗 Related Documentation

- **[Main Index](../INDEX.md)** - Documentation index
- **[Architecture](../ARCHITECTURE.md)** - System architecture

---

**Last Updated:** 2026-12-25
