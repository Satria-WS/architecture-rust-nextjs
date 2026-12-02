# Production-Grade Authentication System

A monorepo authentication example with a **Next.js App Router** frontend and a
**Rust / Axum** backend, backed by **Neon PostgreSQL**. It includes registration,
login, HttpOnly JWT sessions, protected server-rendered routes, IP rate limiting,
and a password-hashing unit + integration test suite.

- Frontend: Next.js 16 (App Router, TypeScript, Tailwind CSS v4, Zod, Sonner)
- Backend: Rust (Axum, Tokio, SQLx, Argon2, JWT, tracing)
- Database: PostgreSQL (tested with PostgreSQL 17; the plan targets Neon)
- Deployment: multi-stage Docker image for the API, Vercel for the frontend

---

## 1. Project structure

```text
architecture-rust-nextjs/
├── backend/
│   ├── migrations/20261202000001_create_users.sql
│   ├── src/
│   │   ├── config.rs
│   │   ├── error.rs
│   │   ├── handlers/
│   │   │   ├── auth_handler.rs
│   │   │   └── health_handler.rs
│   │   ├── middleware/
│   │   │   ├── auth_guard.rs
│   │   │   └── rate_limit.rs
│   │   ├── models/user.rs
│   │   ├── utils/
│   │   │   ├── jwt.rs
│   │   │   └── password.rs
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── tests/auth_unit_tests.rs
│   ├── .env.example
│   └── Dockerfile
└── frontend/
    ├── src/
    │   ├── app/
    │   │   ├── (public)/page.tsx
    │   │   ├── (auth)/{layout.tsx,login,register}
    │   │   ├── (dashboard)/{layout.tsx,dashboard}
    │   │   ├── globals.css
    │   │   └── layout.tsx
    │   ├── components/ui/
    │   ├── features/auth/
    │   │   ├── components/
    │   │   ├── schemas/auth-schema.ts
    │   │   ├── services/auth-service.ts
    │   │   └── types/auth.types.ts
    │   ├── lib/{api-client.ts,api-server.ts,utils.ts}
    │   ├── types/api-response.ts
    │   └── middleware.ts
    ├── .env.example
    ├── next.config.mjs
    └── package.json
```

---

## 2. Quick start

### 2.1 Database (Neon)

