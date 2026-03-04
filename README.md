# Confetti - Config File Generator

A web application with Rust backend (Axum) and React frontend to create and convert configuration files.

## Architecture

```
confetti/
├── backend/          # Rust API server (Axum)
├── frontend/         # React + TypeScript + Vite
└── legacy/           # Previous Tauri implementation
```

## Features

- **Multiple Format Support**: ENV, JSON, YAML, TOML
- **Visual Editor**: Add, edit, and remove configuration fields
- **Type Support**: String, Number, Boolean, Array, Object (format-dependent)
- **Nested Structures**: Support for nested objects and arrays
- **Import/Export**: Import existing config files or paste content
- **Drag & Drop**: Drag and drop files to import
- **Format Conversion**: Convert between different config formats
- **Live Preview**: Real-time preview with syntax highlighting
- **Validation**: Key validation with duplicate detection
- **Dark Mode**: Toggle between light and dark themes
- **Copy/Download**: Export config to clipboard or file

## Getting Started

### Prerequisites

- Node.js 18+
- Rust 1.70+
- npm or yarn

### Backend Setup

```bash
cd backend
cargo run
```

The API server will start at `http://localhost:3001`

### Frontend Setup

```bash
cd frontend
npm install
npm run dev
```

The frontend will start at `http://localhost:3000`

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/api/health` | Health check |
| POST | `/api/parse` | Parse config content |
| POST | `/api/serialize` | Serialize fields to config |
| POST | `/api/detect` | Detect config format |
| POST | `/api/convert` | Convert between formats |

### Request/Response Examples

#### Parse Config
```json
POST /api/parse
{
  "content": "{\"key\": \"value\"}",
  "format": "json"
}
```

#### Serialize Fields
```json
POST /api/serialize
{
  "fields": [
    {
      "id": "field_1",
      "key": "DATABASE_HOST",
      "valueType": "string",
      "value": "localhost"
    }
  ],
  "format": "env"
}
```

## Project Structure

### Backend (Rust)
```
backend/
├── src/
│   ├── main.rs           # Entry point, router setup
│   ├── handlers.rs       # API handlers
│   ├── error.rs          # Error types
│   └── config/
│       ├── mod.rs
│       ├── types.rs      # Data structures
│       ├── env.rs        # ENV parser/serializer
│       ├── json.rs       # JSON parser/serializer
│       ├── yaml.rs       # YAML parser/serializer
│       ├── toml_format.rs # TOML parser/serializer
│       └── converter.rs  # Format conversion
└── Cargo.toml
```

### Frontend (React)
```
frontend/
├── src/
│   ├── api/              # API client
│   ├── components/       # React components
│   │   ├── Layout/
│   │   ├── ConfigEditor/
│   │   └── ConfigPreview/
│   ├── hooks/            # Custom hooks
│   ├── store/            # Zustand store
│   ├── types/            # TypeScript types
│   └── utils/            # Utilities
└── package.json
```

## Development

### Running Both Services

Terminal 1 (Backend):
```bash
cd backend && cargo run
```

Terminal 2 (Frontend):
```bash
cd frontend && npm run dev
```

### Building for Production

Backend:
```bash
cd backend && cargo build --release
```

Frontend:
```bash
cd frontend && npm run build
```

## Docker

### Quick Start (Production)

```bash
# Build and run both services
docker compose up -d

# View logs
docker compose logs -f

# Stop services
docker compose down
```

The app will be available at:
- Frontend: http://localhost:3000
- Backend API: http://localhost:3001

### Development with Docker

```bash
# Run with hot reload
docker compose -f docker-compose.dev.yml up

# Rebuild after dependency changes
docker compose -f docker-compose.dev.yml up --build
```

### Individual Services

```bash
# Build and run backend only
docker build -t confetti-backend ./backend
docker run -p 3001:3001 confetti-backend

# Build and run frontend only
docker build -t confetti-frontend ./frontend
docker run -p 3000:3000 confetti-frontend
```

### Docker Images

| Image | Description | Port |
|-------|-------------|------|
| `confetti-backend` | Rust API server | 3001 |
| `confetti-frontend` | React app (nginx) | 3000 |

## Testing

### Backend Tests
```bash
cd backend && cargo test
```

### Frontend Tests
```bash
cd frontend && npm test
```

### All Tests
```bash
# Backend
cd backend && cargo test

# Frontend
cd frontend && npm test

# Legacy Backend
cd legacy/src-tauri && cargo test

# Legacy Frontend
cd legacy && npm test
```

## Legacy (Tauri Desktop App)

The `legacy/` directory contains the previous Tauri implementation as a desktop application.

### Running Locally

```bash
cd legacy
npm install
npm run tauri dev
```

### Building for Production

```bash
cd legacy
npm run tauri build
```

### Docker (Build Only)

Since Tauri is a desktop app, Docker is primarily used for CI/CD builds:

```bash
cd legacy

# Build the Linux binary
docker compose run build

# Run frontend development server
docker compose up frontend-dev

# Run tests
docker compose run test
```

**Note:** Running the Tauri app in Docker requires X11 forwarding:
```bash
docker run -e DISPLAY=$DISPLAY -v /tmp/.X11-unix:/tmp/.X11-unix confetti-legacy
```

## License

MIT
