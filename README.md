# Sample Chatbot

Rust バックエンド + React フロントエンドで構成されたテスト用チャットボットアプリケーション．

## 前提条件

- [Rust](https://www.rust-lang.org/tools/install)（2024 edition）
- [Node.js](https://nodejs.org/) + [Yarn](https://yarnpkg.com/)
- [cargo-make](https://github.com/sagiegurari/cargo-make)（タスクランナー）
- [Docker](https://www.docker.com/)（Docker で起動する場合）

```bash
# cargo-make のインストール
cargo install cargo-make
```

## セットアップ

### 1. リポジトリのクローン

```bash
git clone <repository-url>
cd rs-test-chatbot
```

### 2. 環境変数の設定

`.env.example` をコピーして `.env` を作成し，必要な値を設定してください．

```bash
cp .env.example .env
```

設定が必要な主な環境変数:

| 変数名 | 説明 | デフォルト値 |
|---|---|---|
| `OPENAI_API_KEY` | OpenAI API キー | （必須） |
| `OPENAI_MODEL` | 使用するモデル | `gpt-4o-mini` |
| `SYSTEM_PROMPT` | チャットボットのシステムプロンプト | `You are a helpful assistant.` |
| `DATABASE_URL` | SQLite データベースパス | `sqlite:./chatbot.db` |
| `SERVER_ADDR` | バックエンドのアドレス | `0.0.0.0:8080` |

### 3. 依存関係のインストール

```bash
cargo make setup
```

これにより，Rust クレートの取得とフロントエンドの `yarn install` が実行されます．

## 起動方法

### ローカル開発（推奨）

バックエンドとフロントエンドを同時に起動:

```bash
cargo make dev
```

個別に起動する場合:

```bash
# バックエンドのみ（http://localhost:8080）
cargo make dev-backend

# フロントエンドのみ（http://localhost:3000）
cargo make dev-frontend
```

起動後，ブラウザで http://localhost:3000 にアクセスしてください．
フロントエンドからの `/api` リクエストはバックエンド（`:8080`）に自動プロキシされます．

### Docker Compose

```bash
# ビルド & 起動
cargo make docker-build
cargo make docker-up

# ログ確認
cargo make docker-logs

# 停止
cargo make docker-down
```

Docker 起動時は http://localhost:18080 でアクセスできます．

## ビルド

```bash
# 全体ビルド（バックエンド release + フロントエンド production）
cargo make build

# バックエンドのみ（デバッグ）
cargo make build-debug

# バックエンドのみ（リリース）
cargo make build-backend

# フロントエンドのみ
cargo make build-frontend
```

## テスト・コード品質

```bash
# テスト実行
cargo make test

# コードフォーマット
cargo make fmt

# リント
cargo make lint

# 型チェック（ビルドなし）
cargo make check
```

## プロジェクト構成

```
rs-test-chatbot/
├── backend/
│   ├── app/          # Application Layer - API サーバー（Axum）
│   ├── domain/       # Middle Layer - ドメインロジック
│   ├── infra/        # Data Layer - DB・外部サービス連携
│   ├── migrations/   # SQLite マイグレーション
│   └── Dockerfile
├── frontend/         # React + MUI v7 + Vite
├── Cargo.toml        # Rust ワークスペース定義
├── Makefile.toml     # cargo-make タスク定義
└── compose.yml       # Docker Compose 定義
```

## 利用可能なタスク一覧

```bash
cargo make help
```
