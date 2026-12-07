# bevy-inline-box-demo

Bevy `=0.20.1` 配套验证工程，用于演示和实测 `InlineImage` 与 `InlineBox` 行为。

![InlineImage & InlineBox Demo](screenshots/inline-image-demo.png)

## 运行方式

```bash
# 1. 运行四组视觉演示（等比缩放、tint/flip/拉伸、InlineBox 自绘徽章、Text2d 边界对照）
cargo run --bin inline_image_demo

# 自动截取窗口截图并退出
DEMO_SCREENSHOT=screenshots/inline-image-demo.png cargo run --bin inline_image_demo

# 2. 运行边界条件自动核验（延迟加载重排、默认透明图占位、UiScale 缩放、调度时机与 Text2d 布局）
cargo run --bin verify_edge_cases
```
