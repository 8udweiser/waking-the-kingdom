# Waking the Kingdom

Rust + [Rune](https://github.com/anomalyco/rune) 製の縦スクロール弾幕シューティングゲーム。

- 公開URL: https://8udweiser.github.io/waking-the-kingdom/
- リポジトリ: https://github.com/8udweiser/waking-the-kingdom
- ブラウザ版の成果物: `dist/`（`index.html`, `game.js`, `game_bg.wasm`, `assets/`）

## 日常のデプロイ手順

`main` ブランチへ push すると GitHub Actions（`.github/workflows/deploy-pages.yml`）が自動実行され、成功後に GitHub Pages へ反映されます。

```powershell
git status
git add .
git commit -m "Update game logic or assets"
git push origin main
```

1. リポジトリの **Actions** タブで、最新の「Deploy Waking the Kingdom to GitHub Pages」が success になるのを確認
2. https://8udweiser.github.io/waking-the-kingdom/ にアクセスして反映を確認
   - 反映されない場合はスーパーリロード（Ctrl+F5 / Cmd+Shift+R）

手動実行したい場合は Actions の該当ワークフローから **Run workflow** でもデプロイできます。

## ローカルビルド・動作確認

Windows ローカルでは `build-web.ps1` を使います。実行には以下が必要です。

- Rust ツールチェイン `stable-x86_64-pc-windows-gnu`
- `C:\msys64\mingw64\bin`（GNU リンカー）
- `wasm32-unknown-unknown` ターゲット
- wasm-bindgen CLI `0.2.130`（パスは `build-web.ps1` 冒頭の設定を参照）

```powershell
# リリース相当のローカルビルド
powershell -ExecutionPolicy Bypass -File .\build-web.ps1

# 開発ビルド
powershell -ExecutionPolicy Bypass -File .\build-web.ps1 -Dev

# 生成された ./dist をローカルHTTPサーバで配信して確認
python -m http.server 8080 -d .\dist
```

ブラウザで http://localhost:8080/ を開いて動作を確認してください。

## 初回セットアップ（別環境・新規PC向け）

### GitHub Pages 側

1. リポジトリの **Settings** > **Pages** を開く
2. **Build and deployment** > **Source** で **GitHub Actions** を選択

### ローカル環境

```powershell
git clone https://github.com/8udweiser/waking-the-kingdom.git
cd waking-the-kingdom
rustup target add wasm32-unknown-unknown --toolchain stable-x86_64-pc-windows-gnu
```

### リポジトリの注意点

- `Cargo.toml` が `[patch.crates-io]` で `vendor/*` を参照しているため、**`vendor/` は削除せずリポジトリに含める**こと
- `dist/`（ビルド成果物）と `target/`（Cargo キャッシュ）は `.gitignore` 対象。通常はコミットしない

## テスト

```powershell
$env:PATH = "C:/msys64/mingw64/bin;$env:USERPROFILE/.cargo/bin;$env:PATH"
cargo "+stable-x86_64-pc-windows-gnu" test
```

古い `target/` のオブジェクト参照でリンクエラーになる場合は、クリーンなターゲットディレクトリで実行します。

```powershell
cargo "+stable-x86_64-pc-windows-gnu" test --target-dir "$env:TEMP\wtk-test-target"
```

※ この開発PCでは MSVC の `link.exe` が無いため、上記の GNU ツールチェイン指定が必要です。Web ビルド（`build-web.ps1`）と `cargo test` は別物なので、動作確認はローカル Web ビルド + HTTP サーバでも行えます。

## トラブルシューティング

- **GitHub Pages が更新されない / 404 になる**
  - **Settings > Pages > Build and deployment > Source** が **GitHub Actions** になっているか確認
  - **Actions** タブで最新実行の `build` と `deploy` の両方が成功しているか確認
- **Actions が失敗する**
  - 失敗した実行を開き、赤くなったジョブ（`build` / `deploy`）とステップのログを確認
  - ジョブログは GitHub にログインしていないと閲覧できない場合がある
- **CI で `vendor/` 関連のエラーが出る**
  - `vendor/` がコミットに含まれているか確認（`git ls-files vendor | Measure-Object -Line`）
- **`mv: cannot stat 'dist/.next/*'` のようなエラー**
  - ステージング先を `dist` の中に作ったまま `dist` を削除しないこと（`scripts/build-web-ci.sh` では `.dist-next` に変更済み）

## 構成メモ

- `src/` … ゲーム本体（`sim.rs` ロジック、`ui.rs` 描画、`state.rs` 状態、`audio.rs` 音声 など）
- `assets/` … 画像・音声・フォント・動画
- `scripts/build-web-ci.sh` … GitHub Actions 用の Web ビルド
- `build-web.ps1` … Windows ローカル用の Web ビルド
- `.github/workflows/deploy-pages.yml` … push 時の自動デプロイ
