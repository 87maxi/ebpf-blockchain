//! Incremental Merkle Tree para ZK-SNARK
//!
//! Implementación de un árbol Merkle incremental con O(log N) updates
//! Optimizado para circuitos ZK-SNARK con arkworks

use blake3::Hasher;
use std::collections::HashMap;

/// Proof de inclusión en el árbol Merkle
#[derive(Debug, Clone)]
pub struct MerkleProof {
    /// Leaf que se incluye en el proof
    pub leaf: [u8; 32],
    /// Siblings path para reconstruir root
    pub siblings: Vec<[u8; 32]>,
    /// Bits que indican dirección en cada nivel (left=0, right=1)
    pub path_bits: Vec<bool>,
    /// Index del leaf en el nivel de leaves
    pub leaf_index: u64,
}

/// Árbol Merkle incremental con actualizaciones eficientes
///
/// Este árbol permite:
/// - Actualizar una hoja en O(log N) tiempo
/// - Generar proof de inclusión
/// - Verificar proofs de inclusión
/// - Acceso eficiente a cualquier hoja
///
/// # Examples
/// ```
/// let mut tree = IncrementalMerkleTree::new(20, 1000);
/// tree.update_leaf(0, [1u8; 32]);
/// let proof = tree.get_proof(0);
/// assert!(tree.verify_proof(&proof));
/// ```
pub struct IncrementalMerkleTree {
    /// Número de niveles del árbol (depth)
    depth: u32,
    /// Números de hojas
    num_leaves: usize,
    /// Leaves del árbol
    leaves: Vec<[u8; 32]>,
    /// Nodos del árbol por nivel e índice
    /// Key: (level, index)
    nodes: HashMap<(u32, u32), [u8; 32]>,
}

impl IncrementalMerkleTree {
    /// Crear nuevo árbol Merkle incremental
    ///
    /// # Arguments
    /// * `depth` - Profundidad del árbol (típicamente 20 para 1M hojas)
    /// * `num_leaves` - Número máximo de hojas
    ///
    /// # Returns
    /// Nuevo árbol Merkle inicializado con hojas en cero
    pub fn new(depth: u32, num_leaves: usize) -> Self {
        let mut leaves = Vec::with_capacity(num_leaves);
        for _ in 0..num_leaves {
            leaves.push([0u8; 32]);
        }

        Self {
            depth,
            num_leaves,
            leaves,
            nodes: HashMap::new(),
        }
    }

    /// Crear árbol con leaves iniciales
    ///
    /// # Arguments
    /// * `depth` - Profundidad del árbol
    /// * `initial_leaves` - Leaves iniciales
    ///
    /// # Returns
    /// Árbol Merkle construido desde las leaves iniciales
    pub fn from_leaves(depth: u32, initial_leaves: Vec<[u8; 32]>) -> Self {
        let num_leaves = initial_leaves.len();
        let mut tree = Self::new(depth, num_leaves);
        tree.leaves = initial_leaves;
        
        // Construir árbol completo
        tree.build();
        tree
    }

    /// Construir el árbol desde las leaves actuales
    pub fn build(&mut self) {
        // Agregar leaves al nivel 0
        for (i, leaf) in self.leaves.iter().enumerate() {
            self.nodes.insert((0, i as u32), *leaf);
        }

        // Construir niveles superiores
        let mut current_index = 0u32;
        for level in 0..self.depth {
            let mut next_index = 0u32;
            while current_index < self.leaves.len() as u32 {
                let left = self.nodes[&(level, current_index)];
                let right = if current_index + 1 < self.leaves.len() as u32 {
                    self.nodes[&(level, current_index + 1)]
                } else {
                    [0u8; 32] // Empty leaf
                };

                let parent = Self::hash_pair(&left, &right);
                self.nodes.insert((level + 1, next_index), parent);
                next_index += 1;
                current_index += 2;
            }
            current_index = 0;
        }
    }

