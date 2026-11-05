# Default target: list available recipes
default:
    @just --list

# Build binary into ./bin/tiktoken
build:
    @mkdir -p bin
    go build -o bin/tiktoken .

# Run the CLI binary with optional arguments
run *ARGS: build
    ./bin/tiktoken {{ ARGS }}

# Run unit and integration tests
test: test-unit test-integration

# Run Go unit tests
test-unit:
    bash scripts/test-run.sh go test -race -cover -count=1 ./...

# Run integration tests against ./bin/tiktoken
test-integration:
    bash scripts/test-run.sh go build -o bin/tiktoken .
    bash scripts/test-run.sh bash scripts/integration-test.sh

check: lint test

# Run go vet
lint:
    go vet ./...

# Remove build artifacts
clean:
    rm -rf bin/ tiktoken

# Download project dependencies for local development
setup:
    go mod download
