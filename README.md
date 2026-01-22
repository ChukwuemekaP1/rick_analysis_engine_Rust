# Risk Analysis Engine

A high-performance, modular risk analysis system written in Rust. This engine processes documents (Text, PDF, GeoJSON), applies configurable rules, performs spatial and statistical analysis, and outputs a comprehensive risk score.

## Features

-   **Multi-Format Support**: Ingests Text files, PDFs, and GeoJSON.
-   **Parallel Processing**: High-throughput analysis using Rayon.
-   **Modular Architecture**: Separate modules for Input, Rules, Spatial Analysis, and Statistics.
-   **Extensible Rules**: Load custom risk rules via YAML/JSON (implied).
-   **Node.js Integration**: Ready for FFI bindings.

## Prerequisites

-   **Rust**: Install via [rustup](https://rustup.rs/) (requires Cargo).
-   **Node.js** (Optional): For building FFI bindings.

## Quick Start

### 1. Build the Project
```bash
cargo build --release
```

### 2. Run an Analysis
Use the CLI to analyze the provided example documents:
```bash
# Analyze all files in the examples directory
cargo run --release -- analyze ./examples
```

**Output**:
The tool will output a JSON array containing risk scores for each document, including:
-   `total_score`: Aggregated risk score.
-   `spatial_score`: Score based on geographic overlap.
-   `anomaly_score`: Statistical anomaly detection.

### 3. Run Tests
Verify that the system is working correctly:
```bash
# Run core logic tests
cargo test --lib

# Run integration tests
cargo test --test integration_tests
```

### 4. Run Benchmarks
Check the performance of the rules engine:
```bash
cargo bench
```

## CLI Usage

The `risk_analyze` CLI supports the following arguments:

```bash
risk_analyze analyze [OPTIONS] <PATH>
```

-   `<PATH>`: Path to a file or directory of files to analyze.
-   `--rules <FILE>`: (Optional) Path to a custom YAML/JSON rules file.
-   `--output <FORMAT>`: Output format, either `json` (default) or `csv`.
-   `--verbose`: Enable detailed logging.

**Example**:
```bash
cargo run --release -- analyze ./examples --rules my_custom_rules.yaml --output csv --verbose
```

## Extensibility

### Adding Custom Rules
You can define your own rules in a YAML file and pass it via the `--rules` flag.
*Note: Ensure your rules file follows the expected schema (Name, Pattern, Weight).*

### Project Structure
-   `src/modules/input.rs`: Document loaders.
-   `src/modules/rules.rs`: Rule definitions and evaluation logic.
-   `src/modules/spatial.rs`: Geospatial analysis logic.
-   `src/modules/statistics.rs`: Statistical anomaly detection.
