# Plan de Refactorización - Fase 3

**Fecha:** 16 de diciembre de 2026  
**Estado:** En ejecución  
**Objetivo:** Refactorizar archivos complejos identificados en la auditoría v4.0

---

## 📋 Resumen Ejecutivo

Se identificaron 3 archivos complejos que requieren refactoring para mejorar:
- Legibilidad
- Mantenibilidad
- Modularidad
- Complejidad ciclomática

**Objetivos de reducción:**
1. `event_loop.rs`: 960 líneas → <300 líneas
2. `config/node.rs`: 713 líneas → <300 líneas
3. `crypto/arkworks/constraints.rs`: 1,240 líneas → <600 líneas

---

## 🎯 Estrategia de Refactorización

### 1. event_loop.rs (960 líneas → target: <300)

**Problemas identificados:**
- Single Responsibility Violation: múltiples responsabilidades en un solo archivo
- Funciones demasiado largas (handle_vote: 200+ líneas)
- Lógica de consensus mezclada con manejo de mensajes
- Dificultad para testing unitario

**Estrategia:**
```
src/p2p/
├── event_loop.rs (main loop, <150 líneas)
├── handlers/
│   ├── mod.rs (re-exports)
│   ├── vote_handler.rs (handle_vote, check_consensus_timeout)
│   ├── tx_handler.rs (handle_tx_proposal, handle_signed_vote)
│   ├── encrypted_handler.rs (handle_encrypted_message)
│   └── malicious_handler.rs (handle_malicious_message)
└── consensus/
    ├── mod.rs (re-exports)
    ├── quorum.rs (quorum logic, validation)
    └── timeout.rs (timeout management)
```

**Cambios específicos:**
- Extraer `handle_vote` → `vote_handler.rs`
- Extraer `handle_tx_proposal` → `tx_handler.rs`
- Extraer `check_consensus_timeout` → `consensus/timeout.rs`
- Extraer quorum logic → `consensus/quorum.rs`
- Extraer `handle_encrypted_message` → `encrypted_handler.rs`
- Extraer `handle_malicious_message` → `malicious_handler.rs`

---

### 2. config/node.rs (713 líneas → target: <300)

**Problemas identificados:**
- Tipos de datos mezclados con lógica de negocio
- Métodos de NodeState con múltiples responsabilidades
- Dificultad para entender la estructura del nodo

**Estrategia:**
```
src/config/
├── node.rs (main types, <150 líneas)
├── types/
│   ├── mod.rs (re-exports)
│   ├── transaction.rs (Transaction, NetworkMessage)
│   ├── vote.rs (Vote, SignedVote)
│   ├── block.rs (Block, BlockSummary)
│   └── checkpoint.rs (Checkpoint, SlashingEvent)
├── state/
│   ├── mod.rs (re-exports)
│   └── node_state.rs (NodeState implementation)
└── api/
    ├── mod.rs (re-exports)
    └── responses.rs (API response types)
```

**Cambios específicos:**
- Extraer types a `types/`
- Separar `NodeState` implementation → `state/node_state.rs`
- Extraer response types → `api/responses.rs`
- Mantener `node.rs` como punto de entrada principal

---

### 3. crypto/arkworks/constraints.rs (1,240 líneas → target: <600)

**Problemas identificados:**
- Circuit definition mezcla lógica de negocio con R1CS constraints
- Código duplicado entre TransactionCircuit, VoteCircuit, BlockCircuit
- ConstraintSystemBuilder duplicado
- Dificultad para testing de circuitos individuales

**Estrategia:**
```
src/crypto/arkworks/
├── constraints.rs (main re-exports, <50 líneas)
├── circuits/
│   ├── mod.rs (re-exports)
│   ├── transaction_circuit.rs (TransactionCircuit, <150 líneas)
│   ├── vote_circuit.rs (VoteCircuit, <150 líneas)
│   └── block_circuit.rs (BlockCircuit, <200 líneas)
├── builders/
│   ├── mod.rs (re-exports)
│   └── circuit_builder.rs (ConstraintSystemBuilder, <200 líneas)
└── primitives/
    ├── mod.rs (re-exports)
    ├── equality.rs (EqualityConstraint)
    ├── inequality.rs (InequalityConstraint)
    └── less_than.rs (LessThanConstraint)
```

