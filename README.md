# DexHub

A full-stack platform for managing robotic devices, built with a **Rust/axum** backend and a **React/TypeScript** frontend. DexHub provides a complete community and device-management experience: forums, wikis, software distribution, robot lifecycle management, team collaboration, and real-time notifications — all backed by in-memory mock data for rapid development.

---

## Table of Contents

- [Features](#features)
- [Tech Stack](#tech-stack)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Backend Setup](#backend-setup)
  - [Frontend Setup](#frontend-setup)
- [Environment Variables](#environment-variables)
- [API Overview](#api-overview)
- [Architecture](#architecture)
- [Module Details](#module-details)

---

## Features

| Module | Highlights |
|--------|-----------|
| **Auth** | WorkOS SSO (OAuth), TOTP-based MFA, JWT (HS256), role-based access (Admin / Moderator / Member) |
| **Forum** | Categories, topics, replies, reactions, bookmarks, tagging, moderation queue, reports |
| **Wiki** | Hierarchical pages, draft/publish workflow, version history, rich-text editor |
| **Software Hub** | Package registry with multi-platform versioning, download tracking, community reviews |
| **Robot Management** | Device registration, API key generation/rotation, permission grants, certificate renewal |
| **Groups** | Team creation, member roles, token-based email invitations |
| **Notifications** | In-app notifications, per-type preferences, real-time delivery via WebSocket |
| **Admin Panel** | User management, audit logs, content moderation, system settings |
| **Dashboard** | Activity feed, personal stats, platform-wide summaries |
| **Search** | Global cross-module search (forum, wiki, software, users) |
| **Onboarding** | Phased task system (slides, videos, interactive), per-user progress tracking |

---

## Tech Stack

### Backend
| Package | Version | Purpose |
|---------|---------|---------|
| `axum` | 0.7 | HTTP framework + WebSocket support |
| `tokio` | 1 | Async runtime |
| `serde` / `serde_json` | 1 | Serialization |
| `jsonwebtoken` | 9 | JWT signing & verification |
| `totp-rs` | 5 | TOTP / MFA |
| `uuid` | 1 | ID generation |
| `chrono` | 0.4 | Timestamps |
| `reqwest` | 0.12 | HTTP client (WorkOS API calls) |
| `tower-http` | 0.5 | CORS, tracing middleware |
| `futures-util` | 0.3 | WebSocket stream handling |
| `dotenvy` | 0.15 | `.env` loading |

### Frontend
| Package | Version | Purpose |
|---------|---------|---------|
| `react` | 19 | UI framework |
| `react-router-dom` | 7 | Client-side routing |
| `@tanstack/react-query` | 5 | Server state, caching, invalidation |
| `zustand` | 5 | Client-side global state (auth, session) |
| `tailwindcss` | 3 | Utility-first styling |
| `vite` | 8 | Build tool & dev server |
| `typescript` | 5.9 | Type safety |

---

## Project Structure

```
dexmate-test/
├── backend/
│   ├── src/
│   │   ├── app_state/      # Shared in-memory state & mock seed data
│   │   ├── controllers/    # HTTP handlers (thin layer)
│   │   ├── services/       # Business logic
│   │   ├── models/         # Domain types, DTOs, request/response structs
│   │   ├── routes/         # Route registration
│   │   ├── middleware/      # Auth, role checking
│   │   └── utils/          # JWT helpers, error types
│   ├── Cargo.toml
│   └── .env                # Local environment variables (not committed)
│
├── frontend/
│   ├── src/
│   │   ├── api/            # Fetch wrappers for each module
│   │   ├── features/       # Page-level components by domain
│   │   ├── components/     # Shared UI components
│   │   ├── store/          # Zustand stores (auth)
│   │   ├── hooks/          # Custom hooks (WebSocket, etc.)
│   │   ├── types/          # Shared TypeScript types
│   │   └── App.tsx         # Router + layout
│   └── package.json
│
├── .gitignore
└── README.md
```

---

## Getting Started

### Prerequisites

- **Rust** ≥ 1.75 — [Install via rustup](https://rustup.rs)
- **Node.js** ≥ 20 — [nodejs.org](https://nodejs.org)
- A **WorkOS** account with an AuthKit application — [workos.com](https://workos.com) (free tier available)

---

### Backend Setup

```bash
cd backend

# Copy the example env and fill in your WorkOS credentials
cp .env.example .env
# Edit .env with your WORKOS_CLIENT_ID, WORKOS_CLIENT_SECRET, etc.

# Run the server (defaults to port 8080)
cargo run
```

The server starts at `http://localhost:8080`.

---

### Frontend Setup

```bash
cd frontend

# Install dependencies
npm install

# Start the dev server (defaults to port 5173)
npm run dev
```

Open `http://localhost:5173` in your browser.

---

## Environment Variables

Create `backend/.env` with the following keys:

| Variable | Description | Example |
|----------|-------------|---------|
| `WORKOS_CLIENT_ID` | WorkOS application client ID | `client_01ABC...` |
| `WORKOS_CLIENT_SECRET` | WorkOS application secret key | `sk_test_...` |
| `WORKOS_REDIRECT_URI` | OAuth callback URL (must match WorkOS dashboard) | `http://localhost:8080/api/auth/workos/callback` |
| `FRONTEND_URL` | Frontend origin for post-login redirect | `http://localhost:5173` |
| `JWT_SECRET` | Secret used to sign JWTs — use a long random string in production | `change_me_to_a_long_random_secret` |

> **Note:** `.env` is listed in `.gitignore` and will never be committed. `.env.example` is provided as a template.

---

## API Overview

All endpoints are prefixed with `/api`.

| Prefix | Module |
|--------|--------|
| `GET /api/auth/workos/authorize` | Returns WorkOS SSO redirect URL |
| `GET /api/auth/workos/callback` | OAuth callback — redirects to frontend with JWT |
| `GET /api/auth/me` | Current authenticated user |
| `POST /api/auth/mfa/*` | MFA enroll / verify / unenroll |
| `/api/forum/*` | Categories, topics, replies, reactions, bookmarks, reports |
| `/api/wiki/*` | Pages, versions, publish workflow |
| `/api/software/*` | Packages, versions, reviews |
| `/api/robot/*` | Robot CRUD, connect/disconnect, API keys, permissions, certificates |
| `/api/groups/*` | Groups, members, invitations |
| `/api/notifications/*` | List, mark read, preferences |
| `WS /api/notifications/ws?token=` | Real-time notification WebSocket |
| `/api/search/*` | Global search, user search |
| `/api/dashboard/*` | Public summary, personal stats, activity feed, system stats |
| `/api/onboarding/*` | Splash, progress, task completion, admin CRUD |
| `/api/admin/*` | User management, audit logs, moderation, system settings |

### Authentication

Protected endpoints require:
```
Authorization: Bearer <access_token>
```

The WebSocket endpoint accepts the token as a query parameter:
```
ws://localhost:8080/api/notifications/ws?token=<access_token>
```

---

## Architecture

```
Browser
  │
  ├─ React + Zustand (auth state)
  ├─ TanStack Query (server state, caching)
  └─ React Router (page routing)
        │
        │  HTTP (REST)        WebSocket
        ▼                     ▼
  axum HTTP server ──── broadcast channel (tokio)
        │
   ┌────┴────┐
   │ Middleware │  CORS · JWT extraction · Role checks
   └────┬────┘
        │
   ┌────▼────┐
   │ Controllers │  Thin: parse request, call service, format response
   └────┬────┘
        │
   ┌────▼────┐
   │  Services  │  Business logic, cross-module queries
   └────┬────┘
        │
   ┌────▼────┐
   │ App State  │  Arc<RwLock<HashMap<Uuid, T>>> — in-memory mock data
   └───────────┘
```

> **No database.** All data lives in `AppState` — seeded at startup with realistic mock records. The repository pattern in services makes it easy to swap in PostgreSQL or another store later.

---

## Module Details

### Authentication & MFA
- WorkOS AuthKit handles the OAuth flow. After callback, the backend issues a short-lived JWT.
- If MFA is enrolled, a `mfa_pending` token is issued first; the frontend must verify the TOTP code before receiving a full `access_token`.
- Passwords are hashed with Argon2. TOTP secrets are encrypted with AES-GCM.

### Forum
- 40+ endpoints covering categories, topics, replies, reactions (emoji), bookmarks, tags, reports, and moderation actions (pin, lock, hide, accept solution).

### Robot Management
- Each robot has a serial number, model, firmware version, and connection status.
- API keys follow the format `dxr_<48 hex chars>` and support rotation (old key invalidated immediately).
- Permissions can be granted to individual users or entire groups.
- Certificates are issued for 1 year and can be renewed via the API.

### Real-time Notifications
- A `tokio::sync::broadcast` channel fans out events to all connected WebSocket clients.
- Each client filters messages by their own `user_id` — no per-connection registry needed.
- The browser connects with `?token=<jwt>` since the WebSocket API cannot send custom headers.

### Onboarding
- Three phases by default: **Unboxing** → **Power On** → **Network Setup**.
- Four task types: `slide`, `video`, `text`, `interactive`.
- Completing all required tasks across all phases automatically marks onboarding as complete.
- Admins can manage phases and tasks via `/api/onboarding/admin/*`.
