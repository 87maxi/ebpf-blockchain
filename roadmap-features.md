# 📚 Research Compendium: eBPF-Blockchain Laboratory
## Análisis Técnico Integral y Guía de Implementación

**Autor:** Maximiliano A. Paredes (Research Engineer)  
**Fecha:** 22 de Diciembre, 2026  
**Proyecto:** ebpf-blockchain (github.com/87maxi/ebpf-blockchain)  
**Stack:** Rust, Aya/eBPF, libp2p, RocksDB, arkworks (ZK-SNARK)

---

## 📋 Tabla de Contenidos

1. [Resumen Ejecutivo](#1-resumen-ejecutivo)
2. [Arquitectura Base del Laboratorio](#2-arquitectura-base-del-laboratorio)
3. [Auditoría Técnica Profunda](#3-auditoría-técnica-profunda)
4. [Infraestructura: LXC vs Kata Containers](#4-infraestructura-lxc-vs-kata-containers)
5. [Criptografía Avanzada: FHE vs ZK-SNARK](#5-criptografía-avanzada-fhe-vs-zk-snark)
6. [Merkle Trees: Mecanismos de Actualización](#6-merkle-trees-mecanismos-de-actualización)
7. [Implementación ZK-SNARK + Merkle](#7-implementación-zk-snark--merkle)
8. [Análisis de Solana: Turbine y Gossip](#8-análisis-de-solana-turbine-y-gossip)
9. [Almacenamiento: RocksDB vs Sled](#9-almacenamiento-rocksdb-vs-sled)
10. [Patrones de Diseño Modular](#10-patrones-de-diseño-modular)
11. [Estructura del Proyecto](#11-estructura-del-proyecto)
12. [Roadmap de Implementación](#12-roadmap-de-implementación)
13. [Referencias Técnicas](#13-referencias-técnicas)

---

## 1. Resumen Ejecutivo

Este compendio documenta la investigación realizada sobre el laboratorio **eBPF-Blockchain**, un sistema distribuido experimental que combina tres tecnologías fundamentales:

```mermaid
graph TB
    subgraph Core["Núcleo Tecnológico"]
        A[eBPF/Aya<br/>Kernel-level]
        B[libp2p<br/>P2P Networking]
        C[PoS Consensus<br/>2/3 Quorum]
    end
    
    subgraph Experimental["Capa Experimental"]
        D[ZK-SNARK<br/>arkworks]
        E[FHE<br/>tfhe-rs]
        F[Turbine<br/>Block Propagation]
    end
    
    subgraph Infra["Infraestructura"]
        G[Kata Containers<br/>MicroVM Isolation]
        H[RocksDB<br/>Storage]
        I[GLPM Stack<br/>Observability]
    end
    
    Core --> Experimental
    Experimental --> Infra
    Core --> Infra
```

### Objetivos del Research

| Objetivo | Estado | Prioridad |
|----------|--------|-----------|
| Auditoría de arquitectura existente | ✅ Completo | Alta |
| Evaluación de aislamiento (LXC → Kata) | ✅ Completo | Alta |
| Integración ZK-SNARK + Merkle | 🟡 En diseño | Crítica |
| Análisis de propagación Turbine/Gossip | ✅ Completo | Alta |
| Patrones de diseño modular | ✅ Completo | Media |

---

## 2. Arquitectura Base del Laboratorio

### 2.1 Diagrama de Contexto C4

```mermaid
C4Context
    title System Context Diagram - eBPF Blockchain Laboratory
    
    Person(operator, "Operator", "Investigador/Desarrollador")
    Person(auditor, "Security Auditor", "Auditor de seguridad")
    
    System(ebpf_lab, "eBPF Blockchain Lab", "Laboratorio experimental de blockchain con eBPF")
    
    System_Ext(lxd, "LXD/LXC", "Runtime de contenedores")
    System_Ext(ansible, "Ansible", "Automatización de despliegue")
    System_Ext(glpm, "GLPM Stack", "Grafana + Loki + Prometheus + Tempo")
    
    Rel(operator, ebpf_lab, "Despliega y monitorea")
    Rel(auditor, ebpf_lab, "Ejecuta ataques de prueba")
    Rel(ebpf_lab, lxd, "Corre en 7 nodos LXC")
    Rel(ansible, lxd, "Orquesta despliegue")
    Rel(ebpf_lab, glpm, "Envía métricas/logs/traces")
```

### 2.2 Topología de Red del Laboratorio

```mermaid
graph TB
    subgraph Host["Host Machine"]
        Bridge[lxdbr1: 192.168.2.1/24]
        Docker[Docker: GLPM Stack]
    end
    
    subgraph Validators["🟢 Validadores (3)"]
        N1[ebpf-node-1<br/>192.168.2.210<br/>P2P:50000]
        N2[ebpf-node-2<br/>192.168.2.211<br/>P2P:50001]
        N3[ebpf-node-3<br/>192.168.2.212<br/>P2P:50002]
    end
    
    subgraph Victims["🔴 Víctimas (2)"]
        V1[ebpf-victim-1<br/>192.168.2.220<br/>Seguridad reducida]
        V2[ebpf-victim-2<br/>192.168.2.221<br/>Seguridad reducida]
    end
    
    subgraph Attackers["🟡 Atacantes (2)"]
        A1[ebpf-attacker-1<br/>192.168.2.230<br/>Sybil/DDoS/Replay]
        A2[ebpf-attacker-2<br/>192.168.2.231<br/>Eclipse/Double-vote]
    end
    
    Bridge --> N1 & N2 & N3 & V1 & V2 & A1 & A2
    Docker -.scrape.-> N1 & N2 & N3
    
    A1 -.ataques.-> V1
    A2 -.ataques.-> V2
    N1 <--> N2 & N3
```

### 2.3 Capas del Sistema

```mermaid
graph TB
    subgraph Client["Client Layer"]
        CLI[CLI]
        Web[Web UI]
    end
    
    subgraph API["API Layer (Axum)"]
        HTTP[HTTP :9091]
        WS[WebSocket :9092]
        Metrics[Prometheus :9090]
    end
    
    subgraph Core["Core Layer (Rust/Tokio)"]
        subgraph eBPF["eBPF Manager"]
            XDP[XDP Filtering]
            KProbe[KProbes]
            HotReload[Hot Reload]
        end
        
        subgraph Consensus["Consensus Engine"]
            BlockCreator[Block Creator]
            VoteProcessor[Vote Processor]
            Quorum[Quorum Checker 2/3]
        end
        
        subgraph P2P["P2P Network"]
            Swarm[Swarm]
            Gossip[Gossipsub 1.1]
            DHT[Kademlia DHT]
        end
        
        subgraph Security["Security Module"]
            Sybil[Sybil Protection]
            Replay[Replay Protection]
            PeerStore[Peer Store]
        end
    end
    
    subgraph Storage["Storage Layer"]
        RocksDB[RocksDB]
        Cache[Cache Layer]
    end
    
    subgraph Kernel["Kernel Space"]
        XDP_Kernel[XDP Program]
        KProbe_Kernel[KProbes]
        Ringbuf[Ringbuf Maps]
    end
    
    CLI --> HTTP
    Web --> HTTP
    HTTP --> Core
    Core --> eBPF & Consensus & P2P & Security
    Consensus --> Storage
    P2P --> Storage
    eBPF --> Kernel
```

---

## 3. Auditoría Técnica Profunda

### 3.1 Estado Actual de Componentes

| Componente | Estado | % Completado | Observaciones |
|------------|--------|--------------|---------------|
| Módulo eBPF (XDP/KProbes) | ✅ Funcional | 90% | Hot reload operativo |
| P2P Networking (libp2p) | ✅ Funcional | 85% | Falta validación de mensajes |
| Consensus Engine | 🟡 Parcial | 30% | Sin bloques formales |
| Security Module | ✅ Funcional | 80% | Sybil/Replay operativos |
| Storage (RocksDB) | ✅ Completo | 100% | Column families definidas |
| API Layer (Axum) | ✅ Completo | 100% | 13 endpoints |
| Observability (GLPM) | ✅ Completo | 100% | 11 dashboards, 22 alertas |

### 3.2 Dependencias Críticas (Cargo.toml)

```toml
[workspace.dependencies]
# eBPF
aya = { version = "0.13.1" }
aya-ebpf = { version = "0.1.0" }

# Networking
libp2p = { version = "0.54", features = ["tcp", "dns", "quic", "gossipsub", 
         "noise", "yamux", "kad", "identify", "macros", "tokio", "mdns", 
         "request-response", "cbor"] }

# Storage
rocksdb = { version = "0.21" }

# API
axum = { version = "0.7", features = ["ws"] }
tokio = { version = "1.0", features = ["full"] }

# Criptografía (actual)
sha2 = { version = "0.10" }
ed25519-dalek = { version = "2.0" }

# Serialización
serde = { version = "1.0", features = ["derive"] }
bincode = { version = "1.3" }
```

### 3.3 Puntos Bloqueantes Identificados

```mermaid
flowchart LR
    A[Bloqueante 1:<br/>Sin estructura formal<br/>de Block] --> D[Impacto:<br/>No hay integridad<br/>verificable]
    
    B[Bloqueante 2:<br/>Sin state_root<br/>en bloques] --> D
    
    C[Bloqueante 3:<br/>Sin validación<br/>temprana en Gossipsub] --> E[Impacto:<br/>Nodo actúa como<br/>amplificador DDoS]
    
    F[Bloqueante 4:<br/>Firmas Ed25519<br/>individuales] --> G[Impacto:<br/>Verificación O(N)<br/>ineficiente]
    
    H[Bloqueante 5:<br/>SHA-256 para hashes] --> I[Impacto:<br/>Susceptible a<br/>length extension]
```

### 3.4 Recomendaciones Criptográficas

| Actual | Recomendación | Beneficio |
|--------|---------------|-----------|
| `sha2` (SHA-256) | `blake3` | 10x más rápido, resistente a length extension |
| `ed25519-dalek` | `blst` (BLS12-381) | Agregación de firmas, O(1) verificación |
| Sin VRF | VRF para sortition | Propositor impredecible, anti-DoS |
| Validación tardía | `validate_messages()` en gossipsub | Rechazo temprano de spam |

---

## 4. Infraestructura: LXC vs Kata Containers

### 4.1 Comparativa de Tecnologías de Aislamiento

```mermaid
graph TB
    subgraph LXC["LXC (Actual)"]
        L1[Namespaces]
        L2[Cgroups]
        L3[Kernel compartido]
        L4[Requiere privileged=true]
    end
    
    subgraph Kata["Kata Containers (Recomendado)"]
        K1[MicroVM por pod]
        K2[Kernel invitado]
        K3[KVM/QEMU]
        K4[CAP_BPF suficiente]
    end
    
    subgraph Firecracker["Firecracker"]
        F1[MicroVM estricta]
        F2[Kernel limitado]
        F3[eBPF problemático]
        F4[No recomendado]
    end
    
    subgraph gVisor["gVisor"]
        G1[Kernel en user-space]
        G2[Sin eBPF]
        G3[No compatible]
    end
    
    style Kata fill:#c8e6c9
    style LXC fill:#fff9c4
    style Firecracker fill:#ffcdd2
    style gVisor fill:#ffcdd2
```

### 4.2 Arquitectura Kata Containers

```mermaid
sequenceDiagram
    participant User as Usuario
    participant K8s as Kubernetes
    participant Containerd as containerd
    participant Kata as kata-runtime
    participant QEMU as QEMU/KVM
    participant Guest as Guest Kernel
    participant App as eBPF Node
    
    User->>K8s: Crear pod con runtimeClassName: kata
    K8s->>Containerd: CRI CreatePodRequest
    Containerd->>Kata: Crear sandbox
    Kata->>QEMU: Iniciar MicroVM
    QEMU->>Guest: Boot kernel invitado
    Guest->>Guest: Cargar configuración eBPF
    Guest->>App: Ejecutar binario
    App->>Guest: Cargar programa XDP
    Guest-->>App: EBPFD loaded successfully
    App->>App: Iniciar consenso P2P
```

### 4.3 Configuración Crítica para eBPF en Kata

**Kernel invitado debe tener:**
```
CONFIG_BPF=y
CONFIG_BPF_SYSCALL=y
CONFIG_BPF_JIT=y
CONFIG_XDP_SOCKETS=y
CONFIG_IKHEADERS=y
```

**Manifiesto Kubernetes:**
```yaml
apiVersion: v1
kind: Pod
metadata:
  name: ebpf-validator
spec:
  runtimeClassName: kata
  hostNetwork: true  # CRÍTICO para XDP
  containers:
  - name: ebpf-node
    image: ebpf-blockchain:latest
    securityContext:
      capabilities:
        add: ["BPF", "PERFMON", "SYS_ADMIN"]
    ports:
    - containerPort: 50000  # P2P
    - containerPort: 9090   # Metrics
```

### 4.4 Flujo de Decisión: ¿Cuándo usar cada tecnología?

```mermaid
flowchart TD
    Start([¿Necesito ejecutar eBPF?]) -->|Sí| Q1{¿Requiere aislamiento<br/>de producción?}
    Start -->|No| Docker[Docker estándar]
    
    Q1 -->|Sí| Kata[Kata Containers]
    Q1 -->|No| Q2{¿Es laboratorio/PoC?}
    
    Q2 -->|Sí| LXC[LXC con privileged]
    Q2 -->|No| DockerCap[Docker con CAP_BPF]
    
    Kata --> Note1[Mejor aislamiento<br/>Overhead: ~150MB RAM]
    LXC --> Note2[Rápido<br/>Menos seguro]
    DockerCap --> Note3[Balance<br/>Kernel 5.8+]
```

---

## 5. Criptografía Avanzada: FHE vs ZK-SNARK

### 5.1 Matriz de Decisión

```mermaid
quadrantChart
    title Privacidad vs Rendimiento On-Chain
    x-axis "Bajo Rendimiento" --> "Alto Rendimiento"
    y-axis "Privacidad Limitada" --> "Privacidad Total"
    
    quadrant-1 "ZK-SNARK"
    quadrant-2 "FHE + ZK Híbrido"
    quadrant-3 "Plaintext"
    quadrant-4 "FHE Puro"
    
    "FHE": [0.25, 0.85]
    "ZK-SNARK": [0.80, 0.70]
    "Plaintext": [0.90, 0.10]
    "Híbrido": [0.55, 0.90]
```

### 5.2 Comparativa Técnica Detallada

| Aspecto | FHE (tfhe-rs) | ZK-SNARK (arkworks) |
|---------|---------------|---------------------|
| **Tamaño de prueba** | 1-10 KB | 192-500 bytes |
| **Tiempo generación** | 30-60s | 5-30s |
| **Tiempo verificación** | 50-200ms | 5-20ms |
| **Privacidad de datos** | ✅ Total | ✅ Total |
| **Privacidad de estructura** | ✅ Total | ❌ Parcial |
| **Flexibilidad** | ✅ Alta | ⚠️ Circuitos fijos |
| **Costo on-chain** | 🔴 Muy alto | ✅ Bajo |
| **Madurez** | 🟡 Emergente | ✅ Madura |
| **Complejidad** | 🟡 Media | 🔴 Alta |

### 5.3 Flujo de Votación con FHE

```mermaid
sequenceDiagram
    participant P as Propositor
    participant V1 as Validador 1
    participant V2 as Validador 2
    participant V3 as Validador 3
    participant Agg as Aggregator (FHE)
    
    P->>P: Crear propuesta
    P->>V1,V2,V3: Broadcast propuesta (plaintext)
    
    V1->>V1: Cifrar voto: Enc(1)
    V2->>V2: Cifrar voto: Enc(0)
    V3->>V3: Cifrar voto: Enc(1)
    
    V1->>Agg: Enc(vote_1)
    V2->>Agg: Enc(vote_2)
    V3->>Agg: Enc(vote_3)
    
    Note over Agg: Suma homomórfica<br/>Enc(1) + Enc(0) + Enc(1)<br/>= Enc(2)
    
    Agg->>P: Enc(total) = Enc(2)
    P->>P: Descifrar: 2 votos sí
    P->>V1,V2,V3: Quórum alcanzado
```

### 5.4 Recomendación para tu PoC

**Enfoque híbrido:**
- **ZK-SNARK** para: verificación de inclusión Merkle, light clients, pruebas on-chain
- **FHE** para: votación privada de validadores, subastas ciegas

---

## 6. Merkle Trees: Mecanismos de Actualización

### 6.1 Anatomía de un Merkle Tree

```mermaid
graph TB
    Root["Root<br/>H(H(H(T1,T2), H(T3,T4)))"]
    
    H1["H1<br/>H(H(T1,T2), H(T3,T4))"]
    H2["H2<br/>H(H(T5,T6), H(T7,T8))"]
    
    H11["H(T1,T2)"]
    H12["H(T3,T4)"]
    H21["H(T5,T6)"]
    H22["H(T7,T8)"]
    
    T1["T1"]
    T2["T2"]
    T3["T3"]
    T4["T4"]
    T5["T5"]
    T6["T6"]
    T7["T7"]
    T8["T8"]
    
    Root --> H1 & H2
    H1 --> H11 & H12
    H2 --> H21 & H22
    H11 --> T1 & T2
    H12 --> T3 & T4
    H21 --> T5 & T6
    H22 --> T7 & T8
```

### 6.2 Mecanismos de Actualización

#### A. Actualización Naive (Reconstrucción Completa)

```mermaid
flowchart LR
    A[Árbol Original] -->|Cambia T3| B[Reconstruir TODO el árbol]
    B --> C[O(N) operaciones hash]
    C --> D[Nuevo Root]
    
    style B fill:#ffcdd2
    style C fill:#ffcdd2
```

**Problema:** Cambiar una sola hoja requiere recalcular todos los hashes.

#### B. Actualización Eficiente (Path Update)

```mermaid
flowchart LR
    A[T3 cambia a T3'] -->|Solo recalcular| B[H(T1,T2) ✓ no cambia]
    A -->|Solo recalcular| C[H(T3',T4) ← nuevo]
    C --> D[H(H(T1,T2), H(T3',T4)) ← nuevo]
    D --> E[Root' ← nuevo]
    
    style B fill:#c8e6c9
    style C fill:#fff9c4
    style D fill:#fff9c4
    style E fill:#fff9c4
```

**Complejidad:** O(log N) en lugar de O(N)

### 6.3 Implementación en Rust

```rust
use blake3::Hasher;
use std::collections::HashMap;

pub struct IncrementalMerkleTree {
    nodes: HashMap<(u32, u32), [u8; 32]>, // (level, index) -> hash
    leaves: Vec<[u8; 32]>,
    depth: u32,
}

impl IncrementalMerkleTree {
    /// Actualiza una sola hoja y recalcula solo el path afectado
    pub fn update_leaf(&mut self, index: usize, new_leaf: [u8; 32]) {
        // 1. Actualizar la hoja
        self.leaves[index] = new_leaf;
        self.nodes.insert((0, index as u32), new_leaf);
        
        // 2. Recalcular solo el path hacia el root
        let mut current_index = index;
        for level in 0..self.depth {
            let parent_index = current_index / 2;
            let sibling_index = if current_index % 2 == 0 {
                current_index + 1
            } else {
                current_index - 1
            };
            
            let left = if current_index % 2 == 0 {
                self.nodes[&(level, current_index as u32)]
            } else {
                self.nodes[&(level, sibling_index)]
            };
            
            let right = if current_index % 2 == 0 {
                self.nodes[&(level, sibling_index)]
            } else {
                self.nodes[&(level, current_index as u32)]
            };
            
            let parent_hash = self.hash_pair(&left, &right);
            self.nodes.insert((level + 1, parent_index), parent_hash);
            
            current_index = parent_index;
        }
    }
    
    fn hash_pair(&self, left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(left);
        hasher.update(right);
        *hasher.finalize().as_bytes()
    }
    
    pub fn root(&self) -> [u8; 32] {
        self.nodes[&(self.depth, 0)]
    }
}
```

### 6.4 Sparse Merkle Tree (SMT)

Para árboles con muchas hojas vacías (ej: estado de cuentas):

```mermaid
graph TB
    Root["Root<br/>H(0, H(0, H(T3, 0)))"]
    
    L1["H(0, H(T3, 0))"]
    L2["H(0, 0) = default_1"]
    
    L11["H(T3, 0)"]
    L12["H(0, 0) = default_1"]
    
    T3["T3 (cuenta 2)"]
    Zero["0 (cuenta 3 vacía)"]
    Zero0["0 (cuenta 0 vacía)"]
    Zero1["0 (cuenta 1 vacía)"]
    
    Root --> L1 & L2
    L1 --> L11 & L12
    L11 --> T3 & Zero
    L2 --> Zero0 & Zero1
    
    style L2 fill:#e0e0e0
    style L12 fill:#e0e0e0
    style Zero0 fill:#e0e0e0
    style Zero1 fill:#e0e0e0
```

**Optimización:** Los nodos vacíos se precalculan. Solo se almacenan nodos con datos.

### 6.5 Merkle Mountain Range (MMR)

Para blockchains que necesitan append-only:

```mermaid
graph TB
    subgraph "Mountain Range"
        Peak3["Peak 3<br/>H(H(H(1,2),H(3,4)),H(H(5,6),H(7,8)))"]
        Peak2["Peak 2<br/>H(H(9,10),H(11,12))"]
        Peak1["Peak 1<br/>H(13,14)"]
        Peak0["Peak 0<br/>15"]
    end
    
    subgraph "Leaves"
        L1[1] & L2[2] & L3[3] & L4[4] & L5[5] & L6[6] & L7[7] & L8[8]
        L9[9] & L10[10] & L11[11] & L12[12] & L13[13] & L14[14] & L15[15]
    end
    
    Peak3 --> L1 & L2 & L3 & L4 & L5 & L6 & L7 & L8
    Peak2 --> L9 & L10 & L11 & L12
    Peak1 --> L13 & L14
    Peak0 --> L15
```

**Ventaja:** Añadir una hoja solo requiere O(log N) operaciones, no reconstruir todo.

---

## 7. Implementación ZK-SNARK + Merkle

### 7.1 Arquitectura del Sistema ZK

```mermaid
graph TB
    subgraph Prover["Prover (Usuario)"]
        P1[Leaf privada]
        P2[Path Merkle]
        P3[Secret]
        P4[Circuito ZK]
        P5[Proof π]
        
        P1 --> P4
        P2 --> P4
        P3 --> P4
        P4 --> P5
    end
    
    subgraph Verifier["Verifier (Blockchain)"]
        V1[Proof π]
        V2[Root público]
        V3[Nullifier público]
        V4[Verifying Key]
        V5[Resultado: Válido/Inválido]
        
        V1 --> V4
        V2 --> V4
        V3 --> V4
        V4 --> V5
    end
    
    P5 --> V1
```

### 7.2 Circuito ZK para Merkle Proof

```mermaid
flowchart TD
    Start([Inputs Privados]) --> L[Leaf: commitment de tx]
    Start --> S[Secret: para nullifier]
    Start --> Path[Path: siblings del árbol]
    Start --> Bits[Path_bits: izq/der en cada nivel]
    
    Start --> PubRoot[Root público]
    Start --> PubNull[Nullifier público]
    
    L --> C1[Circuito: nullifier = hash(leaf, secret)]
    S --> C1
    C1 --> CheckNull{¿nullifier == PubNull?}
    
    L --> C2[Circuito: verificar path Merkle]
    Path --> C2
    Bits --> C2
    C2 --> ComputedRoot[Root calculado]
    CheckNull --> C2
    
    ComputedRoot --> CheckRoot{¿ComputedRoot == PubRoot?}
    PubRoot --> CheckRoot
    
    CheckRoot -->|Sí| Accept[✅ Proof válida]
    CheckRoot -->|No| Reject[❌ Proof inválida]
    CheckNull -->|No| Reject
```

### 7.3 Implementación con arkworks

```rust
use ark_bls12_381::{Bls12_381, Fr};
use ark_groth16::{Groth16, Proof, ProvingKey, VerifyingKey};
use ark_relations::r1cs::{ConstraintSynthesizer, ConstraintSystemRef, SynthesisError};
use ark_snark::SNARK;

/// Circuito ZK para verificar inclusión en Merkle Tree
pub struct MerkleProofCircuit {
    // Private inputs (witnesses)
    pub leaf: Option<Fr>,
    pub secret: Option<Fr>,
    pub path: Option<Vec<Fr>>,
    pub path_bits: Option<Vec<bool>>,
    
    // Public inputs
    pub root: Fr,
    pub nullifier: Fr,
    
    // Config
    pub depth: usize,
}

impl ConstraintSynthesizer<Fr> for MerkleProofCircuit {
    fn generate_constraints(self, cs: ConstraintSystemRef<Fr>) -> Result<(), SynthesisError> {
        // 1. Allocate private inputs
        let leaf_var = cs.new_witness_variable(|| {
            self.leaf.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let secret_var = cs.new_witness_variable(|| {
            self.secret.ok_or(SynthesisError::AssignmentMissing)
        })?;
        
        let path_vars: Vec<_> = (0..self.depth)
            .map(|i| {
                cs.new_witness_variable(|| {
                    self.path.as_ref()
                        .and_then(|p| p.get(i).copied())
                        .ok_or(SynthesisError::AssignmentMissing)
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        
        let path_bits_vars: Vec<_> = (0..self.depth)
            .map(|i| {
                cs.new_witness_variable(|| {
                    self.path_bits.as_ref()
                        .and_then(|bits| bits.get(i).map(|&b| {
                            if b { Fr::from(1u64) } else { Fr::from(0u64) }
                        }))
                        .ok_or(SynthesisError::AssignmentMissing)
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        
        // 2. Allocate public inputs
        let root_var = cs.new_input_variable(|| Ok(self.root))?;
        let nullifier_var = cs.new_input_variable(|| Ok(self.nullifier))?;
        
        // 3. Constraint: nullifier = poseidon(leaf, secret)
        let computed_nullifier = poseidon_hash_gadget(
            cs.clone(),
            leaf_var,
            secret_var,
        )?;
        cs.enforce_constraint(
            computed_nullifier.lc(),
            ark_relations::r1cs::LinearCombination::one(),
            nullifier_var.lc(),
        )?;
        
        // 4. Constraint: verificar path Merkle
        let mut current = leaf_var;
        for level in 0..self.depth {
            let sibling = path_vars[level];
            let is_right = path_bits_vars[level];
            
            // Select left/right based on path bit
            let (left, right) = select_left_right(
                cs.clone(),
                current,
                sibling,
                is_right,
            )?;
            
            // current = poseidon(left, right)
            current = poseidon_hash_gadget(cs.clone(), left, right)?;
        }
        
        // 5. Constraint: computed_root == public_root
        cs.enforce_constraint(
            current.lc(),
            ark_relations::r1cs::LinearCombination::one(),
            root_var.lc(),
        )?;
        
        Ok(())
    }
}
```

### 7.4 Flujo Completo de Transacción Privada

```mermaid
sequenceDiagram
    participant User as Usuario
    participant Wallet as Wallet
    participant Prover as Prover ZK
    participant Network as Red P2P
    participant Leader as Líder
    participant Validators as Validadores
    participant RocksDB as RocksDB
    
    User->>Wallet: Crear transacción privada
    Wallet->>Wallet: commitment = poseidon(tx_data, secret)
    Wallet->>Wallet: nullifier = poseidon(commitment, secret)
    
    Wallet->>Prover: Generar proof de inclusión
    Prover->>Prover: Construir circuito Merkle
    Prover->>Prover: Groth16.prove(circuit)
    Prover-->>Wallet: Proof π (192 bytes)
    
    Wallet->>Network: Broadcast(commitment, nullifier, proof)
    Network->>Leader: Recibir transacción
    
    Leader->>Leader: Verificar proof (5-10ms)
    Leader->>RocksDB: Verificar nullifier no usado
    Leader->>Leader: Incluir en bloque
    Leader->>RocksDB: Marcar nullifier como usado
    
    Leader->>Validators: Broadcast bloque
    Validators->>Validators: Verificar todas las proofs
    Validators->>Validators: Votar (2/3 quorum)
```

### 7.5 Poseidon Hash (Compatible con Circuitos)

```rust
/// Poseidon hash optimizado para circuitos ZK
/// Mucho más eficiente que SHA-256 dentro de un circuito
pub fn poseidon_hash_gadget(
    cs: ConstraintSystemRef<Fr>,
    left: Variable,
    right: Variable,
) -> Result<Variable, SynthesisError> {
    // Parámetros de Poseidon para BLS12-381
    let full_rounds = 8;
    let partial_rounds = 57;
    let alpha = 5;
    
    // Estado inicial: [0, left, right]
    let mut state = vec![
        cs.new_witness_variable(|| Ok(Fr::from(0u64)))?,
        left,
        right,
    ];
    
    // Full rounds iniciales
    for round in 0..full_rounds / 2 {
        // Add round constants
        for i in 0..3 {
            let constant = Fr::from(ROUND_CONSTANTS[round][i]);
            state[i] = add_constant(cs.clone(), state[i], constant)?;
        }
        
        // S-box: x^alpha
        for i in 0..3 {
            state[i] = sbox_gadget(cs.clone(), state[i], alpha)?;
        }
        
        // MDS matrix multiplication
        state = mds_multiply_gadget(cs.clone(), &state)?;
    }
    
    // Partial rounds (S-box solo en primer elemento)
    for round in 0..partial_rounds {
        // ... similar pero solo state[0] aplica S-box
    }
    
    // Full rounds finales
    // ...
    
    Ok(state[0])
}
```

---

## 8. Análisis de Solana: Turbine y Gossip

### 8.1 Arquitectura Dual de Solana

```mermaid
graph TB
    subgraph Solana["Solana Network"]
        subgraph Gossip["Gossip Protocol"]
            G1[Peer Discovery]
            G2[Votes]
            G3[Epoch Schedules]
            G4[Shred Version]
            G5[CRDT-based]
        end
        
        subgraph Turbine["Turbine Protocol"]
            T1[Block Propagation]
            T2[Shreds ~1KB]
            T3[Erasure Coding]
            T4[Tree Broadcast]
            T5[UDP-based]
        end
    end
    
    Gossip -.metadatos pequeños.-> G1 & G2 & G3 & G4
    Turbine -.bloques grandes.-> T1 & T2 & T3 & T4
    
    Gossip -->|anuncia slots| Turbine
    Turbine -->|repair requests| Gossip
```

### 8.2 Anatomía de un Shred

```mermaid
classDiagram
    class Shred {
        +slot: u64
        +index: u32
        +version: u16
        +shred_type: ShredType
        +payload: Vec~u8~
        +merkle_proof: Vec~[u8; 32]~
        +leader_signature: [u8; 64]
        +serialize() Vec~u8~
        +verify_signature() bool
        +verify_merkle() bool
    }
    
    class ShredType {
        <<enumeration>>
        Data
        Coding
    }
    
    class DataShred {
        +transaction_data: Vec~u8~
        +flags: u8
    }
    
    class CodingShred {
        +parity_data: Vec~u8~
        +num_data_shreds: u16
        +num_coding_shreds: u16
    }
    
    Shred --> ShredType
    Shred <|-- DataShred
    Shred <|-- CodingShred
```

### 8.3 Topología de Árbol Turbine

```mermaid
graph TB
    Leader["Leader<br/>(Slot N)"]
    
    subgraph Level0["Nivel 0 (Fanout = 3)"]
        N1[Validator 1]
        N2[Validator 2]
        N3[Validator 3]
    end
    
    subgraph Level1["Nivel 1"]
        N4[Validator 4]
        N5[Validator 5]
        N6[Validator 6]
        N7[Validator 7]
        N8[Validator 8]
        N9[Validator 9]
    end
    
    subgraph Level2["Nivel 2"]
        N10[Validator 10]
        N11[Validator 11]
        N12[...]
        N13[Validator N]
    end
    
    Leader -->|shreds| N1 & N2 & N3
    N1 --> N4 & N5 & N6
    N2 --> N7 & N8 & N9
    N3 --> N10 & N11 & N12
    N4 --> N13
    
    style Leader fill:#ffcdd2
    style Level0 fill:#fff9c4
    style Level1 fill:#c8e6c9
    style Level2 fill:#bbdefb
```

**Complejidad:** O(log_fanout(N)) en lugar de O(N)

### 8.4 Erasure Coding (Reed-Solomon)

```mermaid
flowchart LR
    subgraph Original["Bloque Original"]
        B[2MB de transacciones]
    end
    
    subgraph Shredding["Shredding"]
        B --> S1[Shred 0: 1KB]
        B --> S2[Shred 1: 1KB]
        B --> S3[...]
        B --> S32[Shred 31: 1KB]
    end
    
    subgraph Erasure["Erasure Coding"]
        S1 & S2 & S3 & S32 --> RS[Reed-Solomon Encoder]
        RS --> C1[Coding Shred 0]
        RS --> C2[Coding Shred 1]
        RS --> C3[...]
        RS --> C32[Coding Shred 31]
    end
    
    subgraph Recovery["Recuperación"]
        Lost[Shred 5 perdido]
        Survive[31 shreds restantes]
        Survive --> RS2[Reed-Solomon Decoder]
        RS2 --> Recovered[Shred 5 reconstruido]
    end
```

**Ratio típico:** 1:1 o 2:1 (data:coding)

### 8.5 Flujo Completo de Propagación

```mermaid
sequenceDiagram
    participant Leader as Líder
    participant L0 as Nivel 0
    participant L1 as Nivel 1
    participant L2 as Nivel 2
    participant Gossip as Gossip
    participant RocksDB as RocksDB
    
    Leader->>Leader: Ensamblar bloque + PoH
    Leader->>Leader: Dividir en shreds (1KB c/u)
    Leader->>Leader: Generar coding shreds (Reed-Solomon)
    
    Leader->>L0: Enviar shreds (UDP)
    L0->>L0: Verificar Merkle proof + firma
    L0->>RocksDB: Almacenar shreds
    L0->>L1: Reenviar shreds a hijos
    
    L1->>L1: Verificar y almacenar
    L1->>L2: Reenviar a hijos
    
    Note over L2: Nodo pierde shred #5
    L2->>Gossip: Anunciar "Me falta shred 5 del slot N"
    
    Note over L0: Otro nodo tiene shred #5
    L0->>L2: Enviar shred #5 (repair)
    
    L2->>L2: Reconstruir bloque con Reed-Solomon
    L2->>L2: Ejecutar transacciones
    L2->>Gossip: Emitir voto
```

### 8.6 Implementación Simplificada para tu PoC

```rust
use libp2p::PeerId;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Shred {
    pub slot: u64,
    pub index: u32,
    pub shred_type: ShredType,
    pub payload: Vec<u8>,
    pub merkle_proof: Vec<[u8; 32]>,
    pub leader_signature: [u8; 64],
}

pub struct TurbineService {
    fanout: usize,
    shred_size: usize,
    p2p: Arc<P2PNetwork>,
    storage: Arc<BlockchainStorage>,
}

impl TurbineService {
    /// Divide un bloque en shreds
    pub fn split_block_into_shreds(&self, block: &Block) -> Vec<Shred> {
        let block_bytes = bincode::serialize(block).unwrap();
        let num_shreds = (block_bytes.len() + self.shred_size - 1) / self.shred_size;
        
        let mut shreds = Vec::with_capacity(num_shreds);
        for i in 0..num_shreds {
            let start = i * self.shred_size;
            let end = std::cmp::min(start + self.shred_size, block_bytes.len());
            let payload = block_bytes[start..end].to_vec();
            
            shreds.push(Shred {
                slot: block.header.height,
                index: i as u32,
                shred_type: ShredType::Data,
                payload,
                merkle_proof: vec![], // Simplificado
                leader_signature: [0; 64], // Simplificado
            });
        }
        
        shreds
    }
    
    /// Broadcast en topología de árbol
    pub async fn broadcast_block(&self, block: &Block) -> Result<()> {
        let shreds = self.split_block_into_shreds(block);
        let peers = self.get_turbine_children(self.fanout).await?;
        
        for shred in shreds {
            for peer in &peers {
                self.p2p.send_shred(peer, shred.clone()).await?;
            }
        }
        
        Ok(())
    }
    
    /// Determina hijos en la topología de árbol
    async fn get_turbine_children(&self, fanout: usize) -> Result<Vec<PeerId>> {
        let all_peers = self.p2p.get_all_peers().await?;
        let my_position = self.find_my_position(&all_peers).await?;
        
        let start = (my_position + 1) * fanout;
        let end = start + fanout;
        
        Ok(all_peers.get(start..end).unwrap_or(&[]).to_vec())
    }
    
    /// Reconstruye bloque desde shreds
    pub async fn reconstruct_block(&self, slot: u64) -> Result<Block> {
        let shreds = self.storage.get_all_shreds(slot).await?;
        
        // Ordenar por índice
        let mut sorted = shreds;
        sorted.sort_by_key(|s| s.index);
        
        // Concatenar payloads
        let mut data = Vec::new();
        for shred in sorted {
            data.extend_from_slice(&shred.payload);
        }
        
        // Deserializar bloque
        let block: Block = bincode::deserialize(&data)?;
        Ok(block)
    }
}
```

---

## 9. Almacenamiento: RocksDB vs Sled

### 9.1 Comparativa Técnica

```mermaid
graph LR
    subgraph RocksDB["RocksDB"]
        R1[C++]
        R2[Column Families]
        R3[WAL]
        R4[Compaction]
        R5[Snapshots]
        R6[Usado por Solana]
    end
    
    subgraph Sled["Sled"]
        S1[Rust puro]
        S2[API ergonómica]
        S3[Transactions]
        S4[MVCC]
        S5[Más ligero]
        S6[Menos maduro]
    end
    
    style RocksDB fill:#c8e6c9
    style Sled fill:#fff9c4
```

### 9.2 Column Families en RocksDB

```mermaid
graph TB
    subgraph RocksDB["RocksDB Instance"]
        subgraph CF_Blocks["Column Family: blocks"]
            B1[block:000001]
            B2[block:000002]
            B3[block:000003]
        end
        
        subgraph CF_Shreds["Column Family: shreds"]
            S1[000001:0000]
            S2[000001:0001]
            S3[000001:0002]
            S4[000002:0000]
        end
        
        subgraph CF_Tx["Column Family: transactions"]
            T1[tx:abc123]
            T2[tx:def456]
        end
        
        subgraph CF_State["Column Family: state"]
            St1[account:alice]
            St2[account:bob]
        end
        
        subgraph CF_Meta["Column Family: metadata"]
            M1[latest_slot]
            M2[epoch_schedule]
        end
    end
```

### 9.3 Implementación con Column Families

```rust
use rocksdb::{DB, Options, ColumnFamilyDescriptor};

pub struct BlockchainStorage {
    db: DB,
}

impl BlockchainStorage {
    pub fn new(path: &str) -> Result<Self> {
        let mut opts = Options::default();
        opts.create_if_missing(true);
        opts.create_missing_column_families(true);
        
        // Definir column families
        let cfs = vec![
            ColumnFamilyDescriptor::new("blocks", Options::default()),
            ColumnFamilyDescriptor::new("shreds", Options::default()),
            ColumnFamilyDescriptor::new("transactions", Options::default()),
            ColumnFamilyDescriptor::new("state", Options::default()),
            ColumnFamilyDescriptor::new("metadata", Options::default()),
            ColumnFamilyDescriptor::new("nullifiers", Options::default()),
        ];
        
        let db = DB::open_cf_descriptors(&opts, path, cfs)?;
        Ok(Self { db })
    }
    
    pub fn save_shred(&self, shred: &Shred) -> Result<()> {
        let cf = self.db.cf_handle("shreds").unwrap();
        let key = format!("{:010}:{:010}", shred.slot, shred.index);
        let value = bincode::serialize(shred)?;
        self.db.put_cf(cf, key.as_bytes(), value)?;
        Ok(())
    }
    
    pub fn get_all_shreds(&self, slot: u64) -> Result<Vec<Shred>> {
        let cf = self.db.cf_handle("shreds").unwrap();
        let prefix = format!("{:010}:", slot);
        
        let mut shreds = Vec::new();
        let iter = self.db.prefix_iterator_cf(cf, prefix.as_bytes());
        
        for item in iter {
            let (_, value) = item?;
            let shred: Shred = bincode::deserialize(&value)?;
            shreds.push(shred);
        }
        
        Ok(shreds)
    }
    
    pub fn mark_nullifier_used(&self, nullifier: &[u8; 32]) -> Result<()> {
        let cf = self.db.cf_handle("nullifiers").unwrap();
        self.db.put_cf(cf, nullifier, &[1])?;
        Ok(())
    }
    
    pub fn is_nullifier_used(&self, nullifier: &[u8; 32]) -> Result<bool> {
        let cf = self.db.cf_handle("nullifiers").unwrap();
        Ok(self.db.get_cf(cf, nullifier)?.is_some())
    }
}
```

### 9.4 Recomendación

**Para tu PoC: Mantener RocksDB**
- ✅ Ya integrado
- ✅ Es lo que usa Solana (aprendizaje directo)
- ✅ Column families perfectas para shreds
- ✅ Snapshots útiles para debugging

---

## 10. Patrones de Diseño Modular

### 10.1 Los 5 Patrones Aplicados

```mermaid
graph TB
    subgraph L1["Nivel 1: Hexagonal"]
        H1[Domain]
        H2[Application]
        H3[Infrastructure]
    end
    
    subgraph L2["Nivel 2: Feature-Sliced"]
        F1[features/consensus]
        F2[features/privacy]
        F3[features/networking]
    end
    
    subgraph L3["Nivel 3: Event-Driven"]
        E1[EventBus]
        E2[DomainEvent]
    end
    
    subgraph L4["Nivel 4: Plugin"]
        P1[PluginRegistry]
        P2[Plugin trait]
    end
    
    subgraph L5["Nivel 5: Workspace Crates"]
        W1[ebpf-node-core]
        W2[experimental-zk]
        W3[experimental-fhe]
    end
    
    L1 --> L2
    L2 --> L3
    L3 --> L4
    L4 --> L5
```

### 10.2 Hexagonal Architecture

```mermaid
graph TB
    subgraph Domain["Domain Layer (Puro)"]
        D1[Block]
        D2[Transaction]
        D3[Vote]
        D4[BlockRepository<br/>trait]
        D5[NetworkPort<br/>trait]
        D6[CryptoVerifier<br/>trait]
    end
    
    subgraph Application["Application Layer"]
        A1[Use Cases]
        A2[Services]
    end
    
    subgraph Infrastructure["Infrastructure Layer"]
        I1[RocksDB Adapter]
        I2[libp2p Adapter]
        I3[Ed25519 Adapter]
        I4[ZK Adapter]
    end
    
    Application --> Domain
    Infrastructure --> Domain
    Domain -.define.-> D4 & D5 & D6
    Infrastructure -.implementa.-> I1 & I2 & I3 & I4
```

**Ejemplo de código:**

```rust
// Domain: ports.rs
#[async_trait]
pub trait BlockRepository: Send + Sync {
    async fn save_block(&self, block: &Block) -> Result<(), DomainError>;
    async fn get_block(&self, height: u64) -> Result<Option<Block>, DomainError>;
}

// Infrastructure: rocksdb_adapter.rs
pub struct RocksDbBlockRepository {
    db: Arc<DB>,
}

#[async_trait]
impl BlockRepository for RocksDbBlockRepository {
    async fn save_block(&self, block: &Block) -> Result<(), DomainError> {
        let cf = self.db.cf_handle("blocks").unwrap();
        let key = format!("block:{:010}", block.header.height);
        let value = bincode::serialize(block)?;
        self.db.put_cf(cf, key.as_bytes(), value)?;
        Ok(())
    }
}
```

### 10.3 Event-Driven Architecture

```mermaid
sequenceDiagram
    participant API as API Layer
    participant Consensus as Consensus
    participant EventBus as EventBus
    participant ZK as ZK Plugin
    participant Network as P2P Network
    
    API->>Consensus: submit_transaction(tx)
    Consensus->>Consensus: Procesar transacción
    Consensus->>EventBus: publish(TransactionReceived)
    
    EventBus->>ZK: notify(TransactionReceived)
    ZK->>ZK: Generar commitment
    ZK->>EventBus: publish(CommitmentGenerated)
    
    Consensus->>Consensus: Alcanzar quorum
    Consensus->>EventBus: publish(BlockCommitted)
    
    EventBus->>ZK: notify(BlockCommitted)
    ZK->>ZK: Generar proof de inclusión
    ZK->>EventBus: publish(ProofGenerated)
    
    EventBus->>Network: notify(ProofGenerated)
    Network->>Network: Broadcast proof
```

**Implementación:**

```rust
use tokio::sync::broadcast;
use serde::{Serialize, Deserialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum DomainEvent {
    TransactionReceived { tx_id: String },
    CommitmentGenerated { commitment: [u8; 32] },
    BlockCommitted { height: u64, root: [u8; 32] },
    ProofGenerated { proof: Vec<u8>, nullifier: [u8; 32] },
    QuorumReached { height: u64 },
}

pub struct EventBus {
    sender: broadcast::Sender<DomainEvent>,
}

impl EventBus {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(1000);
        Self { sender }
    }
    
    pub fn publish(&self, event: DomainEvent) {
        let _ = self.sender.send(event);
    }
    
    pub fn subscribe(&self) -> broadcast::Receiver<DomainEvent> {
        self.sender.subscribe()
    }
}
```

### 10.4 Plugin Architecture

```mermaid
classDiagram
    class Plugin {
        <<interface>>
        +name() String
        +version() String
        +init(ctx) Result
        +shutdown() Result
    }
    
    class ZkPlugin {
        -prover: MerkleProver
        -verifier: MerkleVerifier
        +init(ctx) Result
        +shutdown() Result
    }
    
    class FhePlugin {
        -key_manager: FheKeyManager
        +init(ctx) Result
        +shutdown() Result
    }
    
    class PluginRegistry {
        -plugins: HashMap~String, Box~Plugin~~
        -libraries: Vec~Library~
        +load_plugin(path) Result
        +get_plugin(name) Option~Plugin~
    }
    
    Plugin <|-- ZkPlugin
    Plugin <|-- FhePlugin
    PluginRegistry --> Plugin
```

---

## 11. Estructura del Proyecto

### 11.1 Árbol de Directorios Completo

```
ebpf-blockchain/
│
├── 📄 Cargo.toml                          # Workspace raíz
├── 📄 README.md
├── 📄 .gitignore
├── 📄 rust-toolchain.toml
│
├── 📂 crates/                             # Workspace crates
│   ├── 📂 ebpf-node-core/                # Núcleo hexagonal
│   │   ├── 📄 Cargo.toml
│   │   └── 📂 src/
│   │       ├── 📄 lib.rs
│   │       ├── 📂 domain/
│   │       │   ├── 📄 mod.rs
│   │       │   ├── 📄 ports.rs           # Traits de infraestructura
│   │       │   ├── 📄 entities/          # Block, Transaction, Vote
│   │       │   └── 📄 services/          # Lógica de negocio
│   │       └── 📂 application/
│   │           ├── 📄 mod.rs
│   │           ├── 📂 use_cases/
│   │           └── 📂 dto/
│   │
│   ├── 📂 ebpf-node-infra/               # Infrastructure adapters
│   │   ├── 📄 Cargo.toml
│   │   └── 📂 src/
│   │       ├── 📂 adapters/
│   │       │   ├── 📄 rocksdb.rs
│   │       │   ├── 📄 libp2p.rs
│   │       │   └── 📄 ed25519.rs
│   │       └── 📂 config/
│   │
│   ├── 📂 feature-consensus/             # Feature: Consenso
│   │   ├── 📄 Cargo.toml
│   │   └── 📂 src/
│   │       ├── 📂 model/
│   │       ├── 📂 api/
│   │       └── 📂 ui/
│   │
│   ├── 📂 feature-networking/            # Feature: P2P
│   │   └── ...
│   │
│   ├── 📂 feature-storage/               # Feature: Storage
│   │   └── ...
│   │
│   ├── 📂 experimental-zk/               # 🆕 ZK aislado
│   │   ├── 📄 Cargo.toml
│   │   └── 📂 src/
│   │       ├── 📂 circuit/
│   │       │   ├── 📄 merkle_proof.rs
│   │       │   └── 📄 hash_gadgets.rs
│   │       ├── 📂 prover/
│   │       ├── 📂 verifier/
│   │       └── 📂 keys/
│   │
│   └── 📂 experimental-fhe/              # 🆕 FHE aislado
│       └── ...
│
├── 📂 plugins/                            # Plugins dinámicos
│   ├── 📂 zk-plugin/
│   │   ├── 📄 Cargo.toml                 # crate-type = ["cdylib"]
│   │   └── 📂 src/
│   │       └── 📄 lib.rs                 # create_plugin() extern
│   └── 📂 fhe-plugin/
│
├── 📂 shared/                             # Código compartido
│   ├── 📂 events/                         # Event bus
│   │   └── 📂 src/
│   │       └── 📄 lib.rs
│   └── 📂 kernel/                         # Primitivas comunes
│       └── 📂 src/
│           └── 📄 lib.rs
│
├── 📂 ebpf-node/                          # Binario principal
│   ├── 📄 Cargo.toml
│   └── 📂 src/
│       ├── 📄 main.rs
│       └── 📂 ebpf/                       # eBPF manager
│
├── 📂 ebpf-node-ebpf/                     # Programas eBPF (kernel)
│   ├── 📄 Cargo.toml
│   └── 📂 src/
│       ├── 📄 main.rs
│       └── 📄 xdp_filter.rs
│
├── 📂 scripts/
│   ├── 📄 generate_zk_keys.rs
│   ├── 📄 benchmark_zk.rs
│   └── 📄 deploy.sh
│
├── 📂 zk_keys/                            # 🆕 Claves ZK (gitignored)
│   ├── 📂 depth_10/
│   └── 📂 depth_20/
│
├── 📂 fixtures/                           # 🆕 Datos de prueba
│   ├── 📂 zk/
│   └── 📂 merkle/
│
├── 📂 benches/                            # 🆕 Benchmarks
│   ├── 📄 zk_proof_generation.rs
│   └── 📄 merkle_tree_construction.rs
│
├── 📂 docs/
│   ├── 📄 ARCHITECTURE.md
│   ├── 📂 zk/
│   │   ├── 📄 ZK-OVERVIEW.md
│   │   ├── 📄 CIRCUIT-DESIGN.md
│   │   └── 📄 POSEIDON-HASH.md
│   └── 📂 adr/
│       ├── 📄 001-use-groth16.md
│       └── 📄 002-poseidon-over-sha256.md
│
├── 📂 ansible/
│   └── 📂 roles/
│       ├── 📂 lxc_node/
│       └── 📂 kata_node/                  # 🆕
│
└── 📂 monitoring/
    └── 📂 grafana/
        └── 📂 dashboards/
            └── 📄 zk-metrics.json         # 🆕
```

### 11.2 Justificación de Separación

```mermaid
flowchart TD
    Start([¿Nuevo módulo?]) --> Q1{¿Es estable o<br/>experimental?}
    
    Q1 -->|Estable| Q2{¿Es parte del<br/>núcleo?}
    Q1 -->|Experimental| Q3{¿Requiere<br/>aislamiento total?}
    
    Q2 -->|Sí| Core[crates/ebpf-node-core/]
    Q2 -->|No| Feature[crates/feature-*/]
    
    Q3 -->|Sí| Exp[crates/experimental-*/]
    Q3 -->|No| Plugin[plugins/*/]
    
    Core --> Note1[Alta estabilidad<br/>Baja volatilidad]
    Feature --> Note2[Estable<br/>Volatilidad media]
    Exp --> Note3[Volatilidad alta<br/>Aislamiento de compilación]
    Plugin --> Note4[Carga dinámica<br/>Extensibilidad]
```

---

## 12. Roadmap de Implementación

### 12.1 Diagrama de Gantt

```mermaid
gantt
    title Roadmap de Implementación ZK + Merkle + Turbine
    dateFormat  YYYY-MM-DD
    section Fase 0: Preparación
    Setup entorno Rust          :a1, 2026-12-23, 2d
    Actualizar Cargo.toml       :a2, after a1, 1d
    
    section Fase 1: Merkle Tree
    Implementar MerkleTree      :b1, after a2, 3d
    Implementar Poseidon hash   :b2, after b1, 2d
    Tests unitarios Merkle      :b3, after b2, 2d
    
    section Fase 2: ZK Circuit
    Diseñar circuito R1CS       :c1, after b3, 3d
    Implementar gadgets         :c2, after c1, 4d
    Trusted setup               :c3, after c2, 2d
    
    section Fase 3: Prover/Verifier
    Implementar prover          :d1, after c3, 3d
    Implementar verifier        :d2, after d1, 2d
    Tests de integración        :d3, after d2, 3d
    
    section Fase 4: Turbine
    Implementar Shred           :e1, after d3, 2d
    Implementar TurbineService  :e2, after e1, 4d
    Integrar con RocksDB        :e3, after e2, 2d
    
    section Fase 5: Testing
    Testing con nodos LXC       :f1, after e3, 5d
    Benchmarks                  :f2, after f1, 3d
    Documentación               :f3, after f2, 2d
```

### 12.2 Checklist de Implementación

```mermaid
flowchart TD
    subgraph Fase0["Fase 0: Preparación"]
        A1[✅ Setup Rust 1.75+]
        A2[✅ Instalar arkworks deps]
        A3[✅ Configurar workspace]
    end
    
    subgraph Fase1["Fase 1: Merkle Tree"]
        B1[⬜ Implementar tree.rs]
        B2[⬜ Implementar hash.rs Poseidon]
        B3[⬜ Tests unitarios]
        B4[⬜ Benchmarks]
    end
    
    subgraph Fase2["Fase 2: Circuito ZK"]
        C1[⬜ Diseñar MerkleProofCircuit]
        C2[⬜ Implementar gadgets Poseidon]
        C3[⬜ Generar trusted setup]
        C4[⬜ Guardar claves en zk_keys/]
    end
    
    subgraph Fase3["Fase 3: Prover/Verifier"]
        D1[⬜ Implementar MerkleProver]
        D2[⬜ Implementar MerkleVerifier]
        D3[⬜ Tests end-to-end]
    end
    
    subgraph Fase4["Fase 4: Turbine"]
        E1[⬜ Definir estructura Shred]
        E2[⬜ Implementar TurbineService]
        E3[⬜ Integrar con RocksDB column families]
        E4[⬜ Implementar repair mechanism]
    end
    
    subgraph Fase5["Fase 5: Integración"]
        F1[⬜ Integrar ZK con consensus]
        F2[⬜ Integrar Turbine con P2P]
        F3[⬜ Testing con nodos atacante/víctima]
    end
    
    Fase0 --> Fase1 --> Fase2 --> Fase3 --> Fase4 --> Fase5
```

### 12.3 Métricas de Éxito

| Métrica | Objetivo | Cómo Medir |
|---------|----------|------------|
| Tiempo de compilación del núcleo | < 1 min | `time cargo build -p ebpf-node-core` |
| Tiempo de generación de proof ZK | < 30s | Benchmark con criterion |
| Tiempo de verificación de proof | < 20ms | Benchmark con criterion |
| Tamaño de proof ZK | < 500 bytes | `bincode::serialize(&proof).len()` |
| Throughput de Turbine | > 1000 shreds/s | Benchmark con red simulada |
| Cobertura de tests | > 80% | `cargo tarpaulin` |

---

## 13. Referencias Técnicas

### 13.1 Documentación Oficial

| Tecnología | Enlace | Notas |
|------------|--------|-------|
| **arkworks** | https://arkworks.rs/ | Framework ZK en Rust |
| **Groth16** | https://docs.rs/ark-groth16 | Implementación en arkworks |
| **Poseidon Hash** | https://www.poseidon-hash.info/ | Hash para circuitos ZK |
| **libp2p** | https://docs.libp2p.io/ | Networking P2P |
| **Aya eBPF** | https://aya-rs.dev/ | eBPF en Rust |
| **RocksDB** | https://github.com/facebook/rocksdb/wiki | Column families |
| **Solana Turbine** | https://solana.com/docs/core/turbine | Propagación de bloques |
| **Kata Containers** | https://katacontainers.io/docs/ | MicroVM isolation |
| **tfhe-rs** | https://docs.zama.ai/tfhe-rs | FHE en Rust |

### 13.2 Papers Académicos

1. **"Groth16: Succinct Non-Interactive Zero Knowledge"** (Jens Groth, 2016)
   - Base teórica de Groth16
   - https://eprint.iacr.org/2016/260

2. **"Poseidon: A New Hash Function for Zero-Knowledge Proof Systems"** (Grassi et al., 2019)
   - Diseño de Poseidon para circuitos
   - https://eprint.iacr.org/2019/458

3. **"Turbine: Block Propagation in Solana"** (Solana Labs, 2020)
   - Arquitectura de propagación
   - https://solana.com/turbine-block-propagation.pdf

4. **"Reed-Solomon Erasure Coding"** (Plank, 1997)
   - Fundamentos de erasure coding
   - https://web.eecs.utk.edu/~jplank/plank/papers/CS-96-348.pdf

5. **"Fully Homomorphic Encryption