**Cambios específicos:**
- Extraer TransactionCircuit → `circuits/transaction_circuit.rs`
- Extraer VoteCircuit → `circuits/vote_circuit.rs`
- Extraer BlockCircuit → `circuits/block_circuit.rs`
- Consolidar ConstraintSystemBuilder → `builders/circuit_builder.rs`
- Extraer constraints primitivos → `primitives/`

---

## 📊 Métricas Esperadas

| Archivo | Actual | Target | Reducción |
|---------|--------|--------|-----------|
| event_loop.rs | 960 líneas | <300 líneas | -69% |
| config/node.rs | 713 líneas | <300 líneas | -58% |
| constraints.rs | 1,240 líneas | <600 líneas | -52% |
| **Total** | **2,913 líneas** | **<1,200 líneas** | **-59%** |

**Nuevos archivos creados:** ~12 archivos (módulos especializados)  
**Beneficio:** Mayor cohesión, menor acoplamiento, mejor testing

---

## 🔧 Pasos de Implementación

### Fase 1: Preparación (30 min)
- [ ] Documentar dependencias actuales de cada archivo
- [ ] Crear estructura de directorios nuevos
- [ ] Preparar tests de regression

### Fase 2: Refactor event_loop.rs (2 horas)
- [ ] Crear handlers/ con sub-módulos
- [ ] Crear consensus/ con sub-módulos
- [ ] Mover funciones a nuevos módulos
- [ ] Actualizar imports
- [ ] Tests de compilación

### Fase 3: Refactor config/node.rs (1.5 horas)
- [ ] Crear types/, state/, api/
- [ ] Mover tipos a sus módulos
- [ ] Separar NodeState impl
- [ ] Actualizar imports
- [ ] Tests de compilación

### Fase 4: Refactor constraints.rs (2 horas)
- [ ] Crear circuits/, builders/, primitives/
- [ ] Extraer circuitos individuales
- [ ] Consolidar builders
- [ ] Actualizar imports
- [ ] Tests de compilación

### Fase 5: Validación (30 min)
- [ ] Cargo check completo
- [ ] Cargo test
- [ ] Actualizar documentación
- [ ] Commit con cambios detallados

---

## ✅ Criterios de Aceptación

- [ ] Compilación: 0 warnings críticos
- [ ] Tests: 100% passing (regression)
- [ ] Métricas: Todas las reducciones logradas
- [ ] Documentación: Actualizada con nueva estructura
- [ ] Code review: Aprobado por el sistema

---

## 🚨 Riesgos y Mitigación

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Breaking changes | Alta | Alto | Versionar cambios, mantener compatibilidad |
| Tests rotos | Media | Medio | Crear tests específicos antes de refactor |
| Complicación >1000 líneas | Baja | Alto | Refactor incremental, validar cada paso |
| Tiempo excedido | Media | Bajo | Priorizar módulos críticos primero |

---

## 📝 Notas de Compromiso

**Commit Message Pattern:**
```
refactor(p2p): Extract event handlers to modular structure

- Split event_loop.rs into handlers/ and consensus/ modules
- Extract vote_handler, tx_handler, encrypted_handler, malicious_handler
- Extract consensus quorum logic and timeout management
- Reduce complexity from 960 to <300 lines
- Improve testability and maintainability

Closes: #audit-v4
```

**Testing Strategy:**
1. Pre-refactor: Snapshot tests actuales
2. Post-refactor: Mismos tests, verificar passing
3. Integration tests: Validar flujos completos
4. Performance tests: Verificar no regresión

---

**Plan aprobado:** ✅  
**Fecha de inicio:** 16 de diciembre de 2026  
**Tiempo estimado:** 7 horas  
**Prioridad:** Alta (identificado en auditoría v4.0)
