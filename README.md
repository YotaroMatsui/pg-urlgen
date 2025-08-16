# percent_encoding

PostgreSQLの接続URLをコマンドライン引数から生成するCLIツールです。

## Usage

```sh
cargo run -- [OPTIONS]
```

### オプション一覧

- `-U`, `--user`      : DBユーザー名（デフォルト: migration）
- `-P`, `--password`  : パスワード（デフォルト: 8!$a_|4!|cmTFo8pzME6O9;0is9M>1HP）
- `-H`, `--host`      : ホスト（デフォルト: localhost）
- `-O`, `--port`      : ポート（デフォルト: 54320）
- `-D`, `--database`  : DB名（デフォルト: postgres）
- `-h`, `--help`      : ヘルプ表示

### 例
```sh
cargo run -- -U myuser -P mypass
```

---

`-h`や`--help`オプションで詳細な説明が表示されます。
