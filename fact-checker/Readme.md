# Fact Verification Agent

A WebAssembly agent that checks simple factual statements against a built-in knowledge base.

## Input
```json
"The sky is blue"
```

## Output
```json
{ "response": "true" }
```

## Test Result
Run command:
```bash
node index.js "The sky is blue"
```

Result:
```json
{ "response": "true" }
```

## Configuration
Built with Rust and WASM. No external dependencies, uses a local knowledge base.

