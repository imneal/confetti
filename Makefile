.PHONY: help build up down dev logs test clean

# Default target
help:
	@echo "Confetti - Config File Generator"
	@echo ""
	@echo "Usage:"
	@echo "  make build      - Build Docker images"
	@echo "  make up         - Start production containers"
	@echo "  make down       - Stop containers"
	@echo "  make dev        - Start development containers with hot reload"
	@echo "  make logs       - View container logs"
	@echo "  make test       - Run all tests"
	@echo "  make test-backend  - Run backend tests"
	@echo "  make test-frontend - Run frontend tests"
	@echo "  make clean      - Remove containers, images, and volumes"
	@echo ""
	@echo "Legacy (Tauri):"
	@echo "  make legacy-build   - Build legacy Tauri app"
	@echo "  make legacy-test    - Run legacy tests"
	@echo "  make legacy-dev     - Run legacy frontend dev server"

# =============================================================================
# Main Application (Web)
# =============================================================================

# Build production images
build:
	docker compose build

# Start production containers
up:
	docker compose up -d

# Stop containers
down:
	docker compose down

# Start development containers with hot reload
dev:
	docker compose -f docker-compose.dev.yml up

# View logs
logs:
	docker compose logs -f

# Run all tests
test: test-backend test-frontend

# Run backend tests
test-backend:
	cd backend && cargo test

# Run frontend tests
test-frontend:
	cd frontend && npm test

# Clean up Docker resources
clean:
	docker compose down -v --rmi local
	docker compose -f docker-compose.dev.yml down -v --rmi local

# =============================================================================
# Legacy (Tauri Desktop App)
# =============================================================================

# Build legacy Tauri app in Docker
legacy-build:
	cd legacy && docker compose run build

# Run legacy tests
legacy-test:
	cd legacy && docker compose run test

# Run legacy frontend dev server
legacy-dev:
	cd legacy && docker compose up frontend-dev

# Run legacy tests locally
legacy-test-local:
	cd legacy/src-tauri && cargo test
	cd legacy && npm test

# =============================================================================
# Local Development (without Docker)
# =============================================================================

# Run backend locally
run-backend:
	cd backend && cargo run

# Run frontend locally
run-frontend:
	cd frontend && npm run dev

# Run both services locally (requires two terminals or use tmux/screen)
run-local:
	@echo "Run these commands in separate terminals:"
	@echo "  Terminal 1: make run-backend"
	@echo "  Terminal 2: make run-frontend"

# Install dependencies locally
install:
	cd frontend && npm install
	cd legacy && npm install

# Build production binaries locally
build-local:
	cd backend && cargo build --release
	cd frontend && npm run build
