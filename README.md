# Jump Jump 🏃

一个用 [Bevy 0.18](https://bevyengine.org/) 实现的微信"跳一跳" 3D 克隆游戏。

## 游戏玩法

按住鼠标左键蓄力，松开后角色跳到下一个平台。精准落地得分 +1，落空则游戏结束。

- **蓄力**：按住左键时角色被压缩，平台下陷，蓄力越久跳得越远
- **跳跃**：松开左键后角色沿弧线轨迹跳跃，同时翻滚
- **落地判定**：精准落在平台上得分；擦边平台会倾斜摔落；完全落空则直坠
- **游戏结束**：摔落后进入结算界面，可选择重新开始或返回主页

## 运行

### 环境要求

- Rust 工具链（[rustup](https://rustup.rs/)）
- 仅支持桌面平台（Windows / macOS / Linux）

### 编译运行

```bash
cargo run --release
```

## 操作

| 操作 | 按键 |
|------|------|
| 蓄力 | 按住鼠标左键 |
| 跳跃 | 松开鼠标左键 |
| 开始游戏 | 点击"开始游戏"按钮 |
| 重新开始 | 点击"重新开始"按钮 |

## 技术栈

- **引擎**: [Bevy 0.18.1](https://bevyengine.org/) (ECS 架构)
- **粒子特效**: [bevy_hanabi 0.18.0](https://github.com/djeedai/bevy_hanabi)
- **随机数**: rand 0.10.1
- **音效**: MP3 格式（start / accumulation / fall / success）

## 项目结构

```
src/
├── main.rs      # 应用入口、游戏状态机、系统调度
├── camera.rs    # 3D 相机、方向光、地面、相机平滑跟随
├── player.rs    # 角色实体、蓄力、跳跃动画、摔落动画、粒子特效
├── platform.rs  # 平台生成（Box/Cylinder 随机形状）、碰撞检测
└── ui.rs        # 游戏状态（MainMenu/Playing/GameOver）、菜单 UI、分数板、飘分效果、音效

assets/
├── fonts/       # 数字字体
├── sounds/      # 游戏音效 (MP3)
└── texture/     # UI 纹理（按钮、标题图等）
```

## 状态机

```
MainMenu ──(开始游戏)──▶ Playing ──(落空)──▶ GameOver
   ▲                        │                    │
   └────(返回主页)──────────┘◀──(重新开始)──────┘
```

## 许可

仅供学习交流使用。
