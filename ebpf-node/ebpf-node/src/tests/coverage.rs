//! Coverage tracking utilities
//!
//! Herramientas para medir y reportar coverage del código

/// Configuración de coverage
#[derive(Debug, Clone)]
pub struct CoverageConfig {
    /// Coverage target percentage (0-100)
    pub target: f64,
    /// Minimum threshold to pass CI
    pub minimum: f64,
    /// Modules to include in coverage calculation
    pub include_modules: Vec<String>,
    /// Modules to exclude from coverage calculation
    pub exclude_modules: Vec<String>,
}

impl Default for CoverageConfig {
    fn default() -> Self {
        Self {
            target: 80.0, // 80% target
            minimum: 70.0, // Minimum for CI pass
            include_modules: vec![], // Include all
            exclude_modules: vec![
                "tests".to_string(),
                "benchmarks".to_string(),
            ],
        }
    }
}

/// Stats de coverage
#[derive(Debug, Clone)]
pub struct CoverageStats {
    /// Line coverage (executed / total)
    pub line_coverage: f64,
    /// Branch coverage
    pub branch_coverage: f64,
    /// Function coverage
    pub function_coverage: f64,
    /// Total lines executed
    pub executed_lines: usize,
    /// Total lines possible
    pub total_lines: usize,
}

impl CoverageStats {
    /// Calcular coverage percentage
    pub fn percentage(&self) -> f64 {
        if self.total_lines == 0 {
            return 0.0;
        }
        (self.executed_lines as f64 / self.total_lines as f64) * 100.0
    }

    /// Verificar si pasa el threshold
    pub fn passes(&self, config: &CoverageConfig) -> bool {
        self.percentage() >= config.minimum
    }

    /// Verificar si alcanza el target
    pub fn reaches_target(&self, config: &CoverageConfig) -> bool {
        self.percentage() >= config.target
    }

    /// Reporte en formato human-readable
    pub fn report(&self) -> String {
        format!(
            "Coverage: {:.1}% ({}/{}) \n\
             Line: {:.1}%\n\
             Branch: {:.1}%\n\
             Function: {:.1}%",
            self.percentage(),
            self.executed_lines,
            self.total_lines,
            self.line_coverage,
            self.branch_coverage,
            self.function_coverage
        )
    }
}

/// Generar reporte de coverage
pub fn generate_coverage_report(stats: &CoverageStats, config: &CoverageConfig) -> String {
    let mut report = String::new();
    
    report.push_str("========================================\n");
    report.push_str("COVERAGE REPORT\n");
    report.push_str("========================================\n\n");
    
    report.push_str(&stats.report());
    report.push_str("\n");
    
    if stats.passes(config) {
        report.push_str("✅ Coverage PASSED (minimum: {:.1}%)\n", config.minimum);
    } else {
        report.push_str("❌ Coverage FAILED (minimum: {:.1}%)\n", config.minimum);
    }
    
    if stats.reaches_target(config) {
        report.push_str("✅ Target REACHED (target: {:.1}%)\n", config.target);
    } else {
        report.push_str("⚠️ Target NOT reached (target: {:.1}%)\n", config.target);
    }
    
    report.push_str("\n========================================\n");
    
    report
}

// =============================================================================
// Benchmarks Stub (placeholder para benchmark configuration)
// =============================================================================

/// Configuración de benchmarks
#[derive(Debug, Clone)]
pub struct BenchmarkConfig {
    /// Número de muestras
    pub samples: usize,
    /// Time limit por benchmark
    pub time_limit: std::time::Duration,
    /// Histogram size
    pub histogram_size: usize,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            samples: 10,
            time_limit: std::time::Duration::from_secs(10),
            histogram_size: 62,
        }
    }
}

/// Resultado de benchmark
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    /// Nombre del benchmark
    pub name: String,
    /// Tiempo promedio (nanosegundos)
    pub mean_ns: u64,
    /// Desviación estándar
    pub std_dev_ns: u64,
    /// Tiempo mínimo
    pub min_ns: u64,
    /// Tiempo máximo
    pub max_ns: u64,
    /// Throughput (ops/seg)
    pub throughput: f64,
}

impl BenchmarkResult {
    /// Report en formato human-readable
    pub fn report(&self) -> String {
        format!(
            "Benchmark: {}\n\
             Mean: {:.2} ns\n\
             Std Dev: {:.2} ns\n\
             Min: {} ns\n\
             Max: {} ns\n\
             Throughput: {:.2} ops/sec\n",
            self.name,
            self.mean_ns as f64,
            self.std_dev_ns as f64,
            self.min_ns,
            self.max_ns,
            self.throughput
        )
    }
}