1. Create a project at [neon.tech](https://neon.tech).
2. Copy the **direct** connection string (the hostname without `-pooler`).
3. Make sure it includes `?sslmode=require`.
4. SQLx runs the embedded migration automatically on backend startup.

The migration creates:

```sql
CREATE UNIQUE INDEX idx_users_email_lower ON users (LOWER(email));
```

That functional index makes `User@example.com` and `user@example.com` the same
account.

### 2.2 Backend

```bash
cd backend
cp .env.example .env       # Windows: copy .env.example .env
# edit DATABASE_URL and JWT_SECRET

cargo run
```

Generate a strong secret with:

```bash
openssl rand -base64 48
```

The API listens on `http://localhost:3001` by default. Startup validates that:

- `DATABASE_URL` is a PostgreSQL URL and remote hosts include `sslmode=require`
- `JWT_SECRET` is at least 32 characters
- `PORT` is a valid port

### 2.3 Frontend

```bash
cd frontend
npm install
# .env.local already points at http://localhost:3001
npm run dev
```

Open `http://localhost:3000`.

---

## 3. Environment variables

### Backend (`backend/.env`)

| Variable | Required | Description |
| --- | --- | --- |
| `DATABASE_URL` | yes | Neon **direct** PostgreSQL URL with `sslmode=require` |
| `JWT_SECRET` | yes | HS256 signing secret, minimum 32 characters |
| `PORT` | no | API port, defaults to `3001` |
| `APP_ENV` | no | `production` enables `Secure` cookies |
| `FRONTEND_ORIGIN` | no | Allowed CORS origin, defaults to `http://localhost:3000` |

### Frontend (`frontend/.env.local`)

| Variable | Required | Description |
| --- | --- | --- |
| `BACKEND_API_URL` | yes | Rust API base URL used by rewrites and Server Components |

---

## 4. API contract

Every response uses the same envelope:

```json
{
  "success": true,
  "message": "Human-readable status message",
  "data": { "..." : "..." }
}
```

On failure `success` is `false` and `data` is `null`.

| Method | Path | Auth | Description |
| --- | --- | --- | --- |
| `GET` | `/health` | no | `SELECT 1` readiness probe (503 if the DB is unavailable) |
| `POST` | `/auth/register` | no, rate-limited | Create an account and start a session |
| `POST` | `/auth/login` | no, rate-limited | Verify credentials and start a session |
| `POST` | `/auth/logout` | no | Clear the session cookie |
| `GET` | `/auth/me` | yes | Return the current user from PostgreSQL |

`POST /auth/register` and `POST /auth/login` set:

```text
auth_token=<JWT>; Path=/; HttpOnly; SameSite=Lax; Max-Age=604800
```

`Secure` is appended automatically when `APP_ENV=production`.

### Request bodies

```json
{ "name": "Ada Lovelace", "email": "ada@example.com", "password": "at-least-8-chars" }
```

```json
{ "email": "ada@example.com", "password": "your-password" }
```

---

## 5. Security decisions

- **Argon2 in `spawn_blocking`** — hashing is CPU-bound; moving it to Tokio's
  blocking pool keeps the async runtime responsive.
- **72-character cap before hashing** — bounds the work an attacker can force
  the server to perform per request.
- **Uniform login failure** — both an unknown email and a wrong password return
  `401 "Invalid email or password."`, preventing account enumeration.
- **HttpOnly + SameSite=Lax cookie** — JavaScript cannot read the JWT, and the
  browser does not attach it to most cross-site requests. No `localStorage`.
- **Case-insensitive uniqueness** — enforced in both the handler and PostgreSQL
  via `LOWER(email)`.
- **Two-layer route protection** — `src/middleware.ts` performs a cheap cookie
  presence check; the dashboard Server Component calls `/auth/me` for the
  authoritative signature and expiry check.
- **Server Component cookie forwarding** — `api-server.ts` copies the incoming
  cookies explicitly because server-side `fetch` does not receive browser
  cookies automatically.
- **Rate limiting** — 10 register/login attempts per 60 seconds per client IP,
  with a `Retry-After` header on `429`. In-memory state is intentional for a
  single Render/Fly instance; use Redis for multiple instances.
- **No secret logging** — tracing logs user IDs and request outcomes, never
  passwords or JWTs.

---

## 6. Frontend proxy vs. Server Component fetch

Browser code calls same-origin `/api/auth/*`. `next.config.mjs` rewrites those
requests to `${BACKEND_API_URL}/auth/*`, so the HttpOnly cookie belongs to the
frontend origin. Server Components call the Rust API directly (`api-server.ts`)
and forward the incoming `Cookie` header.

---

## 7. Verification

Run these from the repository root:

```bash
cd backend
cargo test --all-targets
cargo clippy --all-targets -- -D warnings

cd ../frontend
npm run lint
npm run build
```

The auth test suite covers password length boundaries, hashing/verification,
JWT round trips, wrong-secret rejection, malformed tokens, email normalization,
and input validation.

An end-to-end check was also run against a temporary local PostgreSQL 17
instance using the production frontend build:

- register with mixed-case email and padded name -> `201`, values normalized
- duplicate email with different casing -> `409`
- wrong password -> `401` with the uniform message
- password over 72 characters -> `400`
- `GET /auth/me` with the session cookie -> `200`
- `/dashboard` with the cookie -> `200`; without it -> `307` to `/login`
- signed-in user visiting `/login` -> `307` to `/dashboard`
- logout -> cookie cleared; subsequent `/auth/me` -> `401`
- 11 rapid login attempts -> ten `401`s followed by `429` and `Retry-After: 60`

`cargo test` (12 tests), `cargo clippy`, `npm run lint`, and `npm run build`
all pass.

---

## 8. Deployment

### Backend on Render / Fly.io

Build from `backend/Dockerfile`:

```bash
docker build -t auth-backend ./backend
docker run --rm -p 3001:3001 --env-file ./backend/.env auth-backend
```

Set these environment variables on the platform:

```text
DATABASE_URL=<Neon direct URL with sslmode=require>
JWT_SECRET=<at least 32 random characters>
APP_ENV=production
FRONTEND_ORIGIN=https://your-frontend.vercel.app
```

The server binds to `0.0.0.0:$PORT`, runs migrations on boot, and handles
`SIGTERM` with graceful shutdown. Set the health check path to `/health`.

### Frontend on Vercel

Set:

```text
BACKEND_API_URL=https://your-backend.onrender.com
```

Deploy the `frontend/` directory. The rewrite proxy and Server Component fetch
will use that URL. Both deployments must be HTTPS in production so the `Secure`
session cookie is accepted.

---

## 9. Notes

- Next.js 16 prints a deprecation warning for the `middleware.ts` convention and
  recommends `proxy.ts`. This project intentionally keeps `src/middleware.ts` to
  match the specification; both conventions work in 16.4.
- The UI primitives in `src/components/ui/` are small, dependency-light
  equivalents of the requested shadcn components. They use the same token-based
  styling and keep the auth forms free of a form-library abstraction.
- The local `.env` files contain development placeholders only and are
  gitignored. Replace them before running against a real database.