    /// Hash de un par de nodos (combinación left || right)
    pub fn hash_pair(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(left);
        hasher.update(right);
        *hasher.finalize().as_bytes()
    }

    /// Actualizar una leaf en O(log N) tiempo
    ///
    /// # Arguments
    /// * `index` - Index de la leaf a actualizar
    /// * `new_leaf` - Nuevo valor de la leaf
    ///
    /// # Panics
    /// Panics si index está fuera de rango
    ///
    /// # Performance
    /// - Time: O(depth) = O(log N)
    /// - Space: O(depth) nuevos nodos
    pub fn update_leaf(&mut self, index: usize, new_leaf: [u8; 32]) {
        assert!(
            index < self.num_leaves,
            "Index {} out of bounds for tree with {} leaves",
            index,
            self.num_leaves
        );

        // Actualizar leaf
        self.leaves[index] = new_leaf;

        // Actualizar en nodes
        self.nodes.insert((0, index as u32), new_leaf);

        // Recalcular path hacia root
        let mut current_index = index as u32;
        for level in 0..self.depth {
            // Determinar sibling
            let (sibling_index, is_left) = if current_index % 2 == 0 {
                (current_index + 1, true)
            } else {
                (current_index - 1, false)
            };

            // Obtener sibling (o zero si no existe)
            let sibling = if sibling_index < self.num_leaves as u32 {
                self.nodes[&(level, sibling_index)]
            } else {
                [0u8; 32]
            };

            // Obtener current node (ya actualizado si es level 0)
            let current = self.nodes[&(level, current_index)];

            // Calcular parent hash
            let parent = if is_left {
                Self::hash_pair(&current, &sibling)
            } else {
                Self::hash_pair(&sibling, &current)
            };

            // Actualizar parent
            let parent_index = current_index / 2;
            self.nodes.insert((level + 1, parent_index), parent);

            // Mover al nivel superior
            current_index = parent_index;
        }
    }

    /// Obtener proof de inclusión para una leaf
    ///
    /// # Arguments
    /// * `index` - Index de la leaf
    ///
    /// # Returns
    /// MerkleProof con siblings path y path bits
    pub fn get_proof(&self, index: usize) -> MerkleProof {
        assert!(
            index < self.num_leaves,
            "Index {} out of bounds",
            index
        );

        let mut siblings = Vec::with_capacity(self.depth as usize);
        let mut path_bits = Vec::with_capacity(self.depth as usize);
        let mut current_index = index as u32;

        for level in 0..self.depth {
            // Determinar sibling
            let (sibling_index, is_right) = if current_index % 2 == 0 {
                (current_index + 1, false)
            } else {
                (current_index - 1, true)
            };

            // Obtener sibling
            let sibling = if sibling_index < self.num_leaves as u32 {
                *self.nodes.get(&(level, sibling_index))
                    .unwrap_or(&[0u8; 32])
            } else {
                [0u8; 32]
            };

            siblings.push(sibling);
            path_bits.push(is_right);

            // Mover al padre
            current_index /= 2;
        }

        MerkleProof {
            leaf: self.leaves[index],
            siblings,
            path_bits,
            leaf_index: index as u64,
        }
    }

    /// Obtener root del árbol actual
    ///
    /// # Returns
    /// Root del árbol o [0; 32] si árbol vacío
    pub fn root(&self) -> [u8; 32] {
        if self.depth == 0 {
            return [0u8; 32];
        }

        *self.nodes.get(&(self.depth, 0))
            .unwrap_or(&[0u8; 32])
    }

    /// Obtener leaf en un index específico
    ///
    /// # Arguments
    /// * `index` - Index de la leaf
    ///
    /// # Returns
    /// Leaf o [0; 32] si index fuera de rango
    pub fn get_leaf(&self, index: usize) -> [u8; 32] {
        if index < self.num_leaves {
            self.leaves[index]
        } else {
            [0u8; 32]
        }
    }

