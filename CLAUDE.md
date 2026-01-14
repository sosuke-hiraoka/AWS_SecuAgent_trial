# CLAUDE.md

このファイルは，Claude Code（claude.ai/code）がこのリポジトリのコードを扱う際のガイダンスを提供します．

## プロジェクト概要

RustバックエンドとReactフロントエンドで構成されたチャットボットアプリケーションです．

### 機能

#### バックエンド

- フロントエンドからのユーザの入力を受け取り，OpenAIのLLMに入力して応答を生成させ，LLMからの応答をフロントエンドに返すことでチャットボットの機能を実現します．
  - OpenAI APIの操作には，`openai-tools`のみを使用します．
  - バックエンドはレイヤードアーキテクチャを採用しており，Rustのworkspaceを活用して複数のレイヤーモジュールから構成されます．
    - Application-Layer: フロントエンドと通信を行うAPIなどの機能を提供します．
    - Middle-Layer: データの処理などを行います．このレイヤは複数のライブラリから構成されます．
    - Data-Layer: データベースやファイルシステムの操作など基盤周りを扱います．

#### フロントエンド

- 最低限の機能
  - ユーザが入力するテキストボックス，テキスト入力後に送信を行うボタン，バックエンドが提供するチャットボットの応答を含めチャットボットとの会話履歴を表示するエリアから構成されます．
  - このプロジェクトはテスト用のチャットボットであるため，要素やクラス名などを変更した複数のチャット画面を用意し，テスト対象によって切り替えられるように制御を行います．チャット画面の切り替えはシングルページアプリケーションではなく，URLでルーティングして画面遷移させます．画面遷移にあたっては，チャット画面ごとにIDを設定し，チャット画面のIDをキーとしてバックエンドと通信することでルーティングを行います．
- スタイルはCSSで構造的に管理します．
  - 複数のスタイルを用意し，切り替えられるようにします．

## プロジェクト構成

```
rs-test-chatbot/
├── backend/          # Rust APIサーバー
│   └── src/main.rs   # エントリーポイント
├── frontend/         # React Webアプリ
│   └── (src未作成)   # MUI v7 + Emotionスタイリング
└── .claude/          # Claude Code設定
```

## 開発コマンド

### バックエンド（Rust）

```bash
cd backend

# ビルド
cargo build

# 実行
cargo run

# リリースビルド
cargo build --release

# チェック（ビルドせずに高速な型チェック）
cargo check

# テスト実行
cargo test

# 単一テスト実行
cargo test test_name

# コードフォーマット
cargo fmt

# リント
cargo clippy
```

### フロントエンド（React）

```bash
cd frontend

# 依存関係インストール
yarn install

# （ビルド/開発スクリプトは未設定）
```

## 技術スタック

### バックエンド
- **Rust 2024 edition**（最新版）
- **anyhow** - エラーハンドリング
- **thiserror** - カスタムエラー型
- **serde/serde_json** - シリアライズ
- **tracing/tracing-subscriber** - JSON出力対応のロギング
- **indicatif** - プログレスバー/スピナー
- **derive-new** - `new()`コンストラクタの自動導出
- **strum** - Enum ユーティリティ

### フロントエンド
- **React** + MUI v7（Material UI）
- **Emotion** - CSS-in-JSスタイリング
- **Roboto**フォント（@fontsource経由）
- **Yarn** パッケージマネージャー
