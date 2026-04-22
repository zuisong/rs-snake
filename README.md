# rs-snake

Rust 实现的贪吃蛇小游戏，提供两个版本：

- `rs-snake-cli`：终端版
- `rs-snake-gui`：FLTK 图形版

## 特性

- 终端版支持方向键和 `WASD`
- 图形版支持键盘控制和重新开始
- 撞墙或撞到自己后游戏结束

## 运行

终端版：

```bash
cargo run --no-default-features --features cli --bin rs-snake-cli
```

图形版：

```bash
cargo run --no-default-features --features gui --bin rs-snake-gui
```

## 控制

- `↑ ↓ ← →` 或 `W A S D`：移动
- `R`：重新开始
- `Q`：退出终端版