    /// Total de hojas
    pub fn num_leaves(&self) -> usize {
        self.num_leaves
    }

    /// Depth del árbol
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// Verificar un MerkleProof
    ///
    /// # Arguments
    /// * `proof` - Proof a verificar
    /// * `expected_root` - Root esperado
    ///
    /// # Returns
    /// true si proof es válido, false en caso contrario
    pub fn verify_proof(proof: &MerkleProof, expected_root: &[u8; 32]) -> bool {
        if proof.siblings.len() != proof.path_bits.len() {
            return false;
        }

        let mut current = proof.leaf;

        for (i, sibling) in proof.siblings.iter().enumerate() {
            let (left, right) = if proof.path_bits[i] {
                // Right bit = current es izquierdo, sibling es derecho
                (current, *sibling)
            } else {
                // Left bit = current es derecho, sibling es izquierdo
                (*sibling, current)
            };

            current = Self::hash_pair(&left, &right);
        }

        &current == expected_root
    }

    /// Verificar proof contra el root actual del árbol
    pub fn verify_proof_local(&self, proof: &MerkleProof) -> bool {
        let root = self.root();
        Self::verify_proof(proof, &root)
    }

    /// Agregar nueva leaf al final del árbol
    ///
    /// # Arguments
    /// * `leaf` - Nueva leaf a agregar
    ///
    /// # Returns
    /// Index de la nueva leaf
    pub fn append(&mut self, leaf: [u8; 32]) -> usize {
        if self.num_leaves >= self.leaves.capacity() {
            panic!("Tree full, cannot append more leaves");
        }

        let index = self.leaves.len();
        self.leaves.push(leaf);
        self.update_leaf(index, leaf);
        index
    }

    /// Número actual de leaves (puede ser < num_leaves si no todas usan)
    pub fn current_leaf_count(&self) -> usize {
        // Contar leaves no nulas (simple heuristic)
        self.leaves.iter().filter(|l| *l != [0u8; 32]).count()
    }

    /// Obtener todos los indices de leaves no nulas
    pub fn non_empty_indices(&self) -> Vec<usize> {
        self.leaves
            .iter()
            .enumerate()
            .filter(|(_, l)| **l != [0u8; 32])
            .map(|(i, _)| i)
            .collect()
    }
}

// =============================================================================
// Implementación para circuitos ZK (stubs para arkworks integration)
// =============================================================================

/// Datos de prueba para circuitos ZK
#[derive(Debug, Clone)]
pub struct MerkleProofData {
    /// Leaf pública
    pub leaf: [u8; 32],
    /// Index del leaf
    pub index: u64,
}

/// Witness para circuito Merkle Proof
pub struct MerkleCircuitWitness {
    /// Leaf (pública)
    pub leaf: [u8; 32],
    /// Index del leaf
    pub index: u64,
    /// Siblings path (públicos)
    pub siblings: Vec<[u8; 32]>,
    /// Path bits (públicos)
    pub path_bits: Vec<bool>,
}

impl MerkleCircuitWitness {
    /// Crear witness desde un proof y root
    pub fn from_proof(proof: &MerkleProof, root: &[u8; 32]) -> Self {
        Self {
            leaf: proof.leaf,
            index: proof.leaf_index,
            siblings: proof.siblings.clone(),
            path_bits: proof.path_bits.clone(),
        }
    }

    /// Verificar witness localmente antes de usar en circuito
    pub fn verify(&self, expected_root: &[u8; 32]) -> bool {
        IncrementalMerkleTree::verify_proof(
            &MerkleProof {
                leaf: self.leaf,
                siblings: self.siblings.clone(),
                path_bits: self.path_bits.clone(),
                leaf_index: self.index,
            },
            expected_root,
        )
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_random_leaf(index: usize) -> [u8; 32] {
        let mut leaf = [0u8; 32];
        leaf[0] = (index % 256) as u8;
        leaf[1] = ((index / 256) % 256) as u8;
        leaf
    }

    #[test]
    fn test_tree_creation() {
        let tree = IncrementalMerkleTree::new(20, 1000);
        assert_eq!(tree.depth(), 20);
        assert_eq!(tree.num_leaves(), 1000);
        assert_eq!(tree.root(), [0u8; 32]);
    }

    #[test]
    fn test_single_leaf_update() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);
        let leaf = [1u8; 32];

