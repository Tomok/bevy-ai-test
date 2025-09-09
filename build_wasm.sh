#!/bin/bash

# Build the WASM binary
echo "Building WASM binary..."
cargo build --target wasm32-unknown-unknown --release

# Generate bindings with wasm-bindgen
echo "Generating WASM bindings..."
mkdir -p pkg
wasm-bindgen --out-dir pkg --target web --no-typescript target/wasm32-unknown-unknown/release/bevy_test.wasm

# Create index.html
echo "Creating index.html..."
cat > pkg/index.html << 'EOF'
<!DOCTYPE html>
<html>
<head>
    <meta charset="utf-8">
    <title>Bevy Test</title>
    <style>
        body { margin: 0; padding: 0; background: black; }
        canvas { display: block; margin: 0 auto; }
    </style>
</head>
<body>
    <canvas id="bevy"></canvas>
    <script type="module">
        import init from './bevy_test.js';
        init();
    </script>
</body>
</html>
EOF

echo "Done! Serve the pkg/ directory with any HTTP server."
echo "For example: cd pkg && python -m http.server 8000"