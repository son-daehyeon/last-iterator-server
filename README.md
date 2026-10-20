# Last-Iteration-Server

> Last Iteration 게임 매치 기록·전적 서버 (Rust · Axum · SeaORM)

Last Iteration 게임의 계정과 매치 기록을 다루는 API 서버로, 2025년 11월에 만들었다. 매치가 끝나면 킬 기록을 받아 매치 안 순위와 승자를 계산해 저장하고, 내 전적과 매치 상세를 돌려준다.

## 주요 기능
- 이메일·닉네임·비밀번호 회원가입(bcrypt 해시), 로그인·로그아웃. 세션 ID를 Redis에 저장하고 Bearer 토큰으로 인증한다
- 매치 종료 기록: 방 이름, 시작·종료 시각, 참가자, 킬 이벤트를 받아 플레이어별 킬·데스를 집계
- 순위 계산: 킬−데스 차이, 킬 수, 데스 수 순으로 정렬해 1위를 승자로 저장
- 내 매치 목록(내 킬·데스·순위), 매치 상세(플레이어별 기록, 킬 이벤트)
- Swagger UI(`/swagger-ui`)로 API 문서 제공

API

| 메서드 | 경로 | 설명 |
|---|---|---|
| POST | `/auth/register`, `/auth/login`, `/auth/logout` | 가입·로그인·로그아웃 |
| GET | `/auth/me` | 내 정보 |
| POST | `/matches/end` | 매치 결과 저장 |
| GET | `/users/me/matches` | 내 매치 목록 |
| GET | `/matches/{match_id}` | 매치 상세 |

## 기술 스택
| 영역 | 기술 |
|---|---|
| 언어 | Rust (edition 2021) |
| 프레임워크 | Axum 0.7, Tokio, tower-http, utoipa(Swagger UI), validator, bcrypt |
| 데이터 | PostgreSQL 16 (SeaORM 1.1, 마이그레이션 포함), Redis 7 (세션) |
| 인프라 | Docker, Docker Compose |

## 구조
```
src/
  main.rs          라우터, OpenAPI 문서, 시작 시 마이그레이션 실행
  handlers/        auth, matches
  middleware/      세션 인증
  models/          user, match, match_player, kill_event
  utils/           비밀번호 해시, Redis 세션
migration/         SeaORM 마이그레이션
docker-compose.yml PostgreSQL, Redis, 서버
```

## 실행
```bash
cp .env.example .env
docker compose up -d
```
로컬에서 직접 실행할 때는 PostgreSQL과 Redis를 띄운 뒤 `cargo run`. 환경 변수: `SERVER_HOST`, `SERVER_PORT`, `DATABASE_URL`, `REDIS_URL`, `SESSION_EXPIRY_SECONDS`, Compose에서는 `POSTGRES_PASSWORD`, `REDIS_PASSWORD`도 쓴다.

---
2025 · 개인 프로젝트 · 보관됨