        tree.update_leaf(0, leaf);

        assert_eq!(tree.get_leaf(0), leaf);
        assert_ne!(tree.root(), [0u8; 32]);
    }

    #[test]
    fn test_multiple_leaf_updates() {
        let mut tree = IncrementalMerkleTree::new(20, 100);

        // Actualizar varias leaves
        for i in 0..10 {
            let leaf = generate_random_leaf(i);
            tree.update_leaf(i, leaf);
        }

        // Verificar que todas las leaves son correctas
        for i in 0..10 {
            let expected = generate_random_leaf(i);
            assert_eq!(tree.get_leaf(i), expected);
        }

        // Verificar root cambia
        let root = tree.root();
        assert_ne!(root, [0u8; 32]);
    }

    #[test]
    fn test_proof_generation() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);

        // Actualizar una leaf
        let leaf = [42u8; 32];
        tree.update_leaf(42, leaf);

        // Obtener proof
        let proof = tree.get_proof(42);

        // Verificar proof
        assert_eq!(proof.leaf, leaf);
        assert_eq!(proof.leaf_index, 42);
        assert_eq!(proof.siblings.len(), 20);
        assert_eq!(proof.path_bits.len(), 20);

        // Verificar proof contra root
        assert!(IncrementalMerkleTree::verify_proof(&proof, &tree.root()));
    }

    #[test]
    fn test_proof_invalid_leaf() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);
        tree.update_leaf(0, [1u8; 32]);

        // Obtener proof para index 0
        let proof = tree.get_proof(0);

        // Intentar verificar con leaf incorrecta
        let mut invalid_proof = proof.clone();
        invalid_proof.leaf = [2u8; 32];

        assert!(!IncrementalMerkleTree::verify_proof(&invalid_proof, &tree.root()));
    }

    #[test]
    fn test_proof_invalid_sibling() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);
        tree.update_leaf(0, [1u8; 32]);

        let proof = tree.get_proof(0);

        // Corruptir un sibling
        let mut invalid_proof = proof.clone();
        if !invalid_proof.siblings.is_empty() {
            invalid_proof.siblings[0] = [2u8; 32];
        }

        assert!(!IncrementalMerkleTree::verify_proof(&invalid_proof, &tree.root()));
    }

    #[test]
    fn test_proof_wrong_root() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);
        tree.update_leaf(0, [1u8; 32]);

        let proof = tree.get_proof(0);

        // Verificar contra root incorrecto
        let wrong_root = [99u8; 32];
        assert!(!IncrementalMerkleTree::verify_proof(&proof, &wrong_root));
    }

    #[test]
    fn test_update_existing_leaf() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);

        // Actualizar leaf inicial
        tree.update_leaf(0, [1u8; 32]);
        let proof1 = tree.get_proof(0);
        assert!(IncrementalMerkleTree::verify_proof(&proof1, &tree.root()));

        // Actualizar mismo leaf con valor diferente
        tree.update_leaf(0, [2u8; 32]);
        let proof2 = tree.get_proof(0);

        // Nuevo proof debe ser diferente
        assert_ne!(proof1.leaf, proof2.leaf);
        assert_eq!(proof2.leaf, [2u8; 32]);

        // Nuevo proof debe verificar correctamente
        assert!(IncrementalMerkleTree::verify_proof(&proof2, &tree.root()));
    }

    #[test]
    fn test_root_consistency() {
        let mut tree = IncrementalMerkleTree::new(20, 100);

        // Root inicial debe ser zero
        assert_eq!(tree.root(), [0u8; 32]);

        // Actualizar algunas leaves
        for i in 0..10 {
            tree.update_leaf(i, generate_random_leaf(i));
        }

        // Root debe ser no-zero
        let root1 = tree.root();
        assert_ne!(root1, [0u8; 32]);

        // Actualizar más leaves
        for i in 10..20 {
            tree.update_leaf(i, generate_random_leaf(i));
        }

        // Root debe cambiar
        let root2 = tree.root();
        assert_ne!(root1, root2);

        // Todas las pruebas existentes aún deben ser válidas
        for i in 0..10 {
            let proof = tree.get_proof(i);
            assert!(IncrementalMerkleTree::verify_proof(&proof, &root2));
        }
    }

    #[test]
    fn test_merkle_circuit_witness() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);
        tree.update_leaf(42, [1u8; 32]);

        let proof = tree.get_proof(42);
        let witness = MerkleCircuitWitness::from_proof(&proof, &tree.root());

        // Witness debe verificar
        assert!(witness.verify(&tree.root()));

        // Witness con root incorrecto debe fallar
        let wrong_root = [99u8; 32];
        assert!(!witness.verify(&wrong_root));
    }

    #[test]
    #[should_panic(expected = "Index out of bounds")]
    fn test_update_out_of_bounds() {
        let mut tree = IncrementalMerkleTree::new(20, 100);
        tree.update_leaf(100, [1u8; 32]); // Debería panic
    }

    #[test]
    fn test_multiple_proofs() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);

        // Actualizar múltiples leaves
        for i in 0..50 {
            tree.update_leaf(i, generate_random_leaf(i));
        }

        // Obtener proofs para todas
        let mut proofs = Vec::new();
        for i in 0..50 {
            proofs.push(tree.get_proof(i));
        }

        // Todas las proofs deben ser válidas
        for (i, proof) in proofs.iter().enumerate() {
            assert_eq!(proof.leaf_index, i as u64);
            assert!(IncrementalMerkleTree::verify_proof(proof, &tree.root()));
        }

        // Proofs deben ser únicos
        for i in 0..proofs.len() {
            for j in (i + 1)..proofs.len() {
                if proofs[i].leaf_index != proofs[j].leaf_index {
                    assert_ne!(proofs[i].leaf, proofs[j].leaf);
                }
            }
        }
    }

    #[test]
    fn test_leaf_at_maximum_index() {
        let mut tree = IncrementalMerkleTree::new(20, 1000);

        // Actualizar leaf al final
        tree.update_leaf(999, [999u8; 32]);

        let proof = tree.get_proof(999);
        assert_eq!(proof.leaf_index, 999);
        assert_eq!(proof.leaf, [999u8; 32]);
        assert!(IncrementalMerkleTree::verify_proof(&proof, &tree.root()));
    }

    #[test]
    fn test_hash_pair() {
        let left = [1u8; 32];
        let right = [2u8; 32];

        let hash1 = IncrementalMerkleTree::hash_pair(&left, &right);
        let hash2 = IncrementalMerkleTree::hash_pair(&left, &right);

        // Hash debe ser determinístico
        assert_eq!(hash1, hash2);

        // Hash debe ser diferente para inputs diferentes
        let hash3 = IncrementalMerkleTree::hash_pair(&right, &left);
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_tree_with_known_leaves() {
        // Crear árbol con leaves conocidas
        let initial_leaves = vec![
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            [4u8; 32],
        ];

        let tree = IncrementalMerkleTree::from_leaves(4, initial_leaves.clone());

        // Verificar todas las leaves
        for (i, expected) in initial_leaves.iter().enumerate() {
            assert_eq!(tree.get_leaf(i), *expected);
        }

        // Verificar proofs
        for (i, leaf) in initial_leaves.iter().enumerate() {
            let proof = tree.get_proof(i);
            assert_eq!(proof.leaf, *leaf);
            assert!(IncrementalMerkleTree::verify_proof(&proof, &tree.root()));
        }
    }
}
