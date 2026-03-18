# MarkClaw 🦀

Hybrid AI Agent OS - A Rust-based agent operating system combining performance, security, and autonomy.

## Features

- **Trait-Driven Architecture** - Modular design with clear separation of concerns
- **Multiple Channel Support** - Connect WhatsApp, Telegram, Discord, and more
- **Skill System** - Extendable skill framework for custom behaviors
- **Knowledge Graph** - Persistent memory with SQLite-backed storage
- **LLM Integration** - Built-in support for Ollama (Llama 3.2, Qwen 2.5, Mistral)
- **Professional Dashboard** - React-based admin interface

## Tech Stack

- **Backend**: Rust with Axum web framework
- **Frontend**: React + TypeScript + Vite + Tailwind CSS
- **Database**: SQLite for knowledge graph storage
- **AI**: Ollama for local LLM inference

## Quick Start

### Prerequisites

- Rust 1.70+
- Node.js 18+
- Ollama (optional, for AI capabilities)

### Installation

1. Clone the repository:
```bash
git clone https://github.com/mfeferman-cx/markclaw.git
cd markclaw
```

2. Install frontend dependencies:
```bash
cd frontend
npm install
```

3. Build the Rust backend:
```bash
cargo build --release
```

### Running

**Option 1: Run both API and frontend separately**

```bash
# Terminal 1: Start the API server
cargo run

# Terminal 2: Start the frontend dev server
cd frontend && npm run dev
```

The API runs on http://localhost:8080
The dashboard runs on http://localhost:4200

**Option 2: Production build**

```bash
# Build frontend for production
cd frontend && npm run build

# Run the API (serves frontend from ./frontend directory)
cargo run --release
```

Access the dashboard at http://localhost:8080

### Configuration

Environment variables:
- `OLLAMA_URL` - Ollama API URL (default: http://localhost:11434)
- `MARKCLAW_DATA` - Data directory (default: ./data)

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/api/status` | Agent status |
| POST | `/api/execute` | Execute agent request |
| GET | `/api/sessions` | List active sessions |
| GET | `/api/skills` | List available skills |
| POST | `/api/skills/:name/activate` | Activate a skill |
| POST | `/api/skills/:name/pause` | Pause a skill |
| GET | `/api/channels` | List connected channels |
| POST | `/api/knowledge` | Query knowledge graph |
| GET | `/api/knowledge-graph` | Get knowledge graph |

## Architecture

```
markclaw/
├── src/
│   ├── core/       # Core traits and types
│   ├── runtime/    # Agent execution engine
│   ├── skills/     # Skill definitions
│   └── main.rs     # Application entry
├── frontend/       # React dashboard
│   └── src/
│       ├── pages/  # Dashboard pages
│       └── App.tsx # Main app component
└── Cargo.toml
```

## License

MIT